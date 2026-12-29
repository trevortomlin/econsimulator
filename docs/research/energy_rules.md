# Energy rules: nuclear, permitting and power

Data: `data/us_energy_rules.csv`. Cutoff: late December 2026. This adds to `energy_transition.md` and does not repeat it.

Marks: [V] read in the source page or file. [S] search excerpt only. [U] memory, not checked. Pages marked [V] were mostly read through a tool that extracts text, not line by line. "Own arithmetic" and * mark numbers derived or judged here.

## 1. City and county level

- Local limits on wind and solar: 865 local restrictions at the end of 2025, and 567 contested projects in 48 states [S1, S]. The June 2025 edition counted 459 counties and municipalities with severe limits, a different definition [S].
- Ohio lets counties ban projects. 30 of 88 have done so, or 34% [S1, S].
- The rate of new restrictions may be slowing in states that streamlined siting, such as Michigan [S1, S]. This is not a causal estimate.
- Data centers: Data Center Watch counts about $130bn of projects blocked or delayed in Q1 2026 and $68bn in Q2 [S2, S]. These are announced values, not losses. At least 69 local governments had bans by May 2026. Another article counts only five, so definitions differ [S].
- Setbacks: local wind ordinances rose from 286 (2018) to 1,853 (2022). If the strictest tenth of setback rules applied everywhere, wind potential would fall 87% and solar 38% [S17, S]. That is land potential, not actual building, and even then a lot of land stays open.
- Gas in new buildings: cities have led on this. The 2023 Ninth Circuit ruling against Berkeley's gas ban limits it [U].

## 2. State level

- Nuclear limits: NCSL counted 11 states with a full or partial moratorium in April 2026. Illinois and New Jersey lifted theirs in 2026 [S3, S]. The count may predate New Jersey.
- Renewable standards: Greenstone and Nath find retail prices up 11% seven years after adoption and 17% after twelve [S4, S]. Barbose finds about 2%, and an LBNL review put compliance cost at 0.9% of rates in 2010-2012 [S]. The first counts all indirect costs, the others direct cost only.
- LBNL 2025: standards that needed new supply added about 0.4 cents/kWh. Five more points of net-metered rooftop solar went with about 1.1 cents more. States with the fastest load growth saw real prices fall, 2019-2024 [S18, S]. This disagrees with Greenstone and Nath on the size of the effect.
- Retail prices differ by a factor of almost five. All-sector average, January to October 2026: North Dakota 8.7 cents, Texas 10.6, California 28.2, Hawaii 42.5 [S5, V].
- New York passed an all-electric rule for new buildings, first for those under seven stories. It was delayed by litigation. A July 2026 report says an appeals court put it back in motion [S].
- New York is reported to have the first statewide moratorium on large data centers. NCSL said no state had one, but its page is undated [S]. Treat as open.
- States also control siting of most power lines, net metering and utility rates [U].

## 3. Federal level

### Permitting and courts

- Median time for a full environmental impact statement (EIS): 3.6 years (2019), 2.2 years (2024). 41% were done within two years in 2024 [S6, S].
- Seven County (May 2025, 8-0): courts must defer to agencies and agencies need not study separate projects [S].
- Lawsuits, before Seven County and the new law: agencies won about 80% of 387 appeals in 2013-2022 and 71% of energy ones. Energy cases added 3.9 years on average [S19, S]. A law review found agencies won only 45% of 79 clean energy cases [S]. Bennon and Wilson put utility solar's litigation rate at 64% [S, secondary]. That sample covers projects with a full EIS [U].
- New law: the Bipartisan American Affordability and Jobs Act (S. 5653). Senate 62-33 on 19 November 2026, House 249-176 on 1 December [S7, V]. Signed 3 December 2026 [S8, S].
  - EIS limit of 2 years and assessment limit of 1 year are kept. Record of decision within 45 days. Other agencies get 90 to 120 days [S7, V].
  - Suits must be filed within 150 days and go to the appeals courts. Sending a review back without cancelling the permit becomes the default [S7, V].
  - Endangered species consultation falls from 90 to 60 days. Clean Water Act permits last 10 years, not 5. Agencies mostly cannot revoke permits after issue [S7, V].
  - Data centers must pay for transmission built for them [S7, V].
  - Sources disagree on what transmission text survived. One reads as if the House dropped it [S7, V], others describe a transmission title in the September bill [S].
