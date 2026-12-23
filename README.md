# TradingAgents in Rattle

![TradingAgents in Rattle. The demo chart follows five synthetic closes from 100 to 110, 88, 99 and 105.](docs/assets/cover.png)

**How did an asset finish up 5% after a 20% drawdown?** Change one closing price and see what happens to risk while the return stays the same.

[**Try it in your browser →**](https://henryzhangpku.github.io/tradingagents-rattle-demo/) · [**Run the CLI**](#run-the-demo) · [**Get 16 research prompts**](docs/prompts.md) · [**Explore the Rattle code**](#inside-the-rattle-engine) · [**Build guide**](docs/guide.md)

The [free drawdown lab](https://henryzhangpku.github.io/tradingagents-rattle-demo/) runs the research loop and calculations locally in WebAssembly with scripted agent decisions. Pick a scenario or paste your daily closing prices. No installation, account, API key, or paid data required. [How the browser build works](web/README.md)

This independent port of [Tauric Research’s TradingAgents](https://github.com/TauricResearch/TradingAgents) puts the multi-agent research loop and financial calculations in [Anthropic’s Rattle](https://github.com/anthropics/rattle). A Rust CLI connects the agents to language models and market data. It runs without Python and never places trades.

## Run the demo

You need Git, Make, and a recent stable [Rust toolchain](https://rustup.rs/) (1.88+). The first build downloads dependencies. The demo itself runs offline with synthetic prices and scripted model replies. **No API key required.**

```sh
git clone https://github.com/henryzhangpku/tradingagents-rattle.git
cd tradingagents-rattle
make demo
```

The lead asks the quant specialist to measure risk. The specialist loads five closing prices, then asks the engine to calculate returns and drawdown.

| Question | Calculation | Result |
| --- | --- | ---: |
| Where did the series finish relative to its start? | 105 ÷ 100 − 1 | **+5%** |
| How far did it fall from the highest prior close? | 88 ÷ 110 − 1 | **−20%** |
| Can we estimate volatility here? | 4 returns available, 20 required | **Withheld** |

[See the actual JSON events](docs/demo.jsonl) or run `./tradingagents --demo --json` to capture them yourself.

> **Build status** · The portable demo compiles the Rattle Rust dialect with `rustc`. It has passed on macOS and Ubuntu. The [full native research-engine build](docs/guide.md#native-rattle-build) is experimental and unverified. Neither full engine build establishes formal correctness.

> **Mathematical verification** · A separate [AnTT drawdown specification](verification/mathematical-drawdown/) has passed the official checker and an independent kernel recheck: maximum drawdown is bounded by 0–100% and cannot decrease when observations are appended. The checked arithmetic is integer basis points; this alone does not verify a native executable or the browser's floating-point calculation.

> **Native example** · A separate [checked native Rattle drawdown update](verification/native-drawdown/) passed its contracts, four synthetic cases and a deliberately false postcondition test. The executable matches the verified verdict. This does not verify the full research engine or the browser calculation.

## Ask your own research question

[Configure a model](docs/guide.md#research-with-a-model) with OpenAI, Anthropic, or an OpenAI-compatible endpoint. Then try a question that uses only price history.

```sh
./tradingagents -p "Compare MSFT and SPY over one year. Show
return, worst drawdown and beta. Cite both histories." --steps 12
```

The lead can delegate to four specialists. Each gets its own brief and a limited set of tools.

| Specialist | Try asking | Read the instructions |
| --- | --- | --- |
| Equity research | Did higher sales turn into higher operating cash flow? | [Equity](specs/agents/equity.md) |
| Macro strategy | What changed at the short and long ends of the yield curve? | [Macro](specs/agents/macro.md) |
| Quant research | How closely did two ETFs move on matching dates? | [Quant](specs/agents/quant.md) |
| Risk analysis | How deep was the worst decline in a 60/40 portfolio? | [Risk](specs/agents/risk.md) |

**[Browse 16 copyable financial research prompts →](docs/prompts.md)** Each prompt links to its skill and lists the data it needs. Yahoo Finance provides price history where available. Company statements, news, and macro data require a Tauric key. Model and data providers may charge for requests.

## Inside the Rattle engine

Follow one research turn through the source.

1. [The engine](src/main.rt) chooses the next action from the model’s reply, enforces tool permissions and step limits, and records evidence.
2. [The Rust adapters](host/providers.rs) send model requests and fetch market data. Credentials stay in the host.
3. [The Rattle calculations](src/metrics.rt) compute returns, risk, correlation, beta, portfolio performance, technical indicators, and discounted cash flow.
4. [The CLI](host/main.rs) prints the answer and numbered sources, streams JSON events, or writes a Markdown report.

To change how a specialist works, [add a Markdown agent or skill](docs/guide.md#custom-agents-and-skills). To change the math, start with the [calculation tests](src/tests.rt) and run `make test`.

## Scope and credits

This project ports a subset of the [TradingAgents TypeScript CLI](https://github.com/TauricResearch/TradingAgents/tree/1d94c9c3a81567987d56b14b093f98fa995b71cd). It’s independent of Tauric Research and Anthropic. The four agent definitions and sixteen skills come from Tauric Research under [Apache 2.0](LICENSE).

The engine checks that cited IDs exist. You still need to check whether each source supports the claim. Live provider accounts and native compilation remain unverified. [Read the limitations and calculation assumptions](docs/guide.md#evidence-and-calculations).

---

Part of [Awesome Rattle Finance](https://github.com/henryzhangpku/awesome-rattle-finance) · [Explore the free browser labs](https://henryzhangpku.github.io/awesome-rattle-finance/)
