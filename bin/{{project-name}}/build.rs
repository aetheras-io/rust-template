use std::{env, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=ATB_CLI_GIT_COMMIT_HASH");

    let commit = env::var("ATB_CLI_GIT_COMMIT_HASH")
        .ok()
        .map(|hash| hash.trim().to_owned())
        .or_else(|| output(Command::new("git").args(["rev-parse", "--short", "HEAD"])))
        .unwrap_or_else(|| "unknown".to_owned());
    let branch = output(Command::new("git").args(["rev-parse", "--abbrev-ref", "HEAD"]))
        .unwrap_or_else(|| "unknown".to_owned());

    let head_ref = output(Command::new("git").args(["symbolic-ref", "--quiet", "HEAD"]));
    let mut git_paths = Command::new("git");
    git_paths.args(["rev-parse", "--path-format=absolute", "--git-path", "HEAD"]);
    if let Some(head_ref) = &head_ref {
        git_paths.args(["--git-path", head_ref]);
    }
    if let Some(paths) = output(&mut git_paths) {
        for path in paths.lines() {
            println!("cargo::rerun-if-changed={path}");
        }
    }

    let platform = env::var("HOST").expect("Cargo sets HOST");
    let rustc = env::var_os("RUSTC").expect("Cargo sets RUSTC");
    let rustc_info = output(Command::new(rustc).arg("-vV"))
        .and_then(|version| {
            let release = version
                .lines()
                .find_map(|line| line.strip_prefix("release: "))?;
            let channel = match release.split_once('-').map(|(_, pre)| pre) {
                Some(pre) if pre.starts_with("beta") => "Beta",
                Some("nightly") => "Nightly",
                Some(_) => "Dev",
                None => "Stable",
            };
            Some(format!("{release}-{channel}"))
        })
        .unwrap_or_default();

    let version = env!("CARGO_PKG_VERSION");
    let commit_separator = if commit.is_empty() { "" } else { "-" };
    println!(
        "cargo::rustc-env=ATB_CLI_IMPL_VERSION={version}{commit_separator}{commit}-{platform}"
    );
    println!("cargo::rustc-env=ATB_CLI_GIT_COMMIT_HASH={commit}");
    println!("cargo::rustc-env=ATB_CLI_GIT_BRANCH={branch}");
    println!("cargo::rustc-env=ATB_CLI_PLATFORM={platform}");
    println!("cargo::rustc-env=ATB_CLI_RUSTC_INFO={rustc_info}");
}

fn output(command: &mut Command) -> Option<String> {
    let output = command.output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
