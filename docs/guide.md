# TradingAgents build and CLI guide

A partial port of the [TradingAgents research CLI](https://github.com/TauricResearch/TradingAgents/tree/1d94c9c3a81567987d56b14b093f98fa995b71cd). This revision uses a lead researcher and equity, macro, quant and risk specialists. It does not place orders.

The engine in [src/main.rt](../src/main.rt) owns the model loop, task delegation, specialist tool permissions, budgets, evidence cache and citation checks. [src/metrics.rt](../src/metrics.rt) implements the calculations. Both use [Rattle's Rust dialect](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md). A Rust host handles the terminal, HTTP/TLS, JSON, Markdown files and sessions. No Python is required.

## Try it locally

Install a recent stable Rust toolchain (1.88+), Cargo and Make. The first build downloads dependencies. From this directory run

```sh
make test
./tradingagents --demo
./tradingagents --demo --json
```

The demo uses scripted model replies and synthetic prices. It exercises the same engine and pipes as live research. Expect a 5% return and a 20% drawdown. No API key is used. The integration test starts a loopback HTTP server.

`make portable` and `make test` compile the .rt files with rustc after removing the dialect attribute and changing the file extension in build/portable. This checks behavior on macOS and other hosts. It gives no assurance about Rattle compilation or proofs. Both build paths replace build/research. Run the launcher directly after building to keep the selected engine.

## Native Rattle build

Use an x86-64 Linux host with AVX2 and the [upstream bootstrap instructions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source). The upstream estimate for bootstrapping is four to six hours on 12 cores with 32 GiB RAM. The Rust host also needs Cargo and a linker.

```sh
# From this project, after bootstrapping the compiler in a separate checkout
export RATTLE_DIR=/absolute/path/to/rattle/rattle
# RATTLE_DIR contains bootstrap.sh, library/ and build/rattle
make test-native
./tradingagents --demo
```

[scripts/rattle.sh](../scripts/rattle.sh) follows the upstream unproved build recipe. It compiles src/main.rt directly and fails if the native toolchain is missing. Native execution is unconfirmed. The portable tests run on macOS and x86-64 Ubuntu. This is experimental software with no formal verification. Use a sandbox for native experiments with trusted fixtures. See [Rattle's threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).

## Research with a model

For an OpenAI-compatible local server, replace the model ID and endpoint below with those of a server you already run. For hosted OpenAI, omit TA_BASE_URL and set OPENAI_API_KEY in your environment.

```sh
export TA_MODEL="your-model-id"
export TA_BASE_URL="http://localhost:11434/v1"
./tradingagents -p "Compare MSFT and SPY over one year." --plan
```


Set TA_MODEL to a model available on your chosen provider. Optionally set TA_QUICK_MODEL for specialists. Configure one of the following in your shell.

| Provider | Environment |
| --- | --- |
| OpenAI | OPENAI_API_KEY |
| Anthropic Messages | TA_PROVIDER=anthropic and ANTHROPIC_API_KEY |
| OpenAI-compatible server | TA_BASE_URL ending in /v1 and optionally TA_API_KEY |

A custom endpoint receives the question, context and evidence. It never inherits OPENAI_API_KEY. Only use endpoints and local Markdown instructions you trust. Each step may incur provider charges. Yahoo Finance supplies quotes and adjusted daily closes where available. TAURIC_API_KEY enables additional read-only data requests for financials, profiles, estimates, holders, filings, news, market summaries and macro series. Data availability depends on provider access. No live credentials are bundled.

```sh
./tradingagents --agents
./tradingagents --skills
./tradingagents -p "Compare the past year's returns and drawdowns for MSFT and SPY." --steps 20
./tradingagents -p "Review the latest earnings for MSFT." --json --export report.md
./tradingagents --session research.md
```

### Interactive commands

| Command | Effect |
| --- | --- |
| `/plan` | Toggle planning. Ask your question, then revise the plan with a follow-up. |
| `/run` | Run the pending plan. A one-off question with `--plan` only prints a plan. |
| `/new` | Clear context and detach the current session file. |
| `/export FILE` | Write a Markdown transcript to a new file. |
| `/exit` | Quit the session. |

Session files are plaintext. Each turn appends to the file. The model receives up to 12,001 characters of prior conversation with the next question. Source numbers are local to a turn.

## Custom agents and skills

Set `TA_SPECS` to a directory containing `agents/*.md` and `skills/*/SKILL.md`. A matching name overrides a built-in. The loader reads `name`, `steps` and an optional single-line `tools` list. Start from the [quant agent](../specs/agents/quant.md) or the [portfolio skill](../specs/skills/portfolio-review/SKILL.md).

```sh
export TA_SPECS="$(mktemp -d)"
mkdir -p "$TA_SPECS/agents"
cp specs/agents/quant.md "$TA_SPECS/agents/quant.md"
# Edit the copy, keeping its name to override the quant specialist.
./tradingagents --agents
```

The lead can delegate, specialists cannot. The default shared budget is 40 model calls, the lead can use up to 24, and specialist calls have individual caps of at most 20. Each HTTP request times out after 90 seconds. Exit status 3 indicates an exhausted turn budget.

## Evidence and calculations

The host and engine exchange tab-separated lines with percent, tab, CR and LF escaped. Tool results stay inside a turn. The engine checks citation IDs against recorded sources and includes the underlying history sources for derived measures. It cannot determine whether a cited result supports a particular claim or guarantee every number has a citation. Review reports against the underlying data.

- RISK computes simple returns, peak-to-trough drawdown, sample volatility and Sharpe and Sortino ratios assuming 252 annual sessions and zero risk-free rate. Volatility and ratios require 20 observations of returns. Historical 95% VaR and expected shortfall require 100.
- COMPARE aligns closing prices by date before computing correlation and beta. At least two matched returns with nonzero variance are required. Short samples are unreliable.
- PORTFOLIO uses the intersection of dates and rebalances long-only weights each common session before costs. Use instruments in a common currency. No FX conversion is applied.
- INDICATORS computes a simple moving average and Wilder RSI. DCF discounts a constant-growth explicit forecast and a perpetuity. CALC supports two finite numbers and a basic arithmetic operator.

## Scope and attribution

This is a working subset of the current TypeScript project. The full-screen interface, PDF export, account sync, login flows, streaming, all upstream providers, portfolio optimization, prediction markets and some other tools are outside this port. The original skill text may mention unavailable tools. The runtime catalog determines what can run. Provider adapters use a limited response parser and have not been tested with live accounts.

The four agent definitions and sixteen skills under specs/ are from Tauric Research's [upstream specs](https://github.com/TauricResearch/TradingAgents/tree/1d94c9c3a81567987d56b14b093f98fa995b71cd/specs). Copyright 2026 Tauric Research. The engine and adapters were rewritten for this project. See [Apache License 2.0](../LICENSE).
