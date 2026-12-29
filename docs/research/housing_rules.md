# Housing and land use rules: city, state and federal

Data: `data/us_housing.csv`. Researched 28 and 29 December 2026.

- **[V]** read on the source page or in its PDF. FRED series and web pages were read through a page reader that returns extracts.
- **[S]** seen only in a search excerpt. Check before relying on it.
- **[U]** from memory, not checked. These are not in the CSV.
- **[A]** a modelling choice or arithmetic made here, not a finding.

In the CSV, effect sizes with no natural date use the year of publication. The unit field says so.

## 1. State of the market

| Fact | Value | Mark |
|---|---|---|
| Housing starts, 2005 / 2009 / 2025 | 2.068m / 0.554m / 1.356m | [V] |
| Starts January to November, 2025 / 2026 | 1.256m / 1.232m | [V] |
| Completions, 2006 / 2011 / 2024 / 2025 | 1.979m / 0.585m / 1.627m / 1.489m | [V] |
| Starts over housing stock, mean 2000-2025 | 0.99% a year (low 0.42% in 2009, high 1.64% in 2005) | [V], ratio [A] |
| Real house price, 2010 = 100 | 97 in 2000, 150 in 2006, 94 in 2011, 160 in 2024, 155 in 2026 | [V] |
| Real rent (rent CPI over CPI), 2010 = 100 | 93 in 2000, 118 in 2025 | [V], ratio [A] |
| New home price over household income | 4.0 in 2000, 5.8 in 2022, 4.75 in 2025 | [V], ratio [A] |
| Rental vacancy | 10.6% in 2009, 5.8% in 2022, 7.4% in 2026 | [V] |
| Homeownership | 69.0% in 2004, 63.4% in 2016, 65.3% in 2026 | [V] |
| People homeless on one night | 771,480 in 2024, 745,652 in 2025 | [S] |

Real house prices rose about 60% from 2010 to 2024 while real rents rose about 17%. A model with one
housing price cannot match both. Interest rates and expectations move prices more than rents.

### The shortage is a range, not a number

NAHB 1.2m [V], Moody's about 2m [S], Freddie Mac 3.7m, Up for Growth 3.85m, Zillow 4.7m, Brookings 4.9m,
Realtors 5.5m (these five from a CRS table [V]). They differ on target vacancy rate and on whether to
count households that never formed. CRS notes that some observers doubt there is a national shortage
at all [V]. Central 3.8m is 2.6% of the stock [A].

## 2. How supply responds

- **Saiz 2010** [V]: long-run elasticity averages 1.75 (population weighted) or 2.5 (unweighted). Miami 0.60, Los Angeles 0.63, San Francisco 0.66, New York 0.76, Dallas 2.18, Houston 2.30, Austin 3.00, Indianapolis 4.00.
- **Regulation alone** [V]: moving from the 25th to the 75th percentile of the Wharton index cuts elasticity from 1.76 to 1.38, close to 20%. The same move in scarce land cuts it from 2.45 to 1.25. Geography matters more than rules, so do not give rules the whole gap between Austin and San Francisco.
- **Baum-Snow and Han 2024** [V]: urban tract elasticities are far lower, 0.5 for floor space and 0.3 for units. Tracts vary more within metros than between them. Metro figures include building on open land at the edge.

### Open dispute: do supply limits explain city differences?

- **Louie, Mondragon and Wieland** (SF Fed, revised February 2026) [V]: from 2000 to 2020, income growth predicts the same growth in prices, homes and population in tight and loose cities. They suggest loosening rules may not change affordability. They call most of their estimates non-causal.
- **Murphy and Shaheen** (Dallas Fed, September 2026) [V]: those findings "do not hold up". Using six constraint measures, population weights and annual permits, limits do explain supply and prices.
- Both are working papers. The model should allow a run where regulation has little effect on elasticity.

## 3. City level

