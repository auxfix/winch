//! U-7 gate: **no synchronous Tauri command does I/O or starts a
//! process.** Sync commands run on the main thread and freeze the UI
//! (AGENTS.md rule 4), so every command that touches the disk, the
//! network or a subprocess must be `#[tauri::command(async)]`.
//!
//! The test below enumerates the commands actually registered in the
//! `generate_handler!` list (the registration is the source of truth —
//! a defined-but-unregistered command never runs) and reads each
//! command's `#[tauri::command]` / `#[tauri::command(async)]`
//! attribute from the same compiled source. A new **sync** command
//! fails the gate unless it lands in [`PURE_ALLOWLIST`], which only
//! provably pure commands may join; a stale allowlist entry (command
//! gone, or quietly made async) fails too.

/// Sync commands that stay synchronous on purpose, each provably pure:
///
/// - `migration_status`: returns the startup report cloned out of state
///   — no file, no network, no subprocess;
/// - `cancel_metadata`: sets an in-memory cancel flag in the metadata
///   registry — no I/O, no process.
const PURE_ALLOWLIST: [&str; 2] = ["migration_status", "cancel_metadata"];

/// The identifiers inside `generate_handler![…]` — the registered
/// commands. Panics when the registration block cannot be found or is
/// empty, so a refactor that moves it cannot silently neuter the gate.
fn registered_commands(source: &str) -> Vec<&str> {
    let start = source
        .find("generate_handler!")
        .unwrap_or_else(|| panic!("generate_handler! not found in lib.rs"));
    let open = source[start..]
        .find('[')
        .expect("generate_handler! without a bracket list")
        + start;
    let close = source[open..]
        .find(']')
        .expect("generate_handler! list never closed");
    let body = &source[open + 1..open + close];
    let names: Vec<&str> = body
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|s| !s.is_empty())
        .collect();
    assert!(
        !names.is_empty(),
        "generate_handler! list parsed empty — the gate is blind"
    );
    names
}

/// `(is defined, is async)` per command name, from the
/// `#[tauri::command]` / `#[tauri::command(async)]` attributes. Only
/// names followed by `fn <name>(` count, so helper functions and test
/// names never match.
fn command_definitions(source: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    let mut rest = source;
    while let Some(pos) = rest.find("#[tauri::command") {
        let after_attr = &rest[pos + "#[tauri::command".len()..];
        let attr_async = after_attr.trim_start().starts_with("(async)");
        let tail = &rest[pos..];
        if let Some(fn_pos) = tail.find("fn ") {
            // an `async fn` is async even without the explicit marker
            let decl_async =
                tail[fn_pos.saturating_sub(6)..fn_pos].ends_with("async ");
            let name_area = &tail[fn_pos + 3..];
            let name = name_area
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or("");
            if !name.is_empty() && name_area[name.len()..].starts_with('(') {
                out.push((name, attr_async || decl_async));
            }
        }
        rest = &rest[pos + "#[tauri::command".len()..];
    }
    out
}

#[test]
fn no_sync_command_does_io_or_starts_a_process() {
    let source = include_str!("lib.rs");
    let defs = command_definitions(source);
    let registered = registered_commands(source);

    for name in &registered {
        let def = defs
            .iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("command `{name}` is registered but has no #[tauri::command] definition in lib.rs"));
        if def.1 {
            continue; // async command — runs off the main thread
        }
        assert!(
            PURE_ALLOWLIST.contains(name),
            "sync command `{name}` is registered but not in the pure allowlist \
             (async_gate.rs). Either make it `#[tauri::command(async)]` — any \
             command that reads/writes files, touches the network or spawns a \
             process MUST be async (it would freeze the UI otherwise) — or add \
             it to PURE_ALLOWLIST with a one-line proof that it is pure."
        );
    }

    // stale allowlist entries are noise (and can hide a command that was
    // made async on purpose): every entry must be a registered sync command
    for allowed in &PURE_ALLOWLIST {
        assert!(
            registered.iter().any(|r| r == allowed),
            "allowlist entry `{allowed}` is not a registered command — remove it"
        );
        let def = defs
            .iter()
            .find(|(n, _)| n == allowed)
            .unwrap_or_else(|| panic!("allowlist entry `{allowed}` has no #[tauri::command] definition"));
        assert!(
            !def.1,
            "allowlist entry `{allowed}` is now async — remove it from PURE_ALLOWLIST"
        );
    }
}
