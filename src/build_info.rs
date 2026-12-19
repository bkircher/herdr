//! Build identity helpers.

pub const BASE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Short (12-char) git commit the binary was built from, or "unknown"
/// when build.rs could not determine one. Set via GIT_COMMIT_SHA.
pub const COMMIT_SHA: &str = env!("GIT_COMMIT_SHA");

pub fn channel() -> &'static str {
    non_empty(option_env!("HERDR_BUILD_CHANNEL")).unwrap_or("stable")
}

pub fn build_id() -> Option<&'static str> {
    non_empty(option_env!("HERDR_BUILD_ID"))
}

pub fn version() -> String {
    match channel() {
        "stable" => BASE_VERSION.to_string(),
        channel => match build_id() {
            Some(build_id) => format!("{BASE_VERSION}-{channel}.{build_id}"),
            None => format!("{BASE_VERSION}-{channel}"),
        },
    }
}

/// Human-facing version string, e.g. '0.9.5 (fc0f99a51234)'.
///
/// Deliberately separate from version(): that string is a machine
/// identity compared exactly across clients, servers, and update
/// manifests, so it must not gain the commit suffix.
pub fn display_version() -> String {
    let version = version();
    // Preview build ids already end with the short commit sha.
    if version.ends_with(COMMIT_SHA) {
        version
    } else {
        format!("{version} ({COMMIT_SHA})")
    }
}

pub fn is_preview() -> bool {
    channel() == "preview"
}

fn non_empty(value: Option<&'static str>) -> Option<&'static str> {
    value.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn stable_version_defaults_to_cargo_version() {
        assert!(!super::version().is_empty());
    }

    #[test]
    fn commit_sha_is_short_hex_or_unknown() {
        let sha = super::COMMIT_SHA;
        assert!(
            sha == "unknown"
                || (sha.len() == 12 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())),
            "unexpected commit sha: {sha}"
        );
    }

    #[test]
    fn display_version_includes_commit_sha() {
        let display = super::display_version();
        assert!(
            display.ends_with(super::COMMIT_SHA)
                || display.ends_with(&format!("({})", super::COMMIT_SHA)),
            "unexpected display version: {display}"
        );
    }
}