- No measured effect of this law exists yet. Any speed gain in the model is an assumption.

### Nuclear licensing and cost

- The NRC finished Part 53, a new rule for advanced reactors, in spring 2026. A rule on reactors already approved by DOE or the military was issued in October 2026. Reviews under it could take about 18 months [S9, S].
- TerraPower's Kemmerer permit: applied March 2024, issued March 2026, so about 24 months. The safety review came in 11% under budget [S9, S]. An operating licence is still needed.
- The ADVANCE Act (2024) and executive order 14300 (May 2025) push for lower fees and fixed deadlines [U].
- Vogtle 3 and 4: about $35bn against $14bn planned, 130 months, $15,000/kW overnight in 2024 dollars or $11,000/kW in mixed-year dollars [N1, V]. An older MIT figure is $7,956/kW [S]. The gap is mostly dollar year and scope, so do not mix them.
- Unit 4 cost 15 to 20% less than Unit 3. The bankruptcy and COVID added only about $600/kW [N1, V].
- A 2026 Columbia study blames an unrealistic schedule, poor quality assurance and an unfinished design [S].
- Next AP1000 pairs, moderate case: $10,000, $7,800 and $6,200/kW, built in 7, 6 and 5.5 years [N1, V]. The authors call these academic projections, not investor-grade.
- China built the same AP1000 for about $2,440/kW in 2018 dollars [N1, V]. China in general is near $2/W, France about $4/W and the US up to $15/W in a 2025 Nature comparison [S].
- France: EUR 1,335/kW average for the old fleet in 2010 money [N2, V]. Flamanville 3 is EUR 12,600/kW [S].
- Korea: $1,762-2,061/kW in 2010 dollars [S], or $2,487/kW for later plants [N2, V]. Korean data is unaudited [N3, V].
- LCOE at a 5% real rate, NEA 2025: US $134/MWh near term and $71 after learning. Small reactors $146 and $84. Life extension of old plants $44 [N2, V]. Lazard's US midpoint, at private capital costs, is $215 in 2026 (`energy.csv`). The interest rate explains much of that gap.
- New orders: no US start on a large reactor was confirmed. Westinghouse plans ten AP1000s begun by 2030, and DOE offered a conditional $17.5bn in June 2026 for long-lead parts [S].
- Restarts: Palisades had not returned to service in the latest reports. Crane is aimed at 2027 and Duane Arnold at early 2029. DOE loans total about $4.42bn [S].

### How much of the cost is regulation

This is disputed and depends on the question.

| Measure | Value | Mark |
|---|---|---|
| Direct regulatory fees and paperwork at Vogtle, share of cost | 0.01-0.02 | [S] |
| Nuclear quality rules against a risk-based alternative (NRC staff 2010, as cited) | 0.15-0.25 | [S] |
| Share of the 1976-1988 cost rise due to regulation (Eash-Gates, as cited) | at least 0.30 | [N3, V, secondary] |
| Same study, share of the rise that was indirect cost | 0.72 | [N3, V, secondary] |
| 1980 study: regulation from the late 1960s to mid 1970s raised plant cost by | 176% | [N3, V, secondary] |

- MIT's own summary says safety rules were "only one of numerous factors" [V]. A Cato paper reads the study as splitting the rise roughly evenly between regulation, management and low productivity [S].
- Costs rose with repetition: later US plants of the same design cost more than the first [V, MIT news].
- China and Korea have safety regulators too. Low cost there goes with steady orders, one design and local supply [N1, V for China]. So removing rules alone should not give Chinese costs.

### Tax credits, trade, fuels

- The 2025 budget law: Rhodium expects 53-59% less new clean capacity in 2025-2035 (57-62% elsewhere in the same work) and household energy bills up $78-192 in 2035. Energy Innovation says about 340 GW less [S10, S]. MIT finds 67-74% of the Inflation Reduction Act's benefits survive [S]. MIT measures benefits, not capacity, so the two only partly conflict.
- Solar trade: since 4 December 2026 a 15% duty plus a floor of $0.38/W on modules and $0.22/W on cells. Quotes run from the high $0.30s to low $0.50s per W. The Section 201 tariff ended in February 2026 [S11, S].
- Jones Act: repeal would lower East Coast gasoline by $0.63 a barrel, about 1.5 cents a gallon (own arithmetic). Consumers gain $769m a year and producers lose $367m [S12, S].
- LNG: gross exports 15.1 Bcf/d in 2025, 17.7 in 2026 and 19.2 forecast for 2027. Henry Hub $3.53, $3.42 and $2.91 [S20, S]. So prices are flat to down while exports rise, but supply grew too.
- Oil and gas leases: the 2025 law cut the minimum onshore royalty back to 12.5% [S].

