//! `yvim_plugin` — Plugin system for YVIM.
//!
//! Provides a [`Plugin`] trait, [`PluginManager`] for lifecycle management,
//! and [`PluginConfig`] for per-plugin settings. Both Lua and WASM plugins
//! are supported at the infrastructure level; concrete runtimes are plugged
//! in later.

#![warn(missing_docs)]

pub mod config;
pub mod error;
pub mod event;
pub mod manager;
pub mod plugin;

pub use config::{PluginConfig, PluginType};
pub use error::{PluginError, Result};
pub use event::PluginEvent;
pub use manager::PluginManager;
pub use plugin::{Plugin, StubPlugin, load_plugin_config};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::DEFAULT_PLUGIN_DIR;
    use quickcheck::{Arbitrary, Gen, quickcheck};
    use serde_json::json;
    use std::collections::HashMap;

    // ------------------------------------------------------------------
    // PluginConfig
    // ------------------------------------------------------------------

    #[test]
    fn test_config_new_defaults() {
        let config = PluginConfig::new("foo", PluginType::Lua, "init.lua");
        assert_eq!(config.name, "foo");
        assert_eq!(config.plugin_type, PluginType::Lua);
        assert_eq!(config.entry, "init.lua");
        assert_eq!(config.version, "0.1.0");
        assert!(config.description.is_empty());
        assert!(config.enabled);
        assert!(config.events.is_empty());
        assert!(config.settings.is_empty());
    }

    #[test]
    fn test_config_default_values() {
        let config = PluginConfig::default();
        assert!(config.name.is_empty());
        assert!(config.description.is_empty());
        assert_eq!(config.version, "0.1.0");
        assert_eq!(config.plugin_type, PluginType::Lua);
        assert!(config.entry.is_empty());
        assert!(config.enabled);
        assert!(config.settings.is_empty());
        assert!(config.events.is_empty());
    }

    #[test]
    fn test_config_subscribes_to_empty_receives_all() {
        let config = PluginConfig::new("x", PluginType::Wasm, "x.wasm");
        assert!(config.subscribes_to(""));
        assert!(config.subscribes_to("editor_started"));
        assert!(config.subscribes_to("anything_at_all"));
    }

    #[test]
    fn test_config_subscribes_to_exact_match_only() {
        let mut config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        config.events = vec!["buffer_opened".to_string()];
        assert!(config.subscribes_to("buffer_opened"));
        assert!(!config.subscribes_to("buffer_opened_extra"));
        assert!(!config.subscribes_to("BufferOpened"));
        assert!(!config.subscribes_to("buffer_closed"));
    }

    #[test]
    fn test_config_subscribes_to_with_duplicates() {
        let mut config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        config.events = vec!["a".to_string(), "a".to_string(), "b".to_string()];
        assert!(config.subscribes_to("a"));
        assert!(config.subscribes_to("b"));
        assert!(!config.subscribes_to("c"));
    }

    #[test]
    fn test_config_serde_full_roundtrip() {
        let mut config = PluginConfig::new("full", PluginType::Native, "lib.so");
        config.description = "desc".into();
        config.version = "2.3.4".into();
        config.enabled = false;
        config.events = vec!["editor_started".to_string(), "buffer_saved".to_string()];
        config.settings.insert("level".into(), json!(42));

        let json = config.to_json().unwrap();
        let parsed = PluginConfig::from_json(&json).unwrap();
        assert_eq!(config, parsed);
    }

    #[test]
    fn test_config_from_json_missing_required_field() {
        let result = PluginConfig::from_json(r#"{"plugin_type":"Lua","entry":"init.lua"}"#);
        assert!(result.is_err());
    }

    #[test]
    fn test_config_from_json_invalid_type() {
        // Variant names are case-sensitive.
        let result =
            PluginConfig::from_json(r#"{"name":"x","plugin_type":"lua","entry":"init.lua"}"#);
        assert!(result.is_err());
    }

    #[test]
    fn test_config_to_json_pretty() {
        let config = PluginConfig::new("pretty", PluginType::Lua, "init.lua");
        let json = config.to_json().unwrap();
        assert!(json.contains("pretty"));
        assert!(json.contains("init.lua"));
    }

    #[test]
    fn test_plugin_type_display() {
        assert_eq!(PluginType::Lua.to_string(), "lua");
        assert_eq!(PluginType::Wasm.to_string(), "wasm");
        assert_eq!(PluginType::Native.to_string(), "native");
    }

    #[test]
    fn test_plugin_type_serde_roundtrip() {
        for ty in [PluginType::Lua, PluginType::Wasm, PluginType::Native] {
            let s = serde_json::to_string(&ty).unwrap();
            let parsed: PluginType = serde_json::from_str(&s).unwrap();
            assert_eq!(ty, parsed);
        }
    }

    // ------------------------------------------------------------------
    // PluginEvent
    // ------------------------------------------------------------------

    #[test]
    fn test_event_names_all_variants() {
        assert_eq!(PluginEvent::EditorStarted.name(), "editor_started");
        assert_eq!(PluginEvent::EditorShutdown.name(), "editor_shutdown");
        assert_eq!(
            PluginEvent::BufferOpened { path: "/a".into() }.name(),
            "buffer_opened"
        );
        assert_eq!(
            PluginEvent::BufferSaved { path: "/b".into() }.name(),
            "buffer_saved"
        );
        assert_eq!(
            PluginEvent::ModeChanged {
                from: "n".into(),
                to: "i".into()
            }
            .name(),
            "mode_changed"
        );
        assert_eq!(
            PluginEvent::KeyPressed { key: "a".into() }.name(),
            "key_pressed"
        );
        assert_eq!(
            PluginEvent::Custom {
                name: "my_event".into(),
                payload: "{}".into()
            }
            .name(),
            "custom"
        );
    }

    #[test]
    fn test_event_equality_and_hash() {
        let a = PluginEvent::BufferOpened { path: "x".into() };
        let b = PluginEvent::BufferOpened { path: "x".into() };
        let c = PluginEvent::BufferOpened { path: "y".into() };
        assert_eq!(a, b);
        assert_ne!(a, c);
        // Hash is consistent.
        use std::hash::{DefaultHasher, Hash, Hasher};
        let hash = |e: &PluginEvent| {
            let mut h = DefaultHasher::new();
            e.hash(&mut h);
            h.finish()
        };
        assert_eq!(hash(&a), hash(&b));
    }

    #[test]
    fn test_event_serde_roundtrip_variants() {
        let events = vec![
            PluginEvent::EditorStarted,
            PluginEvent::EditorShutdown,
            PluginEvent::BufferOpened {
                path: "/tmp/a".into(),
            },
            PluginEvent::BufferSaved {
                path: "/tmp/b".into(),
            },
            PluginEvent::ModeChanged {
                from: "normal".into(),
                to: "insert".into(),
            },
            PluginEvent::KeyPressed {
                key: "<C-a>".into(),
            },
            PluginEvent::Custom {
                name: "x".into(),
                payload: "payload".into(),
            },
        ];
        for event in events {
            let s = serde_json::to_string(&event).unwrap();
            let parsed: PluginEvent = serde_json::from_str(&s).unwrap();
            assert_eq!(event, parsed);
        }
    }

    // ------------------------------------------------------------------
    // StubPlugin
    // ------------------------------------------------------------------

    #[test]
    fn test_stub_plugin_lifecycle() {
        let config = PluginConfig::new("test", PluginType::Lua, "init.lua");
        let mut stub = StubPlugin::new(config);

        assert!(!stub.is_active());
        stub.init().unwrap();
        assert!(stub.is_active());

        let event = PluginEvent::EditorStarted;
        stub.on_event(&event).unwrap();
        assert_eq!(stub.events_received().len(), 1);

        stub.shutdown().unwrap();
        assert!(!stub.is_active());
    }

    #[test]
    fn test_stub_plugin_rejects_events_when_inactive() {
        let config = PluginConfig::new("test", PluginType::Wasm, "plugin.wasm");
        let mut stub = StubPlugin::new(config);
        // not initialized
        let result = stub.on_event(&PluginEvent::EditorStarted);
        assert!(result.is_err());
    }

    #[test]
    fn test_stub_plugin_init_fails_without_entry() {
        let config = PluginConfig::new("bad", PluginType::Lua, "");
        let mut stub = StubPlugin::new(config);
        assert!(stub.init().is_err());
    }

    #[test]
    fn test_stub_plugin_shutdown_when_inactive() {
        let mut stub = StubPlugin::new(PluginConfig::new("x", PluginType::Lua, "init.lua"));
        assert!(!stub.is_active());
        // Shutdown before init is a no-op and should not error.
        stub.shutdown().unwrap();
        assert!(!stub.is_active());
    }

    #[test]
    fn test_stub_plugin_event_filtered_by_subscription() {
        let mut config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        config.events = vec!["editor_started".to_string()];
        let mut stub = StubPlugin::new(config);
        stub.init().unwrap();

        stub.on_event(&PluginEvent::EditorStarted).unwrap();
        stub.on_event(&PluginEvent::EditorShutdown).unwrap();
        stub.on_event(&PluginEvent::BufferOpened { path: "p".into() })
            .unwrap();

        assert_eq!(stub.events_received().len(), 1);
        assert_eq!(stub.events_received()[0], PluginEvent::EditorStarted);
    }

    #[test]
    fn test_stub_plugin_disabled_does_not_record_events() {
        let mut config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        config.events = vec!["editor_started".to_string()];
        let mut stub = StubPlugin::new(config);
        stub.init().unwrap();
        stub.config_mut().enabled = false;

        // is_active checks active && enabled.
        assert!(!stub.is_active());
        // Manager will skip inactive plugins, but calling on_event directly
        // still returns an error.
        assert!(stub.on_event(&PluginEvent::EditorStarted).is_err());
        assert!(stub.events_received().is_empty());
    }

    #[test]
    fn test_stub_plugin_clear_events() {
        let mut stub = StubPlugin::new(PluginConfig::new("x", PluginType::Lua, "init.lua"));
        stub.init().unwrap();
        stub.on_event(&PluginEvent::EditorStarted).unwrap();
        assert_eq!(stub.events_received().len(), 1);
        stub.clear_events();
        assert!(stub.events_received().is_empty());
    }

    #[test]
    fn test_stub_plugin_as_any_downcast() {
        let config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        let stub = StubPlugin::new(config);
        let plugin: &dyn Plugin = &stub;
        assert!(plugin.as_any().downcast_ref::<StubPlugin>().is_some());
    }

    // ------------------------------------------------------------------
    // load_plugin_config
    // ------------------------------------------------------------------

    #[test]
    fn test_load_plugin_config_from_json() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("my_plugin");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(
            dir.join("plugin.json"),
            r#"{"name":"my_plugin","description":"test","version":"1.0.0","plugin_type":"Lua","entry":"init.lua","enabled":true}"#,
        )
        .unwrap();

        let config = load_plugin_config(&dir).unwrap();
        assert_eq!(config.name, "my_plugin");
        assert_eq!(config.version, "1.0.0");
        assert_eq!(config.plugin_type, PluginType::Lua);
    }

    #[test]
    fn test_load_plugin_config_from_toml() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("my_plugin");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(
            dir.join("plugin.toml"),
            r#"
name = "my_toml_plugin"
description = "TOML test plugin"
version = "2.0.0"
plugin_type = "Wasm"
entry = "plugin.wasm"
events = ["editor_started"]

[settings]
foo = "bar"
"#,
        )
        .unwrap();

        let config = load_plugin_config(&dir).unwrap();
        assert_eq!(config.name, "my_toml_plugin");
        assert_eq!(config.version, "2.0.0");
        assert_eq!(config.plugin_type, PluginType::Wasm);
        assert_eq!(config.entry, "plugin.wasm");
        assert!(config.subscribes_to("editor_started"));
        assert_eq!(config.settings.get("foo").unwrap(), "bar");
    }

    #[test]
    fn test_load_plugin_config_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let result = load_plugin_config(tmp.path());
        assert!(result.is_err());
    }

    #[test]
    fn test_load_plugin_config_json_takes_precedence() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("plugin");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(
            dir.join("plugin.json"),
            r#"{"name":"json_plugin","plugin_type":"Lua","entry":"init.lua"}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("plugin.toml"),
            r#"name = "toml_plugin"
plugin_type = "Wasm"
entry = "plugin.wasm""#,
        )
        .unwrap();

        let config = load_plugin_config(&dir).unwrap();
        assert_eq!(config.name, "json_plugin");
        assert_eq!(config.plugin_type, PluginType::Lua);
        assert_eq!(config.entry, "init.lua");
    }

    #[test]
    fn test_load_plugin_config_invalid_json() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("plugin");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("plugin.json"), "not json").unwrap();
        assert!(load_plugin_config(&dir).is_err());
    }

    #[test]
    fn test_load_plugin_config_invalid_toml() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("plugin");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("plugin.toml"), "not toml = =").unwrap();
        assert!(load_plugin_config(&dir).is_err());
    }

    #[test]
    fn test_load_plugin_config_missing_required_field() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("plugin");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(
            dir.join("plugin.json"),
            r#"{"plugin_type":"Lua","entry":"init.lua"}"#,
        )
        .unwrap();
        assert!(load_plugin_config(&dir).is_err());
    }

    #[test]
    fn test_load_plugin_config_empty_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("plugin");
        std::fs::create_dir(&dir).unwrap();
        assert!(load_plugin_config(&dir).is_err());
    }

    #[test]
    fn test_load_plugin_config_not_a_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("plugin");
        std::fs::write(&file, "x").unwrap();
        assert!(load_plugin_config(&file).is_err());
    }

    // ------------------------------------------------------------------
    // PluginManager
    // ------------------------------------------------------------------

    #[test]
    fn test_manager_default_dir_ends_with_default() {
        let mgr = PluginManager::new();
        let dir = mgr.plugin_dir();
        assert!(
            dir.as_os_str()
                .to_string_lossy()
                .ends_with(DEFAULT_PLUGIN_DIR)
        );
    }

    #[test]
    fn test_manager_register_and_event_dispatch() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let mut config = PluginConfig::new("echo", PluginType::Lua, "init.lua");
        config.events = vec!["editor_started".to_string()];
        mgr.register(Box::new(StubPlugin::new(config))).unwrap();

        mgr.dispatch_event(&PluginEvent::EditorStarted);

        let p = mgr.get("echo").unwrap();
        let stub = p.as_any().downcast_ref::<StubPlugin>().unwrap();
        assert_eq!(stub.events_received().len(), 1);
    }

    #[test]
    fn test_manager_set_enabled() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("tog", PluginType::Lua, "init.lua");
        mgr.register(Box::new(StubPlugin::new(config))).unwrap();

        mgr.set_enabled("tog", false).unwrap();
        assert!(!mgr.get("tog").unwrap().is_active());

        mgr.set_enabled("tog", true).unwrap();
        assert!(mgr.get("tog").unwrap().is_active());
    }

    #[test]
    fn test_manager_load_all_missing_dir() {
        let mut mgr = PluginManager::with_dir("/nonexistent/path/12345");
        let result = mgr.load_all();
        assert!(result.is_err());
    }

    #[test]
    fn test_manager_empty() {
        let mgr = PluginManager::with_dir("/dev/null");
        assert!(mgr.is_empty());
        assert_eq!(mgr.len(), 0);
        assert!(mgr.plugin_names().is_empty());
        assert!(mgr.get("none").is_none());
    }

    #[test]
    fn test_manager_register_duplicate_fails() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("dup", PluginType::Lua, "init.lua");
        mgr.register(Box::new(StubPlugin::new(config.clone())))
            .unwrap();
        let result = mgr.register(Box::new(StubPlugin::new(config)));
        assert!(result.is_err());
        assert_eq!(mgr.len(), 1);
    }

    #[test]
    fn test_manager_register_init_failure_leaves_registry_empty() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("bad", PluginType::Lua, "");
        let result = mgr.register(Box::new(StubPlugin::new(config)));
        assert!(result.is_err());
        assert!(mgr.is_empty());
    }

    #[test]
    fn test_manager_unload() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        mgr.register(Box::new(StubPlugin::new(config))).unwrap();
        mgr.unload("x").unwrap();
        assert!(mgr.get("x").is_none());
        assert!(mgr.is_empty());
    }

    #[test]
    fn test_manager_unload_missing() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let result = mgr.unload("missing");
        assert!(result.is_err());
    }

    #[test]
    fn test_manager_set_enabled_missing() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let result = mgr.set_enabled("missing", false);
        assert!(result.is_err());
    }

    #[test]
    fn test_manager_get_mut_mutation() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        mgr.register(Box::new(StubPlugin::new(config))).unwrap();

        {
            let plugin = mgr.get_mut("x").unwrap();
            plugin.config_mut().description = "mutated".into();
        }

        assert_eq!(mgr.get("x").unwrap().config().description, "mutated");
    }

    #[test]
    fn test_manager_shutdown_all() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        mgr.register(Box::new(StubPlugin::new(config))).unwrap();
        mgr.shutdown_all();
        assert!(mgr.is_empty());
        // The plugin object is gone after shutdown_all, so we only verify the
        // registry is cleared.
    }

    #[test]
    fn test_manager_load_all_with_valid_plugins() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("plugins");
        std::fs::create_dir(&root).unwrap();

        for name in ["alpha", "beta"] {
            let dir = root.join(name);
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(
                dir.join("plugin.json"),
                format!(
                    r#"{{"name":"{}","plugin_type":"Lua","entry":"init.lua"}}"#,
                    name
                ),
            )
            .unwrap();
        }

        let mut mgr = PluginManager::with_dir(&root);
        mgr.load_all().unwrap();
        assert_eq!(mgr.len(), 2);
        let names = mgr.plugin_names();
        assert!(names.contains(&"alpha"));
        assert!(names.contains(&"beta"));
    }

    #[test]
    fn test_manager_load_all_skips_invalid_plugins() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("plugins");
        std::fs::create_dir(&root).unwrap();

        let valid = root.join("valid");
        std::fs::create_dir(&valid).unwrap();
        std::fs::write(
            valid.join("plugin.json"),
            r#"{"name":"valid","plugin_type":"Lua","entry":"init.lua"}"#,
        )
        .unwrap();

        let invalid = root.join("invalid");
        std::fs::create_dir(&invalid).unwrap();
        std::fs::write(invalid.join("plugin.toml"), "not toml = =").unwrap();

        let mut mgr = PluginManager::with_dir(&root);
        mgr.load_all().unwrap();
        assert_eq!(mgr.len(), 1);
        assert!(mgr.get("valid").is_some());
    }

    #[test]
    fn test_manager_load_all_duplicate_names_are_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("plugins");
        std::fs::create_dir(&root).unwrap();

        for dir_name in ["a", "b"] {
            let dir = root.join(dir_name);
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(
                dir.join("plugin.json"),
                r#"{"name":"same","plugin_type":"Lua","entry":"init.lua"}"#,
            )
            .unwrap();
        }

        let mut mgr = PluginManager::with_dir(&root);
        mgr.load_all().unwrap();
        assert_eq!(mgr.len(), 1);
        assert!(mgr.get("same").is_some());
    }

    #[test]
    fn test_manager_dispatch_respects_subscriptions() {
        let mut mgr = PluginManager::with_dir("/dev/null");

        let mut subscribed = PluginConfig::new("sub", PluginType::Lua, "init.lua");
        subscribed.events = vec!["editor_started".to_string()];
        mgr.register(Box::new(StubPlugin::new(subscribed))).unwrap();

        let mut unsubscribed = PluginConfig::new("unsub", PluginType::Lua, "init.lua");
        unsubscribed.events = vec!["buffer_saved".to_string()];
        mgr.register(Box::new(StubPlugin::new(unsubscribed)))
            .unwrap();

        mgr.dispatch_event(&PluginEvent::EditorStarted);

        let sub = mgr
            .get("sub")
            .unwrap()
            .as_any()
            .downcast_ref::<StubPlugin>()
            .unwrap();
        assert_eq!(sub.events_received().len(), 1);

        let unsub = mgr
            .get("unsub")
            .unwrap()
            .as_any()
            .downcast_ref::<StubPlugin>()
            .unwrap();
        assert!(unsub.events_received().is_empty());
    }

    #[test]
    fn test_manager_dispatch_skips_disabled_plugins() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        mgr.register(Box::new(StubPlugin::new(config))).unwrap();
        mgr.set_enabled("x", false).unwrap();

        mgr.dispatch_event(&PluginEvent::EditorStarted);

        let plugin = mgr
            .get("x")
            .unwrap()
            .as_any()
            .downcast_ref::<StubPlugin>()
            .unwrap();
        assert!(plugin.events_received().is_empty());
    }

    #[test]
    fn test_manager_dispatch_event_order() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        let config = PluginConfig::new("x", PluginType::Lua, "init.lua");
        mgr.register(Box::new(StubPlugin::new(config))).unwrap();

        let e1 = PluginEvent::BufferOpened { path: "1".into() };
        let e2 = PluginEvent::BufferOpened { path: "2".into() };
        mgr.dispatch_event(&e1);
        mgr.dispatch_event(&e2);

        let plugin = mgr
            .get("x")
            .unwrap()
            .as_any()
            .downcast_ref::<StubPlugin>()
            .unwrap();
        assert_eq!(plugin.events_received(), &[e1, e2]);
    }

    #[test]
    fn test_manager_plugin_names() {
        let mut mgr = PluginManager::with_dir("/dev/null");
        mgr.register(Box::new(StubPlugin::new(PluginConfig::new(
            "a",
            PluginType::Lua,
            "a.lua",
        ))))
        .unwrap();
        mgr.register(Box::new(StubPlugin::new(PluginConfig::new(
            "b",
            PluginType::Wasm,
            "b.wasm",
        ))))
        .unwrap();

        let names = mgr.plugin_names();
        assert!(names.contains(&"a"));
        assert!(names.contains(&"b"));
    }

    // ------------------------------------------------------------------
    // Property tests
    // ------------------------------------------------------------------

    impl Arbitrary for PluginType {
        fn arbitrary(g: &mut Gen) -> Self {
            match u8::arbitrary(g) % 3 {
                0 => PluginType::Lua,
                1 => PluginType::Wasm,
                _ => PluginType::Native,
            }
        }
    }

    impl Arbitrary for PluginEvent {
        fn arbitrary(g: &mut Gen) -> Self {
            match u8::arbitrary(g) % 7 {
                0 => PluginEvent::EditorStarted,
                1 => PluginEvent::EditorShutdown,
                2 => PluginEvent::BufferOpened {
                    path: String::arbitrary(g),
                },
                3 => PluginEvent::BufferSaved {
                    path: String::arbitrary(g),
                },
                4 => PluginEvent::ModeChanged {
                    from: String::arbitrary(g),
                    to: String::arbitrary(g),
                },
                5 => PluginEvent::KeyPressed {
                    key: String::arbitrary(g),
                },
                _ => PluginEvent::Custom {
                    name: String::arbitrary(g),
                    payload: String::arbitrary(g),
                },
            }
        }
    }

    #[derive(Debug, Clone)]
    struct ArbConfig(PluginConfig);

    impl Arbitrary for ArbConfig {
        fn arbitrary(g: &mut Gen) -> Self {
            let mut config = PluginConfig::new(
                String::arbitrary(g),
                PluginType::arbitrary(g),
                String::arbitrary(g),
            );
            config.description = String::arbitrary(g);
            config.version = String::arbitrary(g);
            config.enabled = bool::arbitrary(g);
            config.events = Vec::<String>::arbitrary(g);
            let map: HashMap<String, String> = HashMap::arbitrary(g);
            config.settings = map
                .into_iter()
                .map(|(k, v)| (k, serde_json::Value::String(v)))
                .collect();
            ArbConfig(config)
        }
    }

    quickcheck! {
        fn prop_plugin_config_serde_roundtrip(config: ArbConfig) -> bool {
            let config = config.0;
            let json = config.to_json().unwrap();
            PluginConfig::from_json(&json).unwrap() == config
        }
    }

    quickcheck! {
        fn prop_plugin_event_serde_roundtrip(event: PluginEvent) -> bool {
            let json = serde_json::to_string(&event).unwrap();
            serde_json::from_str::<PluginEvent>(&json).unwrap() == event
        }
    }

    quickcheck! {
        fn prop_event_name_non_empty(event: PluginEvent) -> bool {
            !event.name().is_empty()
        }
    }

    quickcheck! {
        fn prop_event_name_matches_expected(event: PluginEvent) -> bool {
            let expected = match &event {
                PluginEvent::EditorStarted => "editor_started",
                PluginEvent::EditorShutdown => "editor_shutdown",
                PluginEvent::BufferOpened { .. } => "buffer_opened",
                PluginEvent::BufferSaved { .. } => "buffer_saved",
                PluginEvent::ModeChanged { .. } => "mode_changed",
                PluginEvent::KeyPressed { .. } => "key_pressed",
                PluginEvent::Custom { .. } => "custom",
            };
            event.name() == expected
        }
    }

    quickcheck! {
        fn prop_subscribes_to_invariant(config: ArbConfig, event_name: String) -> bool {
            let config = config.0;
            let expected = config.events.is_empty() || config.events.iter().any(|e| e == &event_name);
            config.subscribes_to(&event_name) == expected
        }
    }

    quickcheck! {
        fn prop_stub_records_only_subscribed_events(config: ArbConfig, events: Vec<PluginEvent>) -> bool {
            let mut config = config.0;
            if config.entry.is_empty() {
                config.entry = "init.lua".into();
            }
            config.enabled = true;
            let mut stub = StubPlugin::new(config.clone());
            stub.init().unwrap();
            for event in &events {
                // Direct calls to an active stub only record subscribed events.
                let _ = stub.on_event(event);
            }
            let received: Vec<_> = stub.events_received().iter().cloned().collect();
            let expected: Vec<_> = events
                .into_iter()
                .filter(|e| config.subscribes_to(e.name()))
                .collect();
            received == expected
        }
    }
}
