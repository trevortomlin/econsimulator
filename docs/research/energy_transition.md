# Energy transition and climate economics

Data: `data/energy.csv`. Cutoff: December 2026. Many IEA, IPCC and NBER pages refused automated reading, so some figures come from search extracts or reputable secondary pages. Those are listed in section 4. "Own arithmetic" marks numbers derived here from the CSV.

## 1. Timeline

### Oil shocks

| Date | Event | Size |
|---|---|---|
| Oct 1973 to Mar 1974 | Arab embargo on the US | Arab output down 4.4 mb/d by November, 7.5% of world output. Net world shortfall averaged 4.0% [1][2] |
| Jan 1974 | Posted price doubled | $2.90 before the embargo to $11.65 a barrel [3]. Annual average $3.29 (1973) to $11.58 (1974) |
| Oct 1978 to Jan 1979 | Iranian revolution | Iran down 4.8 mb/d, 7% of world output. Net world shortfall averaged only 1.3% [1][2] |
| 1978 to 1980 | Second price rise | Annual average $14.02 to $36.83 |
| 1978 to 1981 | US monetary tightening | Funds rate 6.9% (Apr 1978) to a 19% peak (1981). 12-month CPI peaked near 15% [4] |
| 1986 | Price collapse | $27.56 to $14.43 |
| 2026 | Iran war, Hormuz disruption | IEA calls it the largest supply disruption on record. Brent $69 (2025) to about $96 (2026), forecast $85 (2027) [5] |

### Climate and green policy

| Date | Policy | Size and result |
|---|---|---|
| 1991 | Sweden carbon tax, with income tax cuts and roughly 50% cuts in energy tax | SEK 250/t (EUR 23). EUR 84 in 2004, 106 in 2018, 122 in 2023, 138 in 2026 [6] |
| 2000 | Germany EEG feed-in tariffs | Renewables 6.3% of power use in 2000, 55.1% in 2025. Surcharge 2.05 ct/kWh (2010) to a 6.88 peak (2017), abolished July 2022 and moved to the federal budget: EUR 16.5bn in 2025 [7] |
| 2005 | EU ETS | About EUR 30 in April 2006, near zero in 2007, EUR 5 in 2016, 83.6 in 2023, 64.8 in 2024, 73.4 in 2025, about 87 in late December 2026 [8] |
| 2009 to 2023 | China EV support | $230.9bn in total [9] |
| Aug 2022 | US Inflation Reduction Act | Energy part first scored at $370-391bn over ten years. Later estimates $870bn (CRFB) to $1.2tn (Goldman) and $0.9-2.0tn (Cato) [10] |
| July 2025 | US law P.L. 119-21 (OBBBA) cuts the IRA | Energy provisions save $496bn over ten years. EV credits ended 30 Sept 2025. Wind and solar had to start building by 4 July 2026 or be in service by end 2027. Storage credits run to 2033 [11] |

What happened after the IRA cut: US clean investment was $59bn in Q3 2026, down 22% on the year, the fourth yearly fall in a row. Clean manufacturing investment was $7bn, the lowest since Q1 2023. Wind was down 40%, but utility solar and storage was up 3% [12]. EV share of new US sales went from 10.5% in Q3 2025 to 5.8% in Q2 2026 and 6.5% in Q3 2026 [13].

## 2. Effects

### Oil shocks and GDP

- US GDP grew -2.5% a year over 1974Q1-1975Q1. Without the oil shock it would have been -0.1% (Blanchard-Gali estimates) or +2.3% (Hamilton). For 1979Q2-1980Q2: -0.4% actual, +0.4% or +2.5% without the shock [2]. So the 1973 shock cost 2.4 to 4.8 points and the 1979 shock 0.8 to 2.9.
- A 10% oil price rise cut US output by as much as 1% after two years in the 1970s, and by about zero in the 2000s. CPI inflation rose by more than 1 point in the late 1970s, much less later [14].
- Implied short-run demand elasticity: 0.10 (1973), 0.03 (1979), 0.05 (1980), 0.04 (1990) [2].
- Disagreement: Hamilton puts most weight on oil supply. Kilian finds supply shocks had small average effects and that demand and precautionary buying matter more. Dallas Fed work notes inflation was already above 7% before the embargo. Blinder and Rudd defend the supply-shock account.
- 2026: the IMF puts the hit at 0.9 points of world growth with rigid supply and about 0.3 net of flexible supply and lower oil intensity. World growth forecast 3.1% [15].

