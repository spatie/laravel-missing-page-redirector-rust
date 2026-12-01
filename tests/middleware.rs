//! Exercises the public middleware through the real framework HTTP kernel.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use laravel::Application;
use laravel::config::Env;
use laravel::http::{Method, Response, StatusCode};
use laravel::testing::MakesHttpRequests;
use spatie_missing_page_redirector::{
    Error, RedirectRequest, RedirectRule, RedirectRules, Redirector, RedirectsMissingPages,
};

fn app(provider: impl Redirector) -> Application {
    application(RedirectsMissingPages::new(provider, "https://example.com").unwrap())
}

fn application(middleware: impl laravel::http::Middleware) -> Application {
    Application::configure()
        .replace_env(Env::default())
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/existing", || async { "real route" });
                routes.get("/gone", || async {
                    Response::new("custom missing page")
                        .with_status(StatusCode::NOT_FOUND)
                        .with_header("x-original", "preserved")
                });
                routes.get("/failure", || async {
                    Response::new("failed").with_status(StatusCode::INTERNAL_SERVER_ERROR)
                });
                routes.get("/forbidden", || async {
                    Response::new("forbidden").with_status(StatusCode::FORBIDDEN)
                });
                routes.get("/redirect", || async {
                    Response::new(())
                        .with_status(StatusCode::TEMPORARY_REDIRECT)
                        .with_header("location", "/original")
                });
                routes.post("/gone", || async {
                    Response::new("missing post").with_status(StatusCode::NOT_FOUND)
                });
            });
        })
        .with_middleware(move |config, _| {
            config.trust_hosts(["localhost", "example.com", "attacker.test"]);
            config.append(middleware);
        })
        .create()
}

fn rules(pairs: &[(&str, &str)]) -> RedirectRules {
    RedirectRules::new(
        pairs
            .iter()
            .map(|(from, to)| RedirectRule::new(from, to).unwrap()),
    )
}

#[tokio::test]
async fn existing_routes_and_non_missing_responses_win_over_rules() {
    let app = app(rules(&[
        ("/existing", "/wrong"),
        ("/failure", "/wrong"),
        ("/forbidden", "/wrong"),
        ("/redirect", "/wrong"),
    ]));
    app.get("/existing")
        .await
        .assert_ok()
        .assert_see("real route");
    app.get("/failure")
        .await
        .assert_status(500)
        .assert_see("failed");
    app.get("/forbidden").await.assert_status(403);
    app.get("/redirect")
        .await
        .assert_status(307)
        .assert_header("location", "/original");
}

#[tokio::test]
async fn recovers_missing_routes_and_handler_404s_but_keeps_unmatched_response_intact() {
    let app = app(rules(&[("/old", "/existing"), ("/gone", "/existing")]));
    app.get("/old")
        .await
        .assert_status(301)
        .assert_header("location", "/existing");
    app.get("/old")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("real route");
    app.get("/gone")
        .await
        .assert_status(301)
        .assert_header("location", "/existing");
    app.get("/unknown").await.assert_not_found();
    let app = self::app(RedirectRules::default());
    app.get("/gone")
        .await
        .assert_not_found()
        .assert_header("x-original", "preserved")
        .assert_see("custom missing page");
}

#[tokio::test]
async fn head_redirects_but_unsafe_methods_and_method_mismatches_do_not() {
    let app = app(rules(&[("/old", "/existing"), ("/gone", "/existing")]));
    app.request(Method::HEAD, "/old")
        .await
        .assert_status(301)
        .assert_header("location", "/existing");
    app.post("/gone")
        .await
        .assert_not_found()
        .assert_see("missing post");
    app.post("/existing").await.assert_status(405);
}

#[tokio::test]
async fn first_match_and_each_configured_status_are_preserved() {
    for status in [301, 302, 303, 307, 308] {
        let app = app(RedirectRules::new([
            RedirectRule::new("/old/{slug}", "/first/{slug}")
                .unwrap()
                .status(StatusCode::from_u16(status).unwrap())
                .unwrap(),
            RedirectRule::new("/old/test", "/second").unwrap(),
        ]));
        app.get("/old/test")
            .await
            .assert_status(status)
            .assert_header("location", "/first/test");
    }
}