### Air rules and safety

- Clean Air Act amendments of 1990: cost $65bn and central benefit $1,951bn in 2020, in 2006 dollars [A1, V]. Benefits exceed costs by about 3 to 1 (low), 30 to 1 (central) and 90 to 1 (high) [A2, V]. About 85% of benefits are fewer early deaths from particles [S]. It is EPA's own model of a no-law world, not an observed result.
- February 2026: EPA repealed the 2024 mercury rule for power plants and the 2009 greenhouse gas endangerment finding. It puts the mercury savings at $69-78m a year. Critics put lost health benefits at $33m a year. The mercury case is in court [S].
- Coal orders: DOE emergency orders keep some coal plants open past their retirement dates. Cost so far is $593m across six plants (EDF) or at least $300m by mid May (IEEFA). An appeals court ruled against the order for the Campbell plant, yet DOE renewed it [S21, S].
- Deaths per TWh: coal 24.6, oil 18.4, gas 2.8, hydro 0.04 (1.3 with the Banqiao dam failure), wind 0.04 [A3, V]. Nuclear is about 0.03 and solar about 0.02, derived from the article's example. The coal figure is for European plants. The world range is 93 to 224.

### Grid and demand

- Queues at the end of 2025: 1,312 GW of generation and 749 GW of storage, down 10% on the year. Over 750 GW withdrew [S13, S].
- Median time from request to operation: 22 months (2008), 36 (2015), 61 (2025). Only 13% of capacity and 19% of projects requested in 2000-2020 were running by the end of 2025. Gas in the queue rose 86% in 2025 while solar, storage and wind fell [S22, V, secondary].
- Large lines (345 kV and up): 322 miles built in 2024, later revised by FERC to 888. The early 2010s average was about 1,700 a year [S14, S].
- Princeton REPEAT 2022: if the grid grows 1% a year, 80% of the Inflation Reduction Act's emission cuts are lost. At 1.5% a year, 25% are lost. Full effect needs 2.3% [S15, S]. This is one model.
- Data centers used about 192 TWh in 2024. Forecasts for 2030: LBNL 521-843, reference 649. EPRI 383-793, medium 596 [S16, S].
- Utility-scale output rose 2.7% in 2025, against 0.4% a year over 2016-2023 (own arithmetic from EIA [E1, V]).

## 4. Who controls what

Allocation is general knowledge [U] unless a finding above shows it.

| Lever | City or county | State | Federal |
|---|---|---|---|
| Nuclear safety and licence | none | none | NRC |
| Nuclear moratorium, need and cost recovery | none | yes | loans, credits |
| Wind and solar siting on private land | main | can override | wildlife, airspace |
| Data center siting | main | moratoria, tax breaks | who pays for lines |
| Transmission siting | some | main | federal land, limited backstop |
| Interconnection | none | in Texas | FERC |
| Clean power standard, net metering | none | main | none |
| Building codes and gas hookups | yes | can require or forbid | appliance standards |
| Air pollution | some | can be stricter in places | EPA |
| Tax credits, tariffs, shipping law | none | small | main |
| Oil and gas leasing | none | state and private land | federal land and sea |

## 5. For the model

Rows marked * are modelling judgements, not published estimates.