### Learning rates (cost fall per doubling of cumulative capacity)

| Technology | Range | Mean or central | Source |
|---|---|---|---|
| Solar PV | 10 to 47% | 23% | Rubin et al. 2015 [16]. Our World in Data: 20% |
| Onshore wind | -11 to 32% | 12% | [16] |
| Offshore wind | 5 to 19% | 12% | [16] |
| Li-ion cells | 14 to 30% | 20% | Ziegler and Trancik 2021 [17] |
| Gas combined cycle | -11 to 34% | 14% | [16] |
| Coal | 5.6 to 12% | 8.3% | [16] |
| Nuclear | negative to 6% | none given | [16] |

- Own arithmetic from the CSV: solar modules 17% per doubling over 2000-2010 and 41% over 2010-2025; solar LCOE 32% and onshore wind LCOE 35% over 2010-2025. Recent falls are far above the long-run rates. Overcapacity, cheaper capital and better sites are mixed in, so do not project 41%.
- Wright's law is a correlation. Cost falls also cause deployment. Kavlak, McNerney and Trancik find R&D and scale did most of the work, with market-growth policy behind about 60% (press figure).
- Costs can rise. Lazard's US mean solar LCOE went from $36 (2021) to $69 (2026), wind $38 to $68, and gas combined cycle $60 to $90. The world averages (IRENA) stayed near their lows [18].

### Intermittency, storage and grids

- Hirth et al.: integration costs of EUR 25-35/MWh at a 30-40% wind share, up to half of generation cost. Heptonstall and Gross: reserve costs below EUR 5/MWh up to a 35% share and below 10 up to 45%, with total costs at higher shares very wide and set by how flexible the system is [19].
- Lazard 2026 US firming adders run from about $8/MWh (wind plus storage, MISO) to $62/MWh (solar, ERCOT) [18].
- Ember: Las Vegas solar plus battery reaches 97% of constant supply at $104/MWh. The last few percent are far more expensive.
- Grids: about $400bn a year is spent and the IEA wants 50% more by 2030. At least 1,700 GW of renewables were stuck in queues in 2025. Storage additions were 307 GWh in 2025.

### Nuclear, fusion, carbon capture

- Nuclear: reactors connected in 2023-2025 took 10.9 years on average, or 9.1 without one outlier (WNISR). Vogtle: $14bn planned, about $36.8bn final, seven years late. Flamanville 3: EUR 3.3bn to as much as 23.7bn. Hinkley Point C: GBP 18bn to GBP 46-49bn, about 2030.
- Cost trend is disputed. Grubler and Koomey see negative learning. Lovering et al. say it is not inherent, since Korean costs fell throughout. Critics say that data set was not public.
- Fusion: NIF reached 8.6 MJ from 2.08 MJ of laser energy (April 2025). That ignores the much larger wall-plug use. ITER: research operation 2034, deuterium-tritium 2039, EUR 5bn more. Company targets: SPARC first plasma 2027, ARC early 2030s, Helion power to grid 2028 (it calls this aggressive). Private funding $14.2bn since 2021. No plant has made net electricity [20].
- Capture: $15-25/t for concentrated streams, $40-120/t for cement and power (IEA). IEEFA puts Gorgon at $138/t. Direct air capture is $500-1,900/t today (IEA 2025), with Sievert et al. projecting $226-835/t at 1 Gt a year of capacity.

### Stranded assets, jobs, energy return, minerals