- **Regulation in the price of a new home** (NAHB 2026, 54 developers and 337 builders) [V]: 26.4%, or $131,734 of $499,500. 9.4 points come in land development and 17.0 in construction. It was 23.8% in 2021 [S]. NAHB is an industry group. It says this is all regulation, not the wasteful part, and it does not net off benefits.
- **Largest items** [V]: code changes over 10 years 8.1%, building fees 4.0%, extra architectural standards 3.2%, land dedication 2.7%, fees and studies 2.2%, extra site standards 2.1%, zoning application 1.4%. Pure delay is only 0.8%, although delay averages about seven months where it occurs.
- **Permits, Los Angeles** (Soltas and Gruber 2026) [V]: land with permits ready sells for 50% more ($48 per square foot). It raises the chance of finishing within four years by 10 points. Permitting explains a third of the gap between home prices and construction costs. This is much more than the NAHB delay figure, since it includes risk, effort and a costly city.
- **Faster approval, Los Angeles** (Gabriel and Kung) [S]: 25% faster approval would have given 12.7% more apartments, 2010-2022.
- **Zoning tax on land** (Gyourko and Krimmel) [S]: about $400,000 per quarter acre in San Francisco, $150,000 to $200,000 in Los Angeles, New York and Seattle, near zero in Atlanta, Dallas, Denver and Phoenix.
- **Parking** (UCLA 2026) [S]: about $73,000 per underground space and $52,000 per structure space. Required parking can add $50,000 to $100,000 per apartment.
- **Rent control, San Francisco** (Diamond, McQuade and Qian) [S]: treated landlords cut rental supply 15%, city rents rose 5.1%, and sitting tenants were protected from displacement.
- **Rent control, St Paul 2021** (Ahern and Giacoletti) [S]: property values fell 6 to 7%, rental buildings about 12%. The paper finds no significant fall in permits. Other counts show apartment permits down 79%, but rates and costs also rose.
- **Inclusionary zoning** [S]: California prices rose 2 to 3% faster with no clear fall in single-family starts. Results elsewhere are mixed. Minneapolis developers report a gap of at least $150,000 per affordable unit [V].
- **New buildings nearby** (Asquith, Mast and Reed) [S]: rents nearby fall 5 to 7%.
- **Short-term rentals** (Barron, Kung and Proserpio) [S]: 1% more listings raises rents 0.018% and prices 0.026%.

### Reforms with results

| Place | Change | Result | Strength |
|---|---|---|---|
| Auckland 2016 | Upzoned widely | Permits per head about doubled in five years. Three-bedroom rents 22 to 35% below a synthetic control [S] | Good, but Murray and Helm dispute the construction result [S] |
| Austin | Many reforms and a boom | Stock +30% in 2015-24 against 9% for the US. Real rents -19% in 2021-25, nominal -4% [S]. Redfin has -22% from peak for large buildings [S] | Not causal. Demand cooled too |
| Minneapolis 2040 | Ended single-family-only zoning | One study has rents 17.5 to 34% below control, due to weaker demand, not supply [S]. Multifamily permits fell from 4,646 in 2019 to 300 in 2025. Only 317 units in 2 to 4 unit buildings in six years [V] | Contested |
| Houston 1998, 2013 | Lots cut from 5,000 to 3,500 or 1,400 sq ft | At least 34,000 townhouses in 2007-20 [S] | Descriptive |
| California ADUs | State overrode cities | 8,908 permits in 2018, 32,265 in 2025, 26% of all permits [S] | Strong quantity effect, little on price measured |
| Portland, Oregon | State-required middle housing | 26% of new units approved within three years [S] | Descriptive. Share, not net gain |
| Montana 2023 | Duplexes, ADUs by state law | Upheld by the state supreme court [S] | No measured result found |
| Vienna | About 40% social housing [S] | Austrian non-profit homes cut unregulated private rents about 5% [S] | Study commissioned by the city |
| Tokyo | National zoning, high building | No figure read in this pass [U] | Gap |

Lesson: legal capacity alone does little. It works when it covers a wide area, allows many units per lot, and demand and
interest rates support building. Effects take five years or more.

## 4. State level

- **Preemption** [S]: 18 states limit local power over ADUs. Eight limit single-family-only zoning.
- **Environmental review** [S]: California's AB 130 and SB 131 took effect on 30 June 2025. City infill up to 20 acres is exempt. AB 130 also freezes local building standards from October 2025 to June 2031. No measured output effect was found.
- **Proposition 13** (Wasi and White) [S]: owners stayed 1.04 years longer on average by 2000, and 2 to 3 years longer in coastal cities.
- **Land value tax, Pittsburgh** (Bourassa 1987, read in a secondary summary) [S]: a 5% cut in the building tax rate goes with about 14% more new units, mostly in the center. Plassmann and Tideman find about 100 more permits a year on a base of 3,100.

## 5. Federal level

**21st Century ROAD to Housing Act** (H.R. 6644). Law since 11 July 2026 without a signature. Passed 85-5 and 358-32 [V].