| Parameter | Low | Central | High | Source |
|---|---|---|---|---|
| Nuclear overnight cost, US next build, 2024$/kW | 6,200 | 10,000 | 15,000 | [N1] |
| Same, US historical good builds, 2024$/kW | 4,700* | 5,830 | 7,000* | [N1] |
| Same, China, $/kW | 2,000 | 2,440 | 3,100 | [N1] and Nature |
| Same, Korea, $/kW | 1,762 | 2,487 | 3,000* | [N2] |
| Same, Europe recent, EUR/kW | 5,700 | 9,000* | 12,600 | [N2] |
| Nuclear build time US, years | 5.5 | 7 | 10.8 | [N1] |
| Cost fall per later US pair | 0.10* | 0.20 | 0.25* | own arithmetic [N1] |
| Regulation share of nuclear cost level | 0.02 | 0.20* | 0.35* | section 3 |
| Extra cost per year of delay, share of overnight cost | 0.023 | 0.046 | 0.075 | own arithmetic, see note |
| NRC construction permit, years | 1.5 | 2.0 | 3.5* | [S9] |
| Full EIS, median years | 2.0 | 2.2 | 3.6 | [S6] |
| Cut in review time from the 2026 law | 0.0* | 0.15* | 0.35* | assumption |
| Extra years when an energy project is sued | 1* | 3.9 | 4.5* | [S19] |
| Share of suits the agency loses | 0.10* | 0.25* | 0.55 | [S19] |
| Queue time, years | 3 | 5.1 | 7* | [S13] |
| Share of queued capacity built | 0.10* | 0.13 | 0.25* | [S13] |
| Grid growth per year | 0.010 | 0.010 | 0.023 | [S15] |
| Share of clean policy gains lost at 1% grid growth | 0.40* | 0.80 | 0.80 | [S15] |
| Same at 1.5% | 0.10* | 0.25 | 0.40* | [S15] |
| Clean build change after the 2025 tax law | -0.28* | -0.45* | -0.59 | [S10] |
| Share of counties with a ban, strict state | 0.15* | 0.34 | 0.50* | Ohio [S1] |
| Renewable standard effect on retail price, 7 years | 0.02 | 0.04* | 0.11 | [S4], [S18] |
| Price rise per 5 points of net-metered solar, cents/kWh | 0.5* | 1.1 | 1.5* | [S18] |
| Deaths per TWh, coal | 25 | 25 | 93 | [A3] |
| Deaths per TWh, gas | 1* | 2.8 | 6* | [A3] |
| Deaths per TWh, nuclear, wind, solar | 0.02 | 0.03 | 0.10* | [A3] |
| Benefit to cost ratio of 1990 air rules | 3 | 30 | 90 | [A2] |
| Data center use 2030, TWh | 383 | 620* | 843 | [S16] |
| Nuclear capacity factor | 0.85 | 0.92 | 0.94* | 0.85 is NEA's assumption [N2, V], rest [U] |
| Wind and solar capacity factor, US | 0.32, 0.20 | 0.34, 0.24 | 0.40, 0.28 | [U] |

Notes:

- Delay cost: even spending over the build at 4%, 7% and 10% interest, comparing 10 years with 5. Interest adds 15% at 5 years and 38% at 10 years when the rate is 7%. This leaves out idle labour and inflation, so real delays cost more.
- The learning row is about 20% per extra pair in the projection. The US record from 1970 to 1990 was negative learning, so allow -0.10 when orders are few and designs change.
- Keep regulation and learning separate. Cutting rules changes the cost level. Steady orders of one design change the slope.
- Permit speed acts on queue and review time. It only raises build rates if grid, labour and finance are not the limit.

Target facts for a replay:

| Fact | Value | Tolerance |
|---|---|---|
| Coal share of US power, 2000 and 2025 | 51.7% and 16.3% | 2 points |
| Gas share, 2000 and 2025 | 16.2% and 40.0% | 2 points |
| Nuclear output, 2000 and 2025 | 754 and 785 TWh | 3% |
| Wind plus solar share, 2010 and 2025 | 2.3% and 18.9% | 1.5 points |
| Average retail price, 2015 and 2025, nominal cents | 10.41 and 13.56 | 5% |
| Residential price, 2000, 2015 and 2025, nominal cents | 8.24, 12.65 and 17.23 | 5% |
| California to Texas all-sector price ratio, 2026 | 2.7 | 0.3 |
| Median EIS time, 2019 and 2024 | 3.6 and 2.2 years | 0.4 years |
| Vogtle overrun against plan | x2.5 | 0.3 |
| Capacity in queues, end 2025 | 2,061 GW | 5% |

## 6. Gaps

