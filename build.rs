//! Stamps the build with a `git describe` style version, e.g. `0.1.0`, `0.1.0-12-g1b09cb1`
//! or `0.1.0-12-g1b09cb1-dirty`. Release tags are named `vX.Y.Z`; the leading `v` is dropped.
//! Without git (e.g. a source tarball) it falls back to the Cargo.toml version.

use std::path::Path;
use std::process::Command;

fn main() {
    let pkg = std::env::var("CARGO_PKG_VERSION").unwrap();
    let version = describe().map_or(pkg.clone(), |d| {
        let d = d.strip_prefix('v').unwrap_or(&d).to_string();
        // no reachable tag: `--always` gave just the hash (maybe with -dirty)
        if d.starts_with(|c: char| c.is_ascii_digit()) && d.contains('.') {
            d
        } else {
            format!("{pkg}-g{d}")
        }
    });
    println!("cargo:rustc-env=TRACKKING_VERSION={version}");

    // Re-run when commits, tags or the working tree state change.
    if let Some(git) = git_dir() {
        for f in ["HEAD", "index", "packed-refs", "refs/tags", "refs/heads"] {
            let p = Path::new(&git).join(f);
            if p.exists() {
                println!("cargo:rerun-if-changed={}", p.display());
            }
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
}

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

fn describe() -> Option<String> {
    git(&[
        "describe", "--tags", "--long", "--always", "--dirty", "--match", "v[0-9]*",
    ])
    .map(|d| tidy(&d))
}

/// `--long` always gives `tag-N-ghash`; drop the `-0-ghash` part when sitting exactly on a tag.
fn tidy(d: &str) -> String {
    let (core, dirty) = match d.strip_suffix("-dirty") {
        Some(c) => (c, "-dirty"),
        None => (d, ""),
    };
    let parts: Vec<&str> = core.rsplitn(3, '-').collect();
    if parts.len() == 3 && parts[1] == "0" && parts[0].starts_with('g') {
        format!("{}{dirty}", parts[2])
    } else {
        d.to_string()
    }
}

fn git_dir() -> Option<String> {
    git(&["rev-parse", "--git-dir"])
}