- Stranded fossil assets: $1-4tn (Mercure 2018), $1.4tn in upstream oil and gas (Semieniuk 2022).
- Renewable jobs: 16.6 million in 2024, up only 2.3%, 44% in China. Fewer than 1% of US workers who leave a dirty job go into a green one (Curtis et al.). About half of displaced Canadian coal miners lost 30% or more of earnings in the short run. In Australia the loss was still 51% after four years.
- Energy return: fossil fuels about 30:1 at the mine but near 6:1 at the final stage (Brockway 2019). Wind and solar estimates run from about 2:1 to 30:1 depending on the boundary. Not settled.
- Minerals: demand nearly doubles by 2040 in STEPS, lithium more than triples, copper up over 25%. The 2025 IEA outlook showed 2035 project gaps of 40% (lithium) and 30% (copper). The 2026 one is somewhat better.

### Carbon pricing and industrial policy

- Meta-analysis of 21 schemes: emissions 5 to 21% lower, or 4 to 15% after correcting for publication bias (Dobbeling-Hildebrandt 2024). An IZA replication paper says the studies have low power.
- EU ETS, French factories: CO2 down 14-16% with no detectable loss of activity (Colmer et al.).
- $40/t covering 30% of emissions: cumulative cut of 4-6%, zero to modest positive GDP and jobs effect (Metcalf and Stock). Against that, Kanzig finds an ETS shock that lifts energy prices 1% cuts industrial output by 0.6 to 1%, real GDP by about 0.3%, emissions by 0.6 to 0.75% and raises unemployment by 0.15 to 0.2 points, with poorer households hit hardest. Returning the revenue offsets much of the consumption loss. The two use different shocks and horizons.
- Sweden: transport CO2 down about 11% against a synthetic control, about 6 points from the carbon tax (Andersson 2019). A replication found 7.7%. Emissions fell 33% while GDP rose 92% over 1990-2021, which is a correlation, not the effect of the tax.
- IRA: nine models gave 43-48% below 2005 emissions by 2035, and 33-40% by 2030 against 25-31% without it (Bistline et al. 2023).
- China: over 80% of every solar manufacturing stage. Clean energy sectors were 11.4% of GDP in 2025 and gave over a third of growth (CREA). The IMF puts all industrial policy at about 4% of GDP a year and says it lowers TFP by 1.2%. Supporters stress cheaper technology for the whole world. Critics stress overcapacity and weak profits.

### Climate damages

| Study | Loss of world GDP | Type |
|---|---|---|
| DICE-2023, Barrage and Nordhaus | 3.1% at 3 C, 7.0% at 4.5 C (1.6% before tipping and judgement add-ons) | Level [21] |
| Howard and Sterner 2017, updated 2025 | 3.2-9.2% non-catastrophic at 3 C, 7.1-12.6% with catastrophic risk | Level, meta-analysis [22] |
| Kalkuhl and Wenz 2020 | 7-14% by 2100 at about 3.5 C | Level, excludes sea level and extremes |
| Nath, Ramey and Klenow | 8-13% by 2100, or 2.2-3.5% per degree | Persistent, not permanent |
| Burke, Hsiang and Miguel 2015 | about 23% by 2100 under RCP8.5 | Permanent growth effect |
| Bilal and Kanzig (QJE 2026) | 12% at peak per 1 C in earlier versions, over 20% long run in the latest | Global temperature shock [23] |
| Newell, Prest and Sexton 2021 | 1-3% (level models). Growth models: 84% loss to 359% gain | Model uncertainty |

- Social cost of carbon: DICE base $66/t (2020, 2019$). Kalkuhl and Wenz $73-142. Bilal and Kanzig over $1,200 in the latest version ($1,065 before).
- Why they differ: whether heat lowers the level of output or its growth rate, and whether local or global temperature is used. Local-temperature studies may miss extremes. Global time-series studies have few independent data points. Neither side has settled it.
- Kotz, Levermann and Wenz (19% loss by 2050) was retracted by Nature in December 2025 over data problems. Do not use it.
- Mitigation cost (IPCC AR6): 1.3-2.7% of 2050 GDP for 2 C and 2.6-4.2% for 1.5 C, or 0.04-0.09 points of growth a year, before counting avoided damages. Way et al. 2022 disagree: a fast transition saves about $12tn because learning continues ($5-15tn range).

### Warming by scenario

