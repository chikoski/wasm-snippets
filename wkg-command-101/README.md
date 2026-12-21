# wkg-command-101

Sample WIT package and OCI configuration examples for `wasm-pkg-tools` (`wkg`).

## Files

- `wit/world.wit` - sample versioned WIT package `chikoski:advent-of-spin@0.2.0`
- `wkg.toml` - sample project-local manifest
- `config.toml.example` - sample global config targeting `ghcr.io` (placeholder values only)

## Verify

```sh
wasm-tools component wit wit
wkg wit build --wit-dir wit
```

Note: `wkg wit build` was verified locally with `wkg 0.8.5`. For `wkg 0.16.x`, Warg support was removed and `wkg publish` targets the configured default OCI registry.