#[tokio::test]
async fn captures_named_embedded_optional_and_wildcard_segments() {
    let app = app(rules(&[
        ("/posts/{id}-{slug}", "/{id}/{slug}"),
        ("/old/{one?}/{two?}", "/new/{one}/{two}"),
        ("/archive/*", "/articles/{wildcard}"),
    ]));
    for (path, target) in [
        ("/posts/123-long-title", "/123/long-title"),
        ("/old", "/new"),
        ("/old/one", "/new/one"),
        ("/old/one/two", "/new/one/two"),
        ("/archive/2020/post", "/articles/2020/post"),
    ] {
        app.get(path)
            .await
            .assert_status(301)
            .assert_header("location", target);
    }
    app.get("/old/one/two/extra").await.assert_not_found();
    app.get("/OLD").await.assert_not_found();
}

#[tokio::test]
async fn encoded_paths_and_query_bytes_are_not_decoded_or_reencoded() {
    let app = app(RedirectRules::new([
        RedirectRule::new("/old/{slug}", "/new/{slug}")
            .unwrap()
            .preserve_query(true),
        RedirectRule::new("/fixed", "/new?own=a%2Bb#section")
            .unwrap()
            .preserve_query(true),
        RedirectRule::new("/drop", "/new").unwrap(),
    ]));
    app.get("/old/caf%C3%A9%2Fpart?tag=a%2Bb&tag=c+d&empty=")
        .await
        .assert_status(301)
        .assert_header("location", "/new/caf%C3%A9%2Fpart?tag=a%2Bb&tag=c+d&empty=");
    app.get("/fixed?ignored=yes")
        .await
        .assert_header("location", "/new?own=a%2Bb#section");
    app.get("/drop?ignored=yes")
        .await
        .assert_header("location", "/new");
}

#[tokio::test]
async fn substitutions_are_single_pass_and_cannot_create_network_path_redirects() {
    let app = app(rules(&[
        ("/old/{one}/{two}", "/new/{one}/{two}"),
        ("/wild/*", "/{wildcard}"),
    ]));
    app.get("/old/{two}/value")
        .await
        .assert_status(301)
        .assert_header("location", "/new/{two}/value");
    app.get("/wild//attacker.test").await.assert_not_found();
}

