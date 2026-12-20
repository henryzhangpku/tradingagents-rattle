# TradingAgents browser demo

[Open the lab](https://henryzhangpku.github.io/tradingagents-rattle-demo/) · [Public distribution](https://github.com/henryzhangpku/tradingagents-rattle-demo)

The site runs the same research session, delegation, tool checks, and risk function as the portable CLI. The browser host supplies scripted agent actions and local data. No live LLM, API or market data service is involved. Entered prices never go into a URL or a network request.

## Build and test

Run from the project root with stable Rust and Node 20 or newer.

```sh
rustup target add wasm32-unknown-unknown
./web/build.sh
node web/test.mjs
```

For a local preview, serve `web/site` over HTTP. Opening the HTML with a file URL may block WebAssembly loading. After deployment, verify the remote binary with the following command.

```sh
node web/test.mjs https://henryzhangpku.github.io/tradingagents-rattle-demo/
```

## Distribution boundary

Only the contents of `web/site/` belong in the separate public Pages repository. Never push this repository's history to the demo remote. The bridge and source live in the main repository. Keep any local sessions and credentials private. The downloadable WebAssembly binary is public and may be inspected by visitors.
