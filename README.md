# sk-crates

The Rust crates of the Spellkave content language and the generated client
bindings of the Spellkave world module, release 4.4.1. The Spellkave
server release writes this repository; do not send changes here.

| Crate | What |
| --- | --- |
| `spellkave-dsl` | The rule expression language: parser and evaluator |
| `spellkave-schema` | The typed manifest rows and their JSON Schema |
| `spellkave-format` | TOML manifest parsing and rendering |
| `spellkave-validate` | Offline manifest validation and its diagnostics |
| `spellkave-authoring` | Composition, patches and diffs of manifests |
| `spellkave-validate-wasm` | WebAssembly validation bindings for Node and browsers |
| `spellkave-authoring-wasm` | WebAssembly authoring bindings for Node and browsers |
| `spellkave-bindings` | Generated SpacetimeDB client bindings of the world module |

Depend on a crate by the tag of its release:

```toml
spellkave-validate = { git = "https://github.com/b4mad-technologies/sk-crates", tag = "v4.4.1" }
```

`packages/spellkave-mechanics/fixtures/core/` holds the core mechanics
fixtures of the same release.

The `publish-wasm.yml` workflow builds and tests the Wasm npm packages on
release tags and publishes them with provenance. Manual runs build, test
and dry-run npm publication. To recover a transient failure, dispatch on the
release tag with the `publish` input enabled; branch runs never publish.

The crates are licensed under [PolyForm Shield 1.0.0](LICENSE). See
[NOTICE](NOTICE) for attribution.
