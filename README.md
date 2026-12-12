# sk-crates

The Rust crates of the Spellkave content language and the generated client
bindings of the Spellkave world module, release 3.1.2. The Spellkave
server release writes this repository; do not send changes here.

| Crate | What |
| --- | --- |
| `spellkave-dsl` | The rule expression language: parser and evaluator |
| `spellkave-schema` | The typed manifest rows and their JSON Schema |
| `spellkave-format` | TOML manifest parsing and rendering |
| `spellkave-validate` | Offline manifest validation and its diagnostics |
| `spellkave-authoring` | Composition, patches and diffs of manifests |
| `spellkave-bindings` | Generated SpacetimeDB client bindings of the world module |

Depend on a crate by the tag of its release:

```toml
spellkave-validate = { git = "https://github.com/b4mad-technologies/sk-crates", tag = "v3.1.2" }
```

`packages/spellkave-mechanics/fixtures/core/` holds the core mechanics
fixtures of the same release.

The crates are licensed under [PolyForm Shield 1.0.0](LICENSE). See
[NOTICE](NOTICE) for attribution.
