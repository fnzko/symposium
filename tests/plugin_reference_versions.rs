//! `[[plugins]]` references that name a version requirement.
//!
//! Releases outside the workspace sit in a fake cargo registry cache named by
//! `CARGO_HOME`, which is process-global, so these tests live in their own
//! binary. The cache also replaces crates.io as a cargo directory source, so
//! the `cargo fetch` that sync runs for a package outside the workspace
//! resolves against it without the network.

use std::path::Path;
use std::sync::OnceLock;

use symposium_testlib::{TestContext, TestMode, with_fixture};

const CACHED_SOURCES: &str = "registry/src/index.crates.io-1949cf8c6b5b557f";

fn cache_release(cargo_home: &Path, name: &str, version: &str) {
    let dir = cargo_home
        .join(CACHED_SOURCES)
        .join(format!("{name}-{version}"));
    let skill = dir.join(format!("skills/{name}-guide"));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(dir.join(".cargo-ok"), "{\"v\":1}").unwrap();
    std::fs::write(
        dir.join(".cargo-checksum.json"),
        "{\"files\":{},\"package\":null}",
    )
    .unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\n"),
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.rs"), "").unwrap();
    std::fs::write(
        skill.join("SKILL.md"),
        format!("---\nname: {name}-guide\ndescription: {name} guidance\n---\n{name} {version}\n"),
    )
    .unwrap();
}

/// `widget` 2.0.0, newer than the workspace's `widget` 1.4.0, and two
/// releases of `gadget`, which the workspace does not depend on.
fn cargo_home() -> &'static Path {
    static HOME: OnceLock<tempfile::TempDir> = OnceLock::new();
    HOME.get_or_init(|| {
        let home = tempfile::tempdir().unwrap();
        cache_release(home.path(), "widget", "2.0.0");
        cache_release(home.path(), "gadget", "1.0.0");
        cache_release(home.path(), "gadget", "2.0.0");
        let sources = toml::Value::String(
            home.path()
                .join(CACHED_SOURCES)
                .to_string_lossy()
                .into_owned(),
        );
        std::fs::write(
            home.path().join("config.toml"),
            format!(
                "[source.crates-io]\nreplace-with = \"cached\"\n\n\
                 [source.cached]\ndirectory = {sources}\n"
            ),
        )
        .unwrap();
        // SAFETY: each test calls this before anything else, and the others
        // wait on the lock until it is done, so nothing reads the
        // environment concurrently.
        unsafe { std::env::set_var("CARGO_HOME", home.path()) };
        home
    })
    .path()
}

/// Make the `widget-advice` registry plugin, active wherever the workspace
/// depends on `widget`, reference each of `sources` in order.
fn reference(ctx: &TestContext, sources: &[&str]) {
    let mut manifest = String::from("name = \"widget-advice\"\ndepends-on = [\"widget\"]\n");
    for source in sources {
        manifest.push_str(&format!("\n[[plugins]]\nsource.cargo = \"{source}\"\n"));
    }
    std::fs::write(
        ctx.sym
            .config_dir()
            .join("plugins/widget-advice/Symposium.toml"),
        manifest,
    )
    .unwrap();
}

/// The release each installed copy of `skill` came from.
fn installed_releases(ctx: &TestContext, skill: &str) -> Vec<String> {
    let skills_dir = ctx.workspace_root.as_ref().unwrap().join(".agents/skills");
    let Ok(entries) = std::fs::read_dir(&skills_dir) else {
        return Vec::new();
    };
    let mut releases: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(skill))
        .map(|entry| {
            let text = std::fs::read_to_string(entry.path().join("SKILL.md")).unwrap();
            text.lines().last().unwrap_or_default().to_string()
        })
        .collect();
    releases.sort();
    releases
}

async fn sync(ctx: &mut TestContext) -> anyhow::Result<()> {
    ctx.symposium(&["sync"]).await?;
    Ok(())
}

/// anchorbook: A-plugin-chain-version#workspace-match
#[tokio::test]
async fn a_requirement_the_workspace_release_satisfies_loads_that_release() {
    cargo_home();
    with_fixture(
        TestMode::SimulationOnly,
        &["chained-version0"],
        async |mut ctx| {
            reference(&ctx, &["widget>=1"]);
            ctx.symposium(&["init", "--add-agent", "codex"]).await?;
            sync(&mut ctx).await?;

            assert_eq!(
                installed_releases(&ctx, "widget-guide"),
                ["widget 1.4.0"],
                "the workspace's release, not the newer cached one the requirement also accepts"
            );
            Ok(())
        },
    )
    .await
    .unwrap();
}

/// anchorbook: A-plugin-chain-version#workspace-mismatch
#[tokio::test]
async fn a_requirement_the_workspace_release_fails_loads_nothing() {
    cargo_home();
    with_fixture(
        TestMode::SimulationOnly,
        &["chained-version0"],
        async |mut ctx| {
            reference(&ctx, &["widget>=2"]);
            ctx.symposium(&["init", "--add-agent", "codex"]).await?;
            sync(&mut ctx).await?;
            assert_eq!(
                installed_releases(&ctx, "widget-guide"),
                Vec::<String>::new(),
                "neither the workspace's 1.4.0 nor the cached 2.0.0 the requirement accepts"
            );

            reference(&ctx, &["widget"]);
            sync(&mut ctx).await?;
            assert_eq!(installed_releases(&ctx, "widget-guide"), ["widget 1.4.0"]);
            Ok(())
        },
    )
    .await
    .unwrap();
}

/// anchorbook: A-plugin-chain-version#outside-workspace
#[tokio::test]
async fn a_package_outside_the_workspace_loads_the_newest_release_the_requirement_accepts() {
    cargo_home();
    with_fixture(
        TestMode::SimulationOnly,
        &["chained-version0"],
        async |mut ctx| {
            reference(&ctx, &["gadget<2"]);
            ctx.symposium(&["init", "--add-agent", "codex"]).await?;
            sync(&mut ctx).await?;

            assert_eq!(installed_releases(&ctx, "gadget-guide"), ["gadget 1.0.0"]);
            Ok(())
        },
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn a_reference_that_does_not_apply_leaves_the_package_to_another_reference() {
    cargo_home();
    with_fixture(
        TestMode::SimulationOnly,
        &["chained-version0"],
        async |mut ctx| {
            ctx.symposium(&["init", "--add-agent", "codex"]).await?;
            for sources in [["widget>=2", "widget"], ["widget", "widget>=2"]] {
                reference(&ctx, &sources);
                sync(&mut ctx).await?;
                assert_eq!(
                    installed_releases(&ctx, "widget-guide"),
                    ["widget 1.4.0"],
                    "{sources:?}"
                );
            }
            Ok(())
        },
    )
    .await
    .unwrap();
}
