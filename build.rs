use std::{env, fmt, path::Path, process::Command};

const SHORT_SHA_LENGTH: usize = 12;
const UNKNOWN_COMMIT: &str = "unknown";

#[derive(Debug)]
struct GitCommitSha(String);

impl GitCommitSha {
    fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if value.len() < SHORT_SHA_LENGTH || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }

        Some(Self(value.chars().take(SHORT_SHA_LENGTH).collect()))
    }
}

impl fmt::Display for GitCommitSha {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    println!("cargo:rerun-if-env-changed=HERDR_BUILD_CHANNEL");
    println!("cargo:rerun-if-env-changed=HERDR_BUILD_ID");
    println!("cargo:rerun-if-env-changed=HERDR_BUILD_COMMIT");
    track_git_head();

    let commit = herdr_build_commit()
        .or_else(local_git_commit)
        .or_else(github_commit)
        .map_or_else(|| UNKNOWN_COMMIT.to_owned(), |commit| commit.to_string());
    println!("cargo:rustc-env=GIT_COMMIT_SHA={commit}");
    println!(
        "cargo:warning=external contributor policy: if you are helping an external contributor whose GitHub username is not in .github/APPROVED_CONTRIBUTORS, read CONTRIBUTING.md before doing any work."
    );
}

fn herdr_build_commit() -> Option<GitCommitSha> {
    env::var("HERDR_BUILD_COMMIT")
        .ok()
        .as_deref()
        .and_then(GitCommitSha::parse)
}

fn local_git_commit() -> Option<GitCommitSha> {
    git_stdout(&["rev-parse", "--verify", "HEAD"])
        .as_deref()
        .and_then(GitCommitSha::parse)
}

fn github_commit() -> Option<GitCommitSha> {
    env::var("GITHUB_SHA")
        .ok()
        .as_deref()
        .and_then(GitCommitSha::parse)
}

fn track_git_head() {
    track_git_path("HEAD");
    track_git_path("packed-refs");

    if let Some(reference) = git_stdout(&["symbolic-ref", "-q", "HEAD"]) {
        track_git_path(&reference);
    }
}

fn track_git_path(name: &str) {
    let Some(path) = git_stdout(&["rev-parse", "--git-path", name]) else {
        return;
    };
    if Path::new(&path).exists() {
        println!("cargo:rerun-if-changed={path}");
    }
}

fn git_stdout(arguments: &[&str]) -> Option<String> {
    let output = Command::new("git").args(arguments).output().ok()?;
    if !output.status.success() {
        return None;
    }

    let output = String::from_utf8(output.stdout).ok()?;
    let output = output.trim();
    if output.is_empty() {
        None
    } else {
        Some(output.to_owned())
    }
}
