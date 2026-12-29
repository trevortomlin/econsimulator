# Rules, taxes and subsidies added in December 2026

138 policies in 13 groups, listed in `crates/sim/src/rules.rs`. Another 71 came later, see
[states_congress_people.md](states_congress_people.md). Each one has its 2025 level, who
decides on it, how many years it takes to work, what it costs, and what it changes. The app shows the
same facts when you hover over a slider.

## How to read the numbers

Every effect in the table carries one of two tags.

- **Source**: based on a study or official figure found in the search below.
- **Judgment**: a guess about size. Only the direction has an argument behind it.

Most effects are judgment. Only 33 of the 209 have an effect tagged Source.

Effects count only the change from the 2025 level, so current law has none. Programs that cost money are
paid in full by the treasury. In the America start they begin at their 2025 level. Everywhere else
programs start at zero.

## AI rules

- There is no federal law that overrides state AI laws as of late December 2026. The December 2025
  executive order cannot repeal them. Colorado replaced its AI act with SB 26-189 (effective 1 January
  2027), California SB 53 has applied since 1 January 2026, and New York's RAISE act starts 1 January
  2027. [Overview](https://beevr.ai/blog/us-ai-preemption-state-laws-2026)
- **No study was found that measures what AI rules do to output or jobs.** Every size is judgment.
- The nearest evidence is privacy law: Europe's GDPR cut venture deals by about 18%.
  [NBER 33909](https://www.nber.org/papers/w33909)
- Self-driving cars: Waymo had 68% fewer police-reported crashes than human drivers, per the insurers'
  institute. [Report](https://www.claimspages.com/news/waymo-driverless-cars-have-68-percent-fewer-crashes-than-human-drivers-iihs-finds-20260723/)
- Data center tax breaks: Virginia gave up $1.6 billion in fiscal 2025, Texas $3.2 billion over two
  years. [Virginia](https://www.theregister.com/2026/01/07/datacenter_tax_breaks_virginia/),
  [Texas](https://www.texastribune.org/2026/04/08/texas-data-centers-sales-tax-break-billion-dollars/)
- The yearly chance of a large AI accident is invented: 1% with half of office work automated.

## Subsidies

- Farm payments were $30.5 billion in 2025 and are forecast at $44.3 billion in 2026.
  [USDA](https://www.ers.usda.gov/data-products/chart-gallery/54637),
  [Econbrowser](https://econbrowser.com/archives/2026/02/usda-forecasts-near-constant-farm-cash-income-as-long-as-we-dole-out-44-3-billion)
- Chip plants: $136,000 to $190,000 per job-year.
  [Boston Fed](https://www.bostonfed.org/publications/research-department-working-paper/2026/local-labor-market-impacts-of-semiconductor-mega-investments)
- Buy American rules: $111,500 to $137,700 or more per job.
- Rent vouchers have no clear effect on overall rents.
  [Eriksen and Ross](https://www.aeaweb.org/articles/pdf/doi/10.1257/pol.20130064)

## Taxes, pensions and work

- Lifting the payroll tax cap raises $1.8 to 1.9 trillion in ten years and moves the empty trust fund
  from 2032 to 2038. [Summary](https://gazewire.com/economy/macroeconomics/cbo-only-payroll-tax-cap-removal-delays-social-security-insolvency-past-2032),
  [CBO options](https://www.cbo.gov/publication/62259)
- A dollar of audits of the top tenth brings in over $12. [NBER 31376](https://www.nber.org/papers/w31376)
- Faster write-offs raised eligible investment by 10% to 17%. [NBER 21876](https://www.nber.org/papers/w21876.pdf)
- Wage insurance raised earnings by 26% over four years and paid for itself.
  [NBER digest](https://nber.org/digest/202408/wage-insurance-displaced-workers)
- The effect of the earned income credit on work is disputed.

## Energy and disasters

- Most carbon limits on power plants were repealed on 17 September 2026.
  [Harvard](https://eelp.law.harvard.edu/epa-repeals-power-plant-carbon-standards/). The start uses 2025.
- A dollar of flood and storm protection saves about $6.
  [Pew on NIBS](https://www.pew.org/en/research-and-analysis/articles/2018/11/20/new-report-strengthens-economic-case-for-flood-prepared-infrastructure)

## Size of the state

With the programs added, the model starts with receipts of 30% to 31% of GDP and a deficit near 6%. The
OECD puts taxes alone at [26.2% in 2025](https://www.oecd.org/en/publications/revenue-statistics-2026_fa604a27-en/united-states_d8a449f2-en.html).
An unofficial total with fees and other income is [33.9%](https://usgovernmentrevenue.com/total_revenue_chart).
The IMF puts the deficit of all levels at
[6.8%](https://www.imf.org/en/News/Articles/2026/04/01/pr-26102-usa-imf-executive-board-concludes-2026-article-iv-consult).
No official figure for total receipts was found.

## Left out

- Net neutrality, gambling and campaign money: no usable estimate of an effect on the economy.
- Minimum wages by state, and state debts and rainy day funds: the model has one treasury.
- Water rights, zoning of farms, tribal and territorial law: not modeled at all.
- Courts. A law passed here simply takes effect.
