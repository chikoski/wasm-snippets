# spin-docker-hello-world

Minimal Spin HTTP component using `spin-sdk 8.0.0` (`#[http_service]`) targeting `wasm32-wasip2`, packaged with `spin.toml` and a `FROM scratch` `Dockerfile` for `io.containerd.spin.v2` (`spinframework/containerd-shim-spin`).

## Verify Build

```sh
cargo build --target wasm32-wasip2 --release
wasm-tools component wit target/wasm32-wasip2/release/hello_world_spin.wasm
```

## Container Build & Run (requires Docker Desktop with Wasm workloads)

```sh
docker buildx build --platform wasi/wasm --provenance=false -t docker.io/<user>/hello-world-spin:latest .
docker run --runtime=io.containerd.spin.v2 --platform=wasi/wasm -p 3000:80 docker.io/<user>/hello-world-spin:latest
```

Note: Docker is not installed in the verification environment used for this snippet, so only the Wasm component build and WIT inspection were run locally.
