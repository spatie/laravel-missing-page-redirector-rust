//! Response eligibility and event cases from the upstream redirect middleware suite.

use laravel::Application;
use laravel::config::Env;
use laravel::event::{self, Event};
use laravel::http::{Response, StatusCode};
use laravel::testing::MakesHttpRequests;
use spatie_missing_page_redirector::events::{RedirectNotFound, RouteWasHit};
use spatie_missing_page_redirector::{
    Config, ConfigurationRedirector, Error, RedirectRule, RedirectRules, RedirectsMissingPages,
    service_provider,
};

fn configured(env: &[(&str, &str)]) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(env.iter().copied())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config {
                redirects: RedirectRules::new([
                    RedirectRule::new("/old/{id}", "/new/{id}")
                        .unwrap()
                        .status(StatusCode::FOUND)
                        .unwrap(),
                    RedirectRule::new("/failure", "/existing").unwrap(),
                    RedirectRule::new("/forbidden", "/existing").unwrap(),
                    RedirectRule::new("/existing", "/replacement").unwrap(),
                    RedirectRule::new("/blocked", "https://other.test/new").unwrap(),
                    RedirectRule::new("/cycle", "/cycle").unwrap(),
                    RedirectRule::new("/archive/*/edit", "/new/{wildcard}").unwrap(),
                ]),
                ..config.section::<Config>().clone()
            });
        })
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/existing", || async { "existing page" });
                routes.get("/failure", || async {
                    Response::new("failed").with_status(StatusCode::INTERNAL_SERVER_ERROR)
                });
                routes.get("/forbidden", || async {
                    Response::new("forbidden").with_status(StatusCode::FORBIDDEN)
                });
            });
        })
        .with_middleware(|middleware, _| {
            middleware.append(
                RedirectsMissingPages::new(ConfigurationRedirector, "https://example.com").unwrap(),
            );
        })
        .create()
}

fn defaults() -> Application {
    configured(&[])
}

fn selected() -> Application {
    configured(&[("MISSING_PAGE_REDIRECTOR_STATUS_CODES", "418,500")])
}

fn all_statuses() -> Application {
    configured(&[("MISSING_PAGE_REDIRECTOR_STATUS_CODES", "all")])
}

fn disabled() -> Application {
    configured(&[
        ("MISSING_PAGE_REDIRECTOR_ENABLED", "false"),
        ("MISSING_PAGE_REDIRECTOR_STATUS_CODES", "all"),
    ])
}

#[laravel::test(app = defaults)]
async fn configuration_redirector_dispatches_resolved_hit_with_source_and_status(app: Application) {
    let events = event::fake();
    app.get("/old/123?ignored=yes")
        .await
        .assert_status(302)
        .assert_header("location", "/new/123");
    events
        .assert_dispatched_times::<RouteWasHit>(1)
        .assert_dispatched_where::<RouteWasHit>(|event| {
            event.route == "/new/123"
                && event.missing_url == "/old/{id}"
                && event.status_code == StatusCode::FOUND
        })
        .assert_not_dispatched::<RedirectNotFound>();
}

#[laravel::test(app = defaults)]
async fn default_status_filter_preserves_existing_and_non_404_pages_without_events(
    app: Application,
) {
    let events = event::fake();
    app.get("/existing")
        .await
        .assert_ok()
        .assert_see("existing page");
    app.get("/failure")
        .await
        .assert_status(500)
        .assert_see("failed");
    app.post("/old/123").await.assert_not_found();
    events.assert_nothing_dispatched();
}

#[laravel::test(app = selected)]
async fn configured_statuses_redirect_only_selected_responses(app: Application) {
    let events = event::fake();
    app.get("/failure")
        .await
        .assert_status(301)
        .assert_header("location", "/existing");
    app.get("/forbidden")
        .await
        .assert_status(403)
        .assert_see("forbidden");
    app.get("/old/123").await.assert_not_found();
    events
        .assert_dispatched_times::<RouteWasHit>(1)
        .assert_dispatched_where::<RouteWasHit>(|event| {
            event.status_code == StatusCode::MOVED_PERMANENTLY
        })
        .assert_not_dispatched::<RedirectNotFound>();
}

#[laravel::test(app = all_statuses)]
async fn empty_status_list_redirects_even_successful_pages(app: Application) {
    app.get("/existing")
        .await
        .assert_status(301)
        .assert_header("location", "/replacement");
    app.get("/failure").await.assert_status(301);
}