- Not found or not researched: critical minerals, battery tariffs, nuclear waste costs, NERC demand forecasts, net metering reforms, effects of state siting overrides, final status of the power plant carbon rules, coal retirements in GW.
- The LNG price effect is missing. A 2024 DOE study is remembered as finding about 31% higher wholesale gas prices by 2050 [U]. A search did not confirm it.
- No causal estimate was found of permits on build rates. The 2026 law rows are guesses.
- Retail prices for 2000-2014 are residential only. The 2000-2014 and 2015-2025 parts come from two EIA tables. Queue sizes are for 2025 only, with no split by technology.
- Blocked or unreadable pages: LBNL queue report, Columbia's Vogtle report, the Eash-Gates paper. Their numbers come from excerpts or secondary pages.
- Nuclear costs mix dollar years, currencies and scope. Do not chart them on one axis without converting. Two CSV rows use an approximate year and say so.
- The Flamanville EUR 12,600/kW and Korean 2010-dollar rows come from a search summary, and the exact source page was not confirmed.
- The LBNL data center figures come from a secondary site, and its edition date is unclear.
- OWID and EIA differ slightly for 2025 coal (737 and 735 TWh). OWID totals include small-scale solar.

## Sources

- [N1] INL 2025: https://www.osti.gov/servlets/purl/2571083 | [N2] https://world-nuclear.org/information-library/economic-aspects/economics-of-nuclear-power | [N3] https://ifp.org/nuclear-power-plant-construction-costs/ | MIT news: https://news.mit.edu/2020/reasons-nuclear-overruns-1118
- [A1] https://www.epa.gov/sites/default/files/2015-07/documents/summaryreport.pdf | [A2] https://epa.gov/clean-air-act-overview/benefits-and-costs-clean-air-act-1990-2020-second-prospective-study | [A3] https://ourworldindata.org/safest-sources-of-energy | [E1] https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_1_01
- [S1] https://climate.law.columbia.edu/content/opposition-renewable-energy-facilities-united-states-september-2026-edition | [S2] https://www.newsweek.com/data-center-projects-face-unprecedented-surge-in-blocks-and-delays-study-12240534 | [S3] https://www.ncsl.org/newsletter/details/news-reactor-april-2026-edition | [S4] https://bfi.uchicago.edu/wp-content/uploads/2020/11/BFI_WP_2019-62.pdf
- [S5] https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_5_6_b | [S6] https://ceq.doe.gov/docs/nepa-practice/CEQ_EIS_Timeline_Report_2025-1-13.pdf | [S7] https://www.squirepattonboggs.com/insights/publications/congress-passes-bipartisan-permitting-reform-bill/ | [S8] https://www.aljazeera.com/news/2026/12/3/trump-signs-permitting-bill-for-development-despite-environment-concerns
- [S9] https://www.ans.org/news/article-7818/nrc-approves-terrapower-construction-permit, https://www.ans.org/news/article-8512/nrc-finalizes-rule-on-licensing-reactors-with-prior-doe-or-dod-authorization/ | [S10] https://rhg.com/research/assessing-the-impacts-of-the-final-one-big-beautiful-bill/ | [S11] https://pv-magazine-usa.com/2026/11/27/section-232-solar-tariffs-take-effect-december-4-heres-what-the-industry-needs-to-know/
- [S12] https://www.nber.org/system/files/working_papers/w31938/w31938.pdf | [S13] https://emp.lbl.gov/publications/queued-2026-edition-characteristics | [S14] https://cleanenergygrid.org/wp-content/uploads/2025/07/ACEG_Grid-Strategies_Fewer-New-Miles-2025.pdf | [S15] https://repeatproject.org/docs/repeat_ira_transmission_2022-09-22.pdf | [S16] https://powering-intelligence.epri.com/executive-summary.html
- [S17] https://www.nature.com/articles/s41560-023-01319-3 | [S18] https://www.osti.gov/servlets/purl/3000204 | [S19] https://thebreakthrough.org/issues/energy/understanding-nepa-litigation | [S20] https://www.eia.gov/pressroom/releases/press595.php | [S21] https://coalcosts.edf.org/mechanisms/202c-orders/ | [S22] https://gigawattgap.com/grid-interconnection/grid-constraints/high-level-findings-berkeley-labs-queued-up-2026-edition-on-power-plants-seeking-transmission-interconnection/
