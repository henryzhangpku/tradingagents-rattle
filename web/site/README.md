# TradingAgents in Rattle · Drawdown lab

[**Open the interactive demo →**](https://henryzhangpku.github.io/tradingagents-rattle-demo/)

![Five synthetic closing prices in the TradingAgents drawdown lab](card.png)

What can a positive return hide? Move the third close, compare three scenarios or paste your own daily prices. Inspect the research trace and save a Markdown report. All calculations run in your browser. No signup, paid data, API keys or trading account required.

- [Rebound](https://henryzhangpku.github.io/tradingagents-rattle-demo/#case=recovery&day3=88) · A 5% gain with a 20% drawdown.
- [Steady climb](https://henryzhangpku.github.io/tradingagents-rattle-demo/#case=quiet&day3=103) · The same gain without the decline.
- [Stress test](https://henryzhangpku.github.io/tradingagents-rattle-demo/#case=shock&day3=105) · A longer sample with annualized volatility.

## Credits and scope

This independent experiment adapts the multi-agent financial research workflow of [Tauric Research’s TradingAgents](https://github.com/TauricResearch/TradingAgents). The research loop and calculations are written in the Rust dialect of [Anthropic’s Rattle](https://github.com/anthropics/rattle), compiled to WebAssembly with rustc. The browser uses scripted agent decisions and synthetic examples. It makes no live LLM calls and carries no formal verification or endorsement.

This repository contains the static demo distribution. [Apache 2.0](LICENSE.txt). Space Grotesk and IBM Plex Mono are distributed under their respective [font licenses](fonts/).

[Project source](https://github.com/henryzhangpku/tradingagents-rattle) · [Awesome Rattle Finance](https://github.com/henryzhangpku/awesome-rattle-finance) · [Explore more labs](https://henryzhangpku.github.io/awesome-rattle-finance/)