#[laravel::test(app = disabled)]
async fn disabled_configuration_skips_redirects_and_events_even_with_all_statuses(
    app: Application,
) {
    let events = event::fake();
    app.get("/old/123").await.assert_not_found();
    app.get("/existing")
        .await
        .assert_ok()
        .assert_see("existing page");
    app.get("/failure").await.assert_status(500);
    events.assert_nothing_dispatched();
}

#[laravel::test(app = defaults)]
async fn misses_keep_original_request_path_and_query_and_do_not_emit_hits(app: Application) {
    let events = event::fake();
    app.get("/unknown%2Fpath?tag=a%2Bb&tag=c+d")
        .await
        .assert_not_found();
    events
        .assert_dispatched_times::<RedirectNotFound>(1)
        .assert_dispatched_where::<RedirectNotFound>(|event| {
            event.request.path() == "/unknown%2Fpath"
                && event.request.query() == Some("tag=a%2Bb&tag=c+d")
        })
        .assert_not_dispatched::<RouteWasHit>();
}

#[laravel::test(app = defaults)]
async fn blocked_targets_and_cycles_emit_misses_not_hits(app: Application) {
    let events = event::fake();
    app.get("/blocked").await.assert_not_found();
    app.get("/cycle").await.assert_not_found();
    events
        .assert_dispatched_times::<RedirectNotFound>(2)
        .assert_not_dispatched::<RouteWasHit>();
}

#[laravel::test(app = defaults)]
async fn wildcard_can_capture_multiple_segments_before_a_literal_suffix(app: Application) {
    app.get("/archive/2020/a-post/edit")
        .await
        .assert_status(301)
        .assert_header("location", "/new/2020/a-post");
    app.get("/archive/2020/a-post/view")
        .await
        .assert_not_found();
}

#[tokio::test]
async fn application_configuration_overrides_package_defaults_from_the_environment() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("MISSING_PAGE_REDIRECTOR_ENABLED", "false"),
            ("MISSING_PAGE_REDIRECTOR_STATUS_CODES", "500"),
        ])
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config {
                enabled: true,
                redirects: RedirectRules::new([
                    RedirectRule::new("/failure", "/recovered").unwrap(),
                    RedirectRule::new("/missing", "/recovered").unwrap(),
                ]),
                ..config.section::<Config>().clone()
            });
        })
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/failure", || async {
                    Response::new("failed").with_status(StatusCode::INTERNAL_SERVER_ERROR)
                });
            });
        })
        .with_middleware(|middleware, _| {
            middleware.append(
                RedirectsMissingPages::new(ConfigurationRedirector, "https://example.com").unwrap(),
            );
        })
        .create();

    app.get("/failure")
        .await
        .assert_status(301)
        .assert_header("location", "/recovered");
    app.get("/missing").await.assert_not_found();
}

#[tokio::test]
async fn missing_configuration_reaches_the_native_typed_error_handler() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_errors(|errors, _| {
            errors.render(|error: &Error, _, status| {
                matches!(error, Error::MissingConfiguration)
                    .then(|| Response::new("register the redirector provider").with_status(status))
            });
        })
        .with_middleware(|middleware, _| {
            middleware.append(
                RedirectsMissingPages::new(ConfigurationRedirector, "https://example.com").unwrap(),
            );
        })
        .create();

    app.get("/old")
        .await
        .assert_internal_server_error()
        .assert_see("register the redirector provider");
}

#[laravel::test]
fn invalid_environment_values_are_reported_by_native_validation() {
    for (key, value) in [
        ("MISSING_PAGE_REDIRECTOR_ENABLED", "perhaps"),
        ("MISSING_PAGE_REDIRECTOR_STATUS_CODES", "404,bad"),
        ("MISSING_PAGE_REDIRECTOR_STATUS_CODES", ","),
    ] {
        let env = Env::from_iter([(key, value)]);
        let _ = Config::from_env(&env);
        assert!(env.validate().is_err(), "{key}");
    }
}

fn listening() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_events(|events, _| {
            events.listen(|_: Event<RouteWasHit>| async {
                Err::<(), laravel::Error>(std::io::Error::other("listener failed").into())
            });
        })
        .with_middleware(|middleware, _| {
            middleware.append(
                RedirectsMissingPages::new(
                    RedirectRules::new([RedirectRule::new("/old", "/new").unwrap()]),
                    "https://example.com",
                )
                .unwrap(),
            );
        })
        .create()
}

#[laravel::test(app = listening)]
async fn native_listener_errors_propagate_instead_of_becoming_silent_misses(app: Application) {
    app.get("/old").await.assert_internal_server_error();
}