SSP 2081-2100 mean and very likely range: SSP1-1.9 1.4 (1.0-1.8), SSP1-2.6 1.8 (1.3-2.4), SSP2-4.5 2.7 (2.1-3.5), SSP3-7.0 3.6 (2.8-4.6), SSP5-8.5 4.4 (3.3-5.7). IEA 2026 for 2100: CPS 2.9, STEPS 2.5, ARC 2.4, NZE 1.5 after a peak near 1.7. Observed: 1.55 C (2024) and 1.43 C (2025). Carbon left from 2027 at even odds: 150 Gt for 1.5 C and 1,035 Gt for 2 C.

## 3. For the model

Rows marked * are modelling judgements built from the evidence above, not published estimates.

| Mechanism | Low | Central | High |
|---|---|---|---|
| Solar cost fall per doubling | 0.10 | 0.20 | 0.32 |
| Onshore wind cost fall per doubling | 0.05* | 0.12 | 0.24 |
| Battery cost fall per doubling | 0.14 | 0.20 | 0.30 |
| Nuclear cost fall per doubling (negative means rising) | -0.10* | 0.00* | 0.06 |
| Integration cost at 35% variable share, $/MWh | 5* | 25* | 60* |
| Nuclear build time, years | 6* | 9 | 15* |
| Energy intensity trend per year (own arithmetic, 2000-2021) | -0.010* | -0.014 | -0.025* |
| Short-run oil demand elasticity | 0.03 | 0.05 | 0.10 |
| GDP effect of +10% oil price, 1970s economy, after 2 years | -0.003* | -0.007* | -0.010 |
| Same, economy after 2000 | 0.000 | -0.001* | -0.003* |
| CPI effect of +10% oil price, 1970s, points | 0.5* | 0.8* | 1.0 |
| Emissions cut from $40/t on 30% of emissions | 0.04 | 0.05 | 0.06 |
| GDP effect of the same tax with revenue recycled | -0.003* | 0.000 | 0.002* |
| Damage share a in loss = a x T^2 (level), T in C | 0.0018 | 0.0035 | 0.0100 |
| Damage per degree, persistent shock version | 0.022 | 0.030* | 0.120 |
| Mitigation cost, share of 2050 GDP, 2 C path | -0.01* | 0.020 | 0.027 |
| Direct air capture, $/t at scale | 226 | 400* | 835 |
| Earnings loss of displaced fossil workers, first years | 0.10* | 0.30 | 0.60* |

Notes: a = 0.0035 reproduces DICE-2023 at both 3 C and 4.5 C. The low case is DICE without add-ons and the high case gives 9% at 3 C. The sim should let the player pick the damage function, since the choice changes the answer more than any policy does.

Target facts for a replay:

| Fact | Value | Tolerance |
|---|---|---|
| Oil price 1973 to 1974, nominal | x3.5 | 15% |
| Oil price 1978 to 1980, nominal | x2.6 | 15% |
| US GDP growth 1974 and 1975 | -0.5% and -0.2% | 1 point |
| US GDP growth 1980 | -0.3% | 1 point |
| World fossil CO2, 1973 and 2025 | 16.9 and 39.0 Gt | 5% |
| CO2 concentration 2025 | 427 ppm | 3 ppm |
| Solar module price fall, 2010 to 2025 | -95% | 3 points |
| Solar plus wind share of power, 2010 and 2025 | 1.8% and 17.3% | 2 points |
| Fossil share of commercial energy, 1973 and 2025 | 97% and 86% | 2 points |
| World EV share of car sales, 2020 and 2025 | 4.4% and 25% | 3 points |

## 4. Gaps

