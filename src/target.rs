use url::Url;

use crate::Error;

pub(crate) fn parse_origin(origin: &str) -> Result<Url, Error> {
    let url = Url::parse(origin).map_err(|_| Error::InvalidOrigin(origin.to_owned()))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::InvalidOrigin(origin.to_owned()));
    }
    Ok(url)
}

pub(crate) fn target_url(origin: &Url, target: &str) -> Result<Url, Error> {
    if !target.is_ascii()
        || target
            .bytes()
            .any(|byte| byte <= b' ' || byte == b'\\' || byte == 127)
        || target.starts_with("//")
    {
        return Err(Error::InvalidTarget(target.to_owned()));
    }
    let url = if target.starts_with('/') {
        origin.join(target)
    } else if target.starts_with("https://") || target.starts_with("http://") {
        Url::parse(target)
    } else {
        return Err(Error::InvalidTarget(target.to_owned()));
    }
    .map_err(|_| Error::InvalidTarget(target.to_owned()))?;
    if url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {
        return Err(Error::InvalidTarget(target.to_owned()));
    }
    Ok(url)
}