#[derive(Debug, Default)]
struct Data {
    posts: HashMap<String, String>,
    redirects: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
struct LegacyUrls(Arc<RwLock<Data>>);

impl Redirector for LegacyUrls {
    async fn redirects(&self, request: &RedirectRequest) -> laravel::Result<RedirectRules> {
        let data = self.0.read().unwrap();
        let slug = request
            .path()
            .trim_start_matches('/')
            .split('/')
            .next()
            .unwrap();
        if let Some(target) = data.posts.get(slug) {
            return Ok(RedirectRules::new([RedirectRule::new(
                &format!("/{slug}"),
                target,
            )?]));
        }
        Ok(RedirectRules::new(
            data.redirects
                .iter()
                .map(|(old, new)| RedirectRule::new(old, new))
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

#[tokio::test]
async fn provider_observes_updated_post_slugs_and_redirect_rows_after_startup() {
    let provider = LegacyUrls::default();
    let app = app(provider.clone());
    app.get("/old-slug").await.assert_not_found();
    {
        let mut data = provider.0.write().unwrap();
        data.posts
            .insert("old-slug".to_owned(), "/42-current-slug".to_owned());
        data.redirects
            .push(("/old-slug".to_owned(), "/wrong".to_owned()));
        data.redirects
            .push(("/old-page".to_owned(), "/new-page".to_owned()));
    }
    app.get("/old-slug")
        .await
        .assert_header("location", "/42-current-slug");
    app.get("/old-slug/extra").await.assert_not_found();
    app.get("/old-page")
        .await
        .assert_header("location", "/new-page");
    provider.0.write().unwrap().redirects[1].1 = "/newer-page".to_owned();
    app.get("/old-page")
        .await
        .assert_header("location", "/newer-page");
}

#[tokio::test]
async fn external_redirects_require_explicit_origins_not_an_incoming_host() {
    let configured = rules(&[
        ("/old", "https://attacker.test/new?fixed=1"),
        ("/insecure", "http://attacker.test/new"),
        ("/other-port", "https://attacker.test:8443/new"),
        ("/local", "/new"),
    ]);
    let app = app(configured.clone());
    app.get("/old")
        .header("host", "attacker.test")
        .header("x-forwarded-host", "attacker.test")
        .await
        .assert_not_found();
    app.get("/local")
        .header("host", "attacker.test")
        .await
        .assert_header("location", "/new");
    let app = application(
        RedirectsMissingPages::new(configured, "https://example.com")
            .unwrap()
            .allow_external_origin("https://ATTACKER.test:443")
            .unwrap(),
    );
    app.get("/old")
        .await
        .assert_status(301)
        .assert_header("location", "https://attacker.test/new?fixed=1");
    app.get("/insecure").await.assert_not_found();
    app.get("/other-port").await.assert_not_found();
}

#[tokio::test]
async fn direct_normalized_fragment_and_multi_rule_cycles_leave_404s() {
    let app = app(rules(&[
        ("/same", "/same#fragment"),
        ("/absolute", "https://EXAMPLE.com:443/absolute"),
        ("/normalized", "/other/../normalized"),
        ("/a/{id}", "/b/{id}"),
        ("/b/{id}", "/a/{id}"),
        ("/c", "https://example.com/d"),
        ("/d", "/c"),
        ("/expand/*", "/expand/more/{wildcard}"),
        ("/double/*", "/double/{wildcard}{wildcard}"),
    ]));
    for path in [
        "/same",
        "/absolute",
        "/normalized",
        "/a/7",
        "/b/7",
        "/c",
        "/expand/start",
        "/double/start",
    ] {
        app.get(path).await.assert_not_found();
    }
}

#[derive(Debug)]
struct BrokenProvider;

impl Redirector for BrokenProvider {
    async fn redirects(&self, _request: &RedirectRequest) -> laravel::Result<RedirectRules> {
        Err(std::io::Error::other("redirect storage unavailable").into())
    }
}

#[tokio::test]
async fn provider_failures_are_reported_but_provider_is_not_called_for_existing_pages() {
    let app = app(BrokenProvider);
    app.get("/existing").await.assert_ok();
    app.get("/old").await.assert_internal_server_error();
}

#[test]
fn rejects_unsafe_targets_malformed_patterns_and_non_redirect_statuses() {
    for target in [
        "//evil.test/path",
        "/\\evil.test",
        "javascript:alert(1)",
        "https://user:pass@evil.test/",
        "/new\r\nLocation:evil",
        "relative/path",
    ] {
        let result = RedirectRule::new("/old", target);
        assert!(
            matches!(result, Err(Error::InvalidTarget(_))),
            "{target}: {result:?}"
        );
    }
    for (source, target) in [
        ("/old/{id}", "https://{id}.test/new"),
        ("/old/{id}", "/{unknown}"),
        ("/old/{id}/{id}", "/new"),
        ("/old/{id?}/required", "/new"),
        ("/old/*/*", "/new"),
    ] {
        let result = RedirectRule::new(source, target);
        assert!(
            matches!(result, Err(Error::InvalidRule(_))),
            "{source} -> {target}: {result:?}"
        );
    }
    assert!(matches!(
        RedirectRule::new("/old", "/new")
            .unwrap()
            .status(StatusCode::OK),
        Err(Error::InvalidStatus(StatusCode::OK))
    ));
    assert!(matches!(
        RedirectsMissingPages::new(RedirectRules::default(), "https://example.com/subpath"),
        Err(Error::InvalidOrigin(_))
    ));
}
