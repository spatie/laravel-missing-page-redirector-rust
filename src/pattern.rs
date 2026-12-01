use regex::Regex;

use crate::Error;

pub(crate) fn compile(source: &str) -> Result<(Regex, Vec<&str>), Error> {
    let invalid = || Error::InvalidRule(source.to_owned());
    if !source.starts_with('/') || source.starts_with("//") {
        return Err(invalid());
    }
    let mut expression = String::from("^");
    let mut parameters = Vec::new();
    let mut rest = source;
    let mut optional = false;
    while !rest.is_empty() {
        if rest.starts_with("/{") && rest.find('}').is_some_and(|end| rest[..end].ends_with('?')) {
            let end = rest.find('}').ok_or_else(invalid)?;
            let name = &rest[2..end - 1];
            add_parameter(name, &mut parameters).map_err(|()| invalid())?;
            expression.extend(["(?:/(?P<", name, ">[^/]+))?"]);
            rest = &rest[end + 1..];
            optional = true;
        } else if let Some(after) = rest.strip_prefix('{') {
            if optional {
                return Err(invalid());
            }
            let end = after.find('}').ok_or_else(invalid)?;
            let name = &after[..end];
            add_parameter(name, &mut parameters).map_err(|()| invalid())?;
            expression.extend(["(?P<", name, ">[^/]+?)"]);
            rest = &after[end + 1..];
        } else if rest.starts_with('*') && !optional {
            add_parameter("wildcard", &mut parameters).map_err(|()| invalid())?;
            expression.push_str("(?P<wildcard>.*)");
            rest = &rest[1..];
        } else {
            let character = rest.chars().next().ok_or_else(invalid)?;
            if optional || matches!(character, '{' | '}' | '*' | '?' | '#' | '\\') {
                return Err(invalid());
            }
            expression.push_str(&regex::escape(&character.to_string()));
            rest = &rest[character.len_utf8()..];
        }
    }
    expression.push('$');
    let pattern = Regex::new(&expression).map_err(|_| invalid())?;
    Ok((pattern, parameters))
}

fn add_parameter<'a>(name: &'a str, parameters: &mut Vec<&'a str>) -> Result<(), ()> {
    if !name
        .bytes()
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic())
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        || parameters.contains(&name)
    {
        return Err(());
    }
    parameters.push(name);
    Ok(())
}