- Zoning guidance is voluntary. There is no new general housing money, but there is a $200m a year innovation fund for places that reform [V].
- Block grants: up to 20% can fund new homes. Slow-building places lose 10%, which pays a bonus to fast builders [V].
- Fewer federal environmental reviews for infill and conversions. Factory-built homes no longer need a steel chassis [V].
- Owners of 350 or more single-family homes cannot buy more from 7 January 2027, with exceptions such as build-to-rent. Fines reach $1m or three times the price. The ban ends after 15 years [V].
- Sources conflict on forced sales. NCSL says large investors must reduce holdings. Latham says that rule was removed. Other law firm notes also say no divestment is required [S]. Use no forced sales.
- No measured effect exists yet. Any effect in the model is an assumption.

Other federal levers:

- **Mortgage interest deduction** (Sommer and Sullivan) [S]: repeal cuts prices 4.2% and lifts ownership from 65% to 70%. Another paper finds -11.8% for repeal of this and the property tax deduction together.
- **Subsidized building** [S]: private units lost per subsidized unit range from about 0.15 to 1.0. Public housing 0.5 to 0.7. Tax-credit housing 0.2 (Baum-Snow and Marion) to 0.75 (Soltas) to 1.0 (Eriksen and Rosenthal, IV).
- **Institutional investors** (GAO) [S]: about 3% of single-family homes, but 4% (Seattle) to 22% (Jacksonville) of single-family rentals. Studies suggest higher prices and rents where the share is high. GAO calls the effect on tenants unclear.

### Who controls the cost?

No study read here splits the cost by level of government. NAHB says builders cannot do it [V]. Sorting its items by type gives [A]:

| Bucket | Share of regulatory cost | Points of price |
|---|---|---|
| Mostly city: zoning, fees, land dedication, design, delay | 62% | 16.4 |
| Mixed: building codes (model codes, state adoption, city enforcement) | 31% | 8.1 |
| Mostly federal: labor safety rules | 7% | 1.9 |

States hold the legal power to override cities, so a state lever should scale the city bucket. This leaves out tariffs, immigration and interest rates.

## 6. Output and migration: a corrected literature

1. **Hsieh and Moretti 2019**: easing rules in three productive cities would raise GDP 3.7% (as quoted by Greaney [V]).
2. **Caplan** found arithmetic errors that went the other way: about 14% instead of 3.7%, and 36% instead of 8.9%. The authors accepted this by email [S].
3. **Greaney, AEJ Macro, April 2026** [V]: run as described, the counterfactual lowers output. He documents code errors, shows the results depend on the arbitrary population unit, and fixes that. The gain is then "two orders of magnitude smaller". On 3.7% that is about 0.04% [A]. The authors have not accepted this. Hsieh posted a reply [S]. The paper has not been retracted, as far as I found.
4. **Duranton and Puga, Econometrica 2023** [S]: a different model. Easing rules in seven cities raises output 7.95% (secondary wiki). Free building in New York would raise output per person 5.7% there, and cost current residents 13% of consumption (blog summary).

Do not use 3.7%, 8.9% or 36% as a target. A central gain near 1% is a judgement between items 3 and 4, not an estimate.

**Construction productivity** (Goolsbee and Syverson) [S]: value added per worker fell about 40% from 1970 to 2020, 1% a year. They name no single cause.

## 7. For the model

| Parameter | Low | Central | High | Source |
|---|---|---|---|---|
| Long-run supply elasticity, tight city | 0.3 | 0.7 | 0.9 | Saiz, Baum-Snow and Han [V] |
| Same, average city | 0.5 | 1.75 | 2.5 | Saiz [V] |
| Same, loose city | 1.8 | 2.8 | 4.0 | Saiz [V] |
| Elasticity change, 25th to 75th percentile of rules | 0 | -22% | -35% | Saiz [V]; low LMW [V]; high [A] |
| Regulation, share of new home price | 0.10 | 0.24 | 0.35 | NAHB 0.264 [V], cut for source bias; range [A] |
| City / code / federal split of that share | | 0.62 / 0.31 / 0.07 | | Sorted from NAHB [A] |
| Permitting share of price minus cost, tight city | 0.15 | 0.33 | 0.40 | Soltas and Gruber [V]; range [A] |
| Output gain per 25% faster approval | 0.03 | 0.08 | 0.127 | Gabriel and Kung high end [S]; rest [A] |
| Real rent change per 1% more homes, demand held fixed | -0.5% | -1.2% | -2.0% | From demand elasticity of about -0.5 to -0.8 [U] [A] |
| Broad upzoning, building rate multiplier after 5 years | 1.0 | 1.4 | 2.0 | Minneapolis [V], Auckland [S]; central [A] |
| Rent control, supply of treated rentals | -5% | -10% | -15% | San Francisco high end [S]; rest [A] |
| Rent control, rents of uncontrolled homes | 0% | +3% | +5.1% | San Francisco high end [S]; rest [A] |
| Rent control without new-build exemption, property value | -4% | -6.5% | -12% | St Paul [S]; low [A] |
| Inclusionary rule, market price | 0% | +2.5% | +4% | Bento [S]; range [A] |
| Mortgage deduction repeal, house price | -2% | -4.2% | -11.8% | Sommer and Sullivan; TPC summary [S]; low [A] |
| Private homes lost per subsidized home | 0.15 | 0.6 | 1.0 | Eriksen slides [S] |
| Price cut from capping large investors | 0% | 0.2% | 1% | [A]; share held is 3% [S] |
| Growth of construction productivity per year | -1.0% | -0.5% | +0.5% | Goolsbee and Syverson low end [S]; rest [A] |
| National output gain from easing top cities, long run | 0.04% | 1% | 8% | Greaney [V], [A], Duranton and Puga [S] |

