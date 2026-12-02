# Flex TFT online Site

The same Rust/egui application is compiled to WebAssembly and served with a same-origin online dataset API. The Site is public by the owner's request.

- `web/`: HTML shell, JS glue and generated WASM.
- `server/providers.mjs`: public TFT Flex API/HTML adapter; also used by `scripts/sync-data.mjs` in the owning repo.
- `server/api.mjs`: 30-minute cache, concurrent request coalescing, bounded upstream reads and labelled fallback to the last good snapshot.
- `.openai/hosting.json`: retained Site ID; Worker deployment (no static.directory).
- `dist/server/index.js`: generated Worker ESM. Do not edit the artifact directly.

The build embeds the known static app assets and Set 19 seed in the Worker; it serves `/api/dataset` and those assets, not an open proxy. No account, API key, user session or private guide is used to fetch upstream data. Session/board data stays in the user's browser. The deployed source includes a `rust-source/` snapshot for reproducibility.

Build from the owning repo with `scripts/build-browser.sh`, then `node scripts/build-site.mjs`. Source publication uses the Sites workflow with the same Site ID and current public audience.
