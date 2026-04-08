# Dragonfall Bevy Chess

## Local Desktop Run

```bash
cargo run
```

If your system needs explicit Vulkan/X11 paths (NixOS setup), use your existing environment exports before `cargo run`.

## Build For Web (WASM)

1. Install tooling:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

2. Build web bundle:

```bash
trunk build --release
```

This writes deployable files to `dist/`.

## Optional Local Web Test

```bash
trunk serve --release --open
```

## Deploy `dist/` To Server

Example:

```bash
rsync -avz dist/ user@your-server:/var/www/danklestdungeon.net/
```

Ensure your web server serves:

- `.wasm` as `application/wasm`
- gzip or brotli compression enabled
- HTTPS enabled

## Cloudflare Checklist

- DNS `A`/`CNAME` for `danklestdungeon.net` points to your server.
- SSL/TLS mode: `Full (strict)`.
- Caching level can stay default initially.
- If updates appear stale, purge cache after deploy.