- EU ETS annual averages for 2013-2015 and 2018-2022 are from memory and marked `unverified`. No annual figures for 2005-2012. One source gives EUR 47.3 for 2022, which conflicts with 2022 auction results of EUR 75-90, so it was not used.
- Battery pack prices for 2013-2019 are from memory. 2022 is missing. Money basis changes by year.
- US coal and nuclear LCOE for 2014-2023 are midpoints from a third-party compilation with some errors (its 2010-2012 gas and solar rows disagree with Lazard), so they are marked `unverified`.
- Lazard is US only and nominal. IRENA is global and in 2025 dollars. Do not splice them.
- Primary energy totals are sums over sources. Nuclear looks like heat input and renewables like electricity output, but the metadata does not say. Biomass is held flat after 2015.
- `co2_emissions` for 2025 (39.0 Gt) is above what the Global Carbon Budget headline implies (about 38.4 Gt). The headline probably nets off cement carbonation. Check before mixing the two.
- IEA STEPS emissions for 2050 (30 Gt) come from a trade site and the scenario label is inferred. No CPS totals were found. Most IEA investment figures are first-year estimates, later revised.
- SSP warming is from Wikipedia's copy of the IPCC table. Multi-year means are filed under 2050 and 2090. Sweden's 2000 and 2004 krona rates are rounded.
- Not verified at source: Burke et al. 23%, Way et al. $12tn, Hinkley costs. Kanzig and Bilal-Kanzig numbers differ between paper versions. No sales-weighted battery or EV 2050 path found.

## Sources

- [1] Hamilton, Historical Oil Shocks: https://econweb.ucsd.edu/~jhamilton/oil_history.pdf | [2] Hamilton 2009, tables 2 and 3: https://econweb.ucsd.edu/~jhamilton/Hamilton_oil_shock_08.pdf | [3] https://www.federalreservehistory.org/essays/oil-shock-of-1973-74
- [4] https://www.federalreservehistory.org/essays/oil-shock-of-1978-79 | [5] https://www.eia.gov/pressroom/releases/press595.php and https://www.iea.org/topics/the-middle-east-and-global-energy-markets | [6] https://government.se/carbontax and the 2023 Ministry of Finance slides linked in the CSV
- [7] https://www.umweltbundesamt.de/en/indicator-share-of-renewables-in-gross-electricity, https://www.ihk.de/lippe-detmold/hauptnavigation/beraten-und-informieren/energie/aktuelles/eeg-konto-4803792 | [8] https://icapcarbonaction.com/en/ets/eu-emissions-trading-system-eu-ets, https://tradingeconomics.com/commodity/carbon, https://en.wikipedia.org/wiki/European_Union_Emissions_Trading_System | [9] https://www.csis.org/blogs/trustee-china-hand/chinese-ev-dilemma-subsidized-yet-striking
- [10] https://www.cato.org/policy-analysis/budgetary-cost-inflation-reduction-acts-energy-subsidies, https://www.crfb.org/node/31234/ | [11] https://www.everycrsreport.com/reports/IN12625.html, https://www.mintz.com/insights-center/viewpoints/2906/2025-09-16-obbba-major-shift-federal-clean-energy-tax-incentives | [12] https://rhg.com/research/clean-investment-monitor-us-q3-2026-update/
- [13] https://www.coxautoinc.com/market-insights/q3-2026-ev-sales/ | [14] Blanchard and Gali 2007: https://ceepr.mit.edu/wp-content/uploads/2023/02/2007-011.pdf | [15] IMF WEO October 2026: https://www.imf.org/-/media/files/publications/weo/2026/october/english/ch1.pdf
- [16] Rubin et al. 2015, https://doi.org/10.1016/j.enpol.2015.06.011 | [17] https://pubs.rsc.org/en/content/articlehtml/2021/ee/d0ee02681f | [18] Lazard LCOE+ v19.0: https://www.lazard.com/media/kcfconhf/lazards-lcoeplus_vf.pdf
- [19] https://econpapers.repec.org/RePEc:eee:renene:v:74:y:2015:i:c:p:925-939, https://doi.org/10.1038/s41560-020-00695-4 | [20] https://lasers.llnl.gov/science/pursuit-of-ignition, https://www.iter.org/node/28514, https://www.neimagazine.com/news/fusion-industry-attracts-record-annual-funding-of-4-48bn/ | [21] PNAS 2024, https://doi.org/10.1073/pnas.2312030121
- [22] https://link.springer.com/article/10.1007/s10640-025-01016-7 | [23] https://www.nber.org/papers/w32450. Others: Nath https://www.nber.org/papers/w32761, Kanzig https://www.nber.org/papers/w31221, Metcalf and Stock https://www.nber.org/papers/w27488, Andersson https://doi.org/10.1257/pol.20170144, retraction https://www.nature.com/articles/s41586-025-09726-0