Suggested structure [A]:

- Each city has an elasticity set by land and a rule index. Rules cost money (a wedge on price), take time (a lag) and cap supply. Keep these apart.
- Build rate = replacement plus demand growth, scaled by price over cost to the power of the elasticity. The stock moves about 1% a year, so reforms need 5 to 10 years.
- A state lever overrides a share of city rules. Federal levers act on credit, taxes, grants and codes, with only weak pull on zoning.
- Easing rules raises the price of lots that can hold more homes, and lowers the price per home.

### Target facts

| Fact | Target | Tolerance |
|---|---|---|
| Starts over stock, long mean | 0.0099 a year | 0.002 |
| Starts, bust low over boom high (2009 / 2005) | 0.27 | 0.10 |
| Years from peak starts to trough | 4 | 1 |
| Mean yearly starts 2010-19 / 2020-25 | 0.99m / 1.45m | 10% |
| Real house price, 2006 peak to 2011 trough | -37% | 8 points |
| Real house price, 2011 to 2024 | +69% | 15 points |
| Real rent, 2010 to 2025 | +18% | 6 points |
| Price to income | 4.0 to 5.8, mean 4.9 | 0.5 |
| Rental vacancy range | 5.8% to 10.6% | 1.5 points |
| Homeownership range | 63% to 69% | 2 points |

Tolerances are choices [A]. The 37% fall is from yearly means of the BIS series. Do not fit to both this and a different price index.

## 8. Gaps

- Not checked, search limit reached: GSE rate subsidy (I recall 0.2 to 0.4 points [U]), share of eligible families with vouchers (about one in four [U]), the GAO link between rents and homelessness ($100 more rent, 9% more homelessness [U]), and voucher effects on rents.
- Not found: Tokyo starts and rents, New York's short-term rental law, historic preservation, average impact fees, share of homes hit by CEQA suits, minimum lot size price effects, property tax pass-through to prices, Montana permits, height limits.
- No measured rent response per 1% of supply was read. The parameter above comes from a remembered demand elasticity. It is the weakest important number here.
- The multifamily regulation share (40.6% in an older industry study [U]) was not confirmed.
- FRED tables were read through an extracting reader. Starts were re-added from the months. Completions sums and other values were not checked a second time.
- Median price is for new homes only, so price to income differs from measures using existing homes. Home sizes also change.
- 2026 rows cover part of the year and say so. December starts and 2026 income are not out.

## 9. Main sources

- Saiz: https://www.almendron.com/tribuna/wp-content/uploads/2017/07/the-quarterly-journal-of-economics-2010-saiz-1253-96.pdf ; Baum-Snow and Han: https://ideas.repec.org/a/ucp/jpolec/doi10.1086-728110.html
- Louie et al: https://www.frbsf.org/wp-content/uploads/wp2025-06.pdf ; Murphy and Shaheen: https://www.dallasfed.org/research/papers/2026/wp2635
- Greaney: https://www.aeaweb.org/doi/10.1257/mac.20230141 ; Caplan: https://www.econlib.org/a-correction-on-housing-regulation/ ; Duranton and Puga: https://www.progress.org/wiki/duranton-puga-urban-growth/
- ROAD Act: https://www.ncsl.org/news/details/sprawling-federal-housing-reform-bill-becomes-law ; https://www.lw.com/en/insights/21st-century-road-to-housing-act-becomes-law
- Minneapolis Fed: https://www.minneapolisfed.org/article/2026/minneapolis-2040-plan-indicators-point-to-stable-rents-stalled-development ; CRS shortage table: https://www.congress.gov/crs_external_products/IN/PDF/IN12628/IN12628.1.pdf
- Other links are in the `source` column of the CSV.
