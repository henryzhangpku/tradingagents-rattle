# 16 financial research prompts for TradingAgents

[Back to the demo](../README.md#run-the-demo) · [Connect a model](guide.md#research-with-a-model) · [Check calculation assumptions](guide.md#evidence-and-calculations)

Pick a question, replace the ticker or assumptions, and copy the command into your terminal after building. Each command requests a specific Markdown skill. The model decides which actions to take. Check the tool log and sources before relying on an answer.

| Start with | Data needed |
| --- | --- |
| [Performance, technicals, and portfolios](#price-history) | Yahoo Finance price history |
| [DCF and scenario analysis](#valuation-from-your-own-assumptions) | Inputs supplied in the question |
| [Companies, earnings, and relative valuation](#company-research) | Tauric data and a model |
| [Markets and investment risk](#markets-and-risk) | Tauric data and a model |

All examples use a model. Add `--plan` to preview the approach, `--steps 12` to cap research calls, or `--export report.md` to save a report in a new file. The example companies and scenarios are for research practice.

## Price history

### 01 · Performance comparison

[Read the skill](../specs/skills/performance-comparison/SKILL.md) · Check that the comparison uses matching dates.

```sh
./tradingagents -p "Use performance-comparison. Compare QQQ and SPY
over one year. Report total return and worst drawdown for each,
then correlation and QQQ beta against SPY. Give the dates and cite
both histories."
```

### 02 · Technical analysis

[Read the skill](../specs/skills/technical-analysis/SKILL.md) · Check the indicator period and most recent close.

```sh
./tradingagents -p "Use technical-analysis. Fetch six months of
daily MSFT prices. Calculate the 14-session SMA and Wilder RSI.
Explain what each measures and identify the last observation date."
```

### 03 · Portfolio review

[Read the skill](../specs/skills/portfolio-review/SKILL.md) · Compare a hypothetical portfolio with its components.

```sh
./tradingagents -p "Use portfolio-review. Compare a 60% SPY and 40%
BND portfolio with SPY alone over two years. Use daily rebalancing
on common dates. Show volatility, maximum drawdown and the dates of
the worst decline. State currency and cost assumptions."
```

## Valuation from your own assumptions

These are fictional inputs. Cash flow and debt are in millions of dollars. Shares are in millions. Use decimal rates in the DCF tool.

### 04 · Discounted cash flow

[Read the skill](../specs/skills/dcf-valuation/SKILL.md) · See how much of the estimate depends on the terminal value.

```sh
./tradingagents -p "Use dcf-valuation for a fictional firm. Current
free cash flow to the firm is 100, annual growth is 4% for five
years, WACC is 9%, perpetual growth is 2%, net debt is 200 and
shares are 50. Use millions throughout. Show explicit and terminal
present values and value per share."
```

### 05 · Scenario analysis

[Read the skill](../specs/skills/scenario-analysis/SKILL.md) · Change only the discount rate.

```sh
./tradingagents -p "Use scenario-analysis and run three DCF
calculations with WACC of 8%, 9% and 10%. Hold current FCFF at 100
million dollars, five-year growth at 4% annually, perpetual growth
at 2%, net debt at 200 million dollars and shares at 50 million.
Compare per-share values in a table."
```

## Company research

Set `TAURIC_API_KEY` for these examples. Ask for missing data explicitly. The filing tool returns filing records and may lack the text needed to support a conclusion.

### 06 · Company snapshot

[Read the skill](../specs/skills/company-snapshot/SKILL.md)

```sh
./tradingagents -p "Use company-snapshot for AAPL. Describe the
business, latest available quarterly revenue and most recent close.
Date and cite each figure. Flag any differences in reporting
periods."
```

### 07 · Earnings preview

[Read the skill](../specs/skills/earnings-preview/SKILL.md)

```sh
./tradingagents -p "Use earnings-preview for AMD. Check the next
earnings date and available revenue and EPS estimates. Separate
consensus estimates from reported results. List two questions for
the call."
```

### 08 · Earnings review

[Read the skill](../specs/skills/earnings-review/SKILL.md)

```sh
./tradingagents -p "Use earnings-review for MSFT. Compare revenue
and operating income in the latest reported quarter with the same
quarter a year earlier. Report growth rates and explain any
mismatch between the two."
```

### 09 · Filing review

[Read the skill](../specs/skills/filing-review/SKILL.md)

```sh
./tradingagents -p "Use filing-review for JPM. Identify the latest
10-K and 10-Q available, their filing dates and reporting periods.
Link to the originals if present. List any questions that require
reading the full filings."
```

### 10 · Full company analysis

[Read the skill](../specs/skills/full-analysis/SKILL.md)

```sh
./tradingagents -p "Use full-analysis for COST. Ask equity research
to compare sales, operating income and cash flow across the last
two fiscal years. Ask risk analysis for the strongest
counterargument to the growth case. Separate observations from
inference."
```

### 11 · Relative valuation

[Read the skill](../specs/skills/relative-valuation/SKILL.md)

```sh
./tradingagents -p "Use relative-valuation to compare KO and PEP.
Find a valuation multiple available for both on the same basis.
State whether it is trailing or forward, cite the dates, and
explain one way business mix affects comparability."
```

## Markets and risk

These prompts combine Tauric data with price histories where relevant.

### 12 · Macro outlook

[Read the skill](../specs/skills/macro-outlook/SKILL.md)

```sh
./tradingagents -p "Use macro-outlook. Ask macro strategy for the
latest US Treasury yield curve and the spread between 10-year and
2-year yields in basis points. Date the observations and give two
competing interpretations."
```

### 13 · Market brief

[Read the skill](../specs/skills/market-brief/SKILL.md)

```sh
./tradingagents -p "Use market-brief. Summarize the latest
available US equity session, sector leadership and credit
conditions. Separate dated market moves from possible explanations
in the news."
```

### 14 · Sector review

[Read the skill](../specs/skills/sector-review/SKILL.md)

```sh
./tradingagents -p "Use sector-review. Compare the latest sector
snapshot with three-month price returns for XLK, XLF and XLE.
Explain how the time windows differ and cite each series."
```

### 15 · Risk assessment

[Read the skill](../specs/skills/risk-assessment/SKILL.md)

```sh
./tradingagents -p "Use risk-assessment for NVDA. With two years of
prices, measure the worst drawdown, historical 95% one-day VaR and
expected shortfall. Identify one upcoming event that the historical
sample cannot capture."
```

### 16 · Thesis review

[Read the skill](../specs/skills/thesis-review/SKILL.md)

```sh
./tradingagents -p "Use thesis-review to test the claim that AMZN
operating margins are improving. Compare the latest quarter with
the same quarter last year. Ask risk analysis for counterevidence
and name a measurable condition that would change the view."
```

## What to check in a report

1. Do all price and financial statement comparisons use compatible periods, units, and currencies?
2. Can you reproduce the key calculation from the cited inputs?
3. Which conclusions depend on an assumption, a forecast, or missing data?

[Write your own skill](guide.md#custom-agents-and-skills) · [Inspect the calculations](../src/metrics.rt) · [Return to TradingAgents](../README.md)
