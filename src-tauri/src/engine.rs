//! Engine binary resolution: prefer a newer engine downloaded into app-data
//! (nightly updater), then the bundled sidecar from resources, then bare
//! `yt-dlp` on PATH as a dev fallback.

use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum EngineOrigin {
    User(PathBuf),
    Bundled(PathBuf),
    Path(String),
}

pub struct EngineSources {
    pub user_engine: Option<PathBuf>,
    pub bundled_engine: Option<PathBuf>,
    pub fallback: String,
}

pub fn resolve_engine(sources: EngineSources) -> EngineOrigin {
    if let Some(user) = sources.user_engine.filter(|p| p.is_file()) {
        EngineOrigin::User(user)
    } else if let Some(bundled) = sources.bundled_engine.filter(|p| p.is_file()) {
        EngineOrigin::Bundled(bundled)
    } else {
        EngineOrigin::Path(sources.fallback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mkfile(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let p = dir.join(name);
        std::fs::write(&p, b"stub").unwrap();
        p
    }

    #[test]
    fn user_engine_wins_when_it_exists() {
        let user = mkfile(&std::env::temp_dir().join("winch_res_user"), "yt-dlp");
        let bundled = mkfile(&std::env::temp_dir().join("winch_res_bundled"), "yt-dlp");
        let resolved = resolve_engine(EngineSources {
            user_engine: Some(user.clone()),
            bundled_engine: Some(bundled),
            fallback: "yt-dlp".into(),
        });
        assert_eq!(resolved, EngineOrigin::User(user));
    }

    #[test]
    fn bundled_used_when_no_user_engine() {
        let bundled = mkfile(&std::env::temp_dir().join("winch_res_bundled2"), "yt-dlp");
        let resolved = resolve_engine(EngineSources {
            user_engine: None,
            bundled_engine: Some(bundled.clone()),
            fallback: "yt-dlp".into(),
        });
        assert_eq!(resolved, EngineOrigin::Bundled(bundled));
    }

    #[test]
    fn missing_user_engine_falls_back_to_bundled() {
        let bundled = mkfile(&std::env::temp_dir().join("winch_res_bundled3"), "yt-dlp");
        let resolved = resolve_engine(EngineSources {
            user_engine: Some(
                std::env::temp_dir()
                    .join("winch_res_user_missing")
                    .join("yt-dlp"),
            ),
            bundled_engine: Some(bundled.clone()),
            fallback: "yt-dlp".into(),
        });
        assert_eq!(resolved, EngineOrigin::Bundled(bundled));
    }

    #[test]
    fn dev_fallback_is_path_lookup() {
        let resolved = resolve_engine(EngineSources {
            user_engine: None,
            bundled_engine: None,
            fallback: "yt-dlp".into(),
        });
        assert_eq!(resolved, EngineOrigin::Path("yt-dlp".into()));
    }
}

/// Directory holding an engine's sibling tools (ffmpeg, ffprobe, deno), or
/// `None` when bare names on PATH should be used.
///
/// ffmpeg, ffprobe and deno ship with the app bundle, next to the *bundled*
/// yt-dlp. "Update engine" and a manual override swap in a different yt-dlp
/// whose directory holds no tools, so a real bundle always wins; the engine's
/// own directory is only used when it carries the tools itself (a dev
/// checkout, a self-contained override) or — for a broken bundle — so the
/// health check can name the file that is missing.
pub fn sibling_dir(bundled_engine: Option<&Path>, engine: Option<&Path>) -> Option<PathBuf> {
    // a bundle only counts when its yt-dlp is really there: a dev build has
    // no resources at all and must keep resolving the tools from PATH
    let bundled_dir = bundled_engine
        .filter(|p| p.is_file())
        .and_then(Path::parent);
    let engine_dir = engine.and_then(Path::parent);
    let mut candidates: Vec<PathBuf> = Vec::new();
    for dir in [bundled_dir, engine_dir].into_iter().flatten() {
        if !candidates.iter().any(|c| c == dir) {
            candidates.push(dir.to_path_buf());
        }
    }
    let holds_tools = |dir: &Path| {
        crate::health::is_executable_file(&dir.join(crate::health::binary_name("ffmpeg")))
    };
    candidates
        .iter()
        .find(|dir| holds_tools(dir))
        .cloned()
        // no tools anywhere: name the bundle, so a broken bundle is reported
        // as such instead of silently falling back to PATH
        .or_else(|| bundled_dir.map(Path::to_path_buf))
        .or_else(|| engine_dir.map(Path::to_path_buf))
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    fn dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("winch_layout_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A stub tool as the bundle names it on this OS (`.exe` on Windows) —
    /// `sibling_dir` looks the tools up under exactly that name.
    fn tool(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(crate::health::binary_name(name));
        std::fs::write(&path, b"stub").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&path).unwrap().permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&path, perms).unwrap();
        }
        path
    }

    /// A directory with the complete bundled set; returns its yt-dlp.
    fn full_set(dir: &Path) -> PathBuf {
        for name in ["yt-dlp", "ffmpeg", "ffprobe", "deno"] {
            tool(dir, name);
        }
        dir.join(crate::health::binary_name("yt-dlp"))
    }

    #[test]
    fn updated_engine_keeps_the_bundled_siblings() {
        // "Update engine" writes only yt-dlp into app-data
        let app_data = dir("app_data");
        let updated = tool(&app_data, "yt-dlp");
        let bundle = dir("bundle");
        let bundled = full_set(&bundle);
        let resolved = resolve_engine(EngineSources {
            user_engine: Some(updated.clone()),
            bundled_engine: Some(bundled.clone()),
            fallback: "yt-dlp".into(),
        });
        let EngineOrigin::User(engine) = resolved else {
            panic!("the newer app-data engine must still win");
        };
        assert_eq!(sibling_dir(Some(&bundled), Some(&engine)), Some(bundle));
    }

    #[test]
    fn bundled_engine_keeps_its_own_directory() {
        let bundle = dir("own_dir");
        let bundled = full_set(&bundle);
        let EngineOrigin::Bundled(engine) = resolve_engine(EngineSources {
            user_engine: None,
            bundled_engine: Some(bundled.clone()),
            fallback: "yt-dlp".into(),
        }) else {
            panic!("bundle must be used without an app-data engine");
        };
        assert_eq!(sibling_dir(Some(&bundled), Some(&engine)), Some(bundle));
    }

    #[test]
    fn override_without_a_bundle_uses_its_own_tools() {
        let custom = dir("custom");
        let engine = full_set(&custom);
        assert_eq!(sibling_dir(None, Some(&engine)), Some(custom));
    }

    #[test]
    fn lone_override_falls_back_to_the_bundle() {
        let newest = dir("newest");
        let engine = tool(&newest, "yt-dlp");
        let bundle = dir("bundle4");
        let bundled = full_set(&bundle);
        assert_eq!(sibling_dir(Some(&bundled), Some(&engine)), Some(bundle));
    }

    #[test]
    fn path_engine_without_a_bundle_uses_path_lookup() {
        assert_eq!(sibling_dir(None, None), None);
    }

    #[test]
    fn broken_bundle_is_named_as_the_missing_location() {
        // the bundle lost its tools: the health check must point at the
        // bundle, not at an app-data directory that never had them
        let app_data = dir("app_data6");
        let engine = tool(&app_data, "yt-dlp");
        let bundle = dir("broken");
        let bundled = tool(&bundle, "yt-dlp");
        assert_eq!(sibling_dir(Some(&bundled), Some(&engine)), Some(bundle));
    }
}
