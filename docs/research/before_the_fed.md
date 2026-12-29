# Before the Fed: no central bank and little regulation

Data: `data/us_1870.csv`. Main span is the US, 1870 to 1928. Rows for eras put the first year of the
era in the `year` column. "Computed" rows are standard deviations or ratios worked out from the named source.

Items marked (m) come from general knowledge and were not checked on a page.

## 1. Timeline

| Date | Event | Size |
|---|---|---|
| 1716-1845 (m) | Scottish free banking: free entry, competing private notes, note clearing | Public losses 32,000 pounds over 1695-1841. Failure rate 4.0 per 1,000 banks, against 18.1 in England (White, via Selgin) |
| June 1772 | Ayr Bank stops payment in Scotland | It had issued about 1.2 million pounds in advances and bills |
| 1837-1863 | US state "free banking" laws, notes backed by state bonds | About half of 709 free banks in NY, WI, IN and MN closed. About 16% did not redeem notes at par (Rolnick and Weber) |
| 1863-64 (m) | National Bank Acts: federal charters, notes backed by US bonds, no branches | 1,612 national banks by 1870, 7,473 by 1913 |
| Sept 1873 | Major panic. Jay Cooke fails, NYSE shuts for ten days, cash payments suspended | 101 bank failures in the panic. Davis industrial output -6.0% to 1875 |
| 1879 (m) | US returns to gold convertibility | CPI fell 1.6% a year from 1870 to 1896 |
| May 1884 | Incipient panic, New York | 42 failures, contained by the New York Clearing House |
| 1887, 1890 (m) | Interstate Commerce Act, Sherman Act | 18 Sherman cases in the first ten years |
| Nov 1890 | Incipient panic, New York | 18 failures, contained by private lending |
| 1893 | Major panic, silver and gold reserve fears | 503 failures in the panic, 496 suspensions in the year (5.2% of banks). Industrial output -15.3% from 1892 to 1894 |
| 1893 | Railroad Safety Appliance Act | Coupler deaths of trainmen fell from 1.73 to 0.78 per 1,000 between 1889 and 1901 |
| 1895-1904 | Great merger movement | About 301 firms a year absorbed, 1,028 in 1899 |
| Oct-Nov 1907 | Major panic | 73 failures in the panic. Clearinghouses in 73 cities limited cash. Industrial output -15.6% |
| 1910-1921 | Workers' compensation: New York first, 44 states from 1911 to 1921 | |
| 23 Dec 1913 | Federal Reserve Act. Banks open Nov 1914 | |
| Aug 1914 | War crisis, no major banking panic | About $386 million of Aldrich-Vreeland notes issued, before the Fed opened |
| 1920-21 | Deflation and slump under the Fed | CPI -10.9% in 1921. M2 -5.6% |
| 1921-28 | Farm bank failures under the Fed | 505 to 976 suspensions a year, 2.2% of banks a year |
| 1935 | Bank of Canada founded | No Canadian bank failed in the Depression |

Federal spending averaged 2.5% of GNP from 1870 to 1913. All levels of government together spent 7.8%
in 1902, 8.4% in 1913 and 11.7% in 1927. "Minimal government" in this period means about 8%, not zero,
with most of it state and local. Tariffs were high, so it was not free trade either (m).

## 2. Effects

### Was output less stable without a central bank?

Volatility of output around trend, percent (Selgin, Lastrapes and White 2012, table 2):

| GNP series | 1869-1914 | 1915-1946 | 1947-2009 | 1984-2009 |
|---|---|---|---|---|
| Kuznets-Kendrick | 5.06 | 9.32 | 2.55 | 1.71 |
| Romer 1989 | 2.66 | 9.22 | 2.55 | 1.71 |
| Balke-Gordon 1989 | 4.27 | 10.20 | 2.77 | 1.70 |

The answer for 1870-1913 against postwar depends on which GNP series you trust. All three agree that
the first 30 years of the Fed were the worst, and that the years after 1984 were the calmest.

- **Romer** (1986, 1989): old figures exaggerate swings because they are built from commodity output and
  a residual method. Applying the old unemployment method to postwar data makes the postwar era look
  just as volatile. Peak 1890s unemployment is 12.4% in her series and 18.4% in Lebergott's.
- **Balke and Gordon** (1989): with better construction, transport and price data, the traditional view
  stands. Prewar volatility is 1.6 to 1.9 times postwar in most of their variants.
- **Ritschl, Sarferaz and Uebele** (2008, cited by Selgin et al.): no postwar calming in a 53-series
  factor model. The result flips if only non-farm real series are used with fixed weights.
- **Romer** (1999), growth rates: GNP SD 3.0 (1886-1916), 7.1 (1920-40), 2.5 (1948-97). Recessions
  averaged 9.7, 14.0 and 10.7 months. Expansions averaged 34, 32 and 52 months.

Era statistics in the CSV (computed, percent):

| Era | GDP growth SD | Per-head growth SD | CPI inflation SD | Mean inflation | Months in NBER recession | NBER peaks |
|---|---|---|---|---|---|---|
| 1870-1913 | 3.4 (Romer) | 4.6 | 2.8 | -0.6 | 50% | 11 |
| 1919-1941 | 7.4 | 7.4 | 6.5 | 0.1 | 38% | 5 |
| 1946-1983 | 3.7 | 3.5 | 4.0 | 4.7 | 19% | 8 |
| 1984-2007 | 1.4 | 1.5 | 1.0 | 3.1 | 6% | 3 |

The 1946 demobilisation drives the third row up. From 1948 the GDP figure is 2.8.

The 50% figure is disputed. NBER dates before 1927 used detrended data, which adds and lengthens
recessions. On Davis's industrial output dates, 7 downturns cover about 23% of 1870-1913 (computed on
annual dates), and 1873 lasts two years, not five and a half. Use a 23% to 50% range.

### Prices

- Before the Fed, prices were noisy year to year and stable over decades. Quarterly inflation SD was
  8.3% in 1875-1914 against 2.5% in 1947-2010. One-quarter autocorrelation was 0.18 against 0.80. Mean
  inflation was about 0% against 3.4% (Selgin et al., table 1).
- Bordo, Dittmar and Gavin (2007): the gold standard gave long-run price stability but more short-run
  movement than an inflation target would. Average US inflation was 1.6% in 1880-1913 and 4.0% in
  1968-2001.
- The gold price level drifted with gold supply: -1.6% a year for 1870-1896, +1.0% for 1896-1913.
- Deflation did not stop growth. Romer's real GNP grew 4.1% a year and Maddison GDP per head 1.7% a
  year from 1870 to 1913. Falling prices did hurt debtors, which drove the silver movement (m).

### Panics

- **Jalil** (2015): major panics in 1873, 1893 and 1907 after the Civil War, and one per 12.9 years
  over 1825-1914. Output falls about 10% in the year after a major panic. Downturns with a major panic
  cut industrial output 12.3% and took 2.7 years to recover. Those without cut 4.5% and took 1 year.
- **Miron** (1986) put the chance of a major panic at 0.316 a year and credited the Fed with ending
  them by smoothing seasonal credit. Jalil says that panic list was wrong and the change much smaller.
- **Bernstein, Hughson and Weidenmier**: after the Fed opened, September-October call rate volatility
  fell more than 70% and stock volatility 40%. The effect loses significance when the big panic years
  are included. Clark (1986) credits the wartime suspension of gold instead.
- **Hanes and Rhode** (2013): most postbellum crises trace back to cotton harvest shocks, and a central
  bank could have prevented those even on gold.
- The Fed did not prevent 1930-33. Panics ended with deposit insurance in 1933-34.

### Did the panics come from too little regulation, or from bad regulation?

- **Free-market case** (Selgin, White, Calomiris, Friedman and Schwartz in part): US law banned
  branching, tied notes to scarce Treasury bonds and pushed reserves into New York. Canada had none of
  these, had at most 41 banks with many branches, no central bank until 1935 and no panics. The US had
  8,201 recorded banks in 1890. Average depositor losses were about 60% larger in the US (Williamson
  1989). Clearinghouses contained 1884 and 1890 privately. State deposit insurance schemes of the
  1920s all collapsed.
- **Interventionist case**: clearinghouses failed to stop 1873, 1893 and 1907. Private liquidity runs
  out when everyone needs it. Canadian banks were few, coordinated, and may have been insolvent at
  market values in the 1930s and kept open by official forbearance (Kryzanowski and Roberts 1993).
  Scotland and Canada are only two cases, and Scotland could draw on London (m).
- **A useful check on both**: bank stability did not mean output stability. GDP per head fell 33% in
  Canada and 33% in the US from 1929 to 1933. The SD of growth for 1871-1913 was 5.0% in Canada and
  4.6% in the US (Maddison, computed). Canada also imported much of the US slump through trade.
- **Free banking 1837-63**: the "wildcat" story is mostly wrong. Rolnick and Weber tie failures to
  falling prices of the state bonds that backed notes, not to fraud. Losses were still real: some
  Minnesota notes paid 16 cents on the dollar.
- **Branching**: Jayaratne and Strahan (1996) find that lifting state limits raised income growth 0.5
  to 1.0 points. Freeman (2002) thinks that is overstated. Morgan, Rime and Strahan (2004) find state
  swings about 25% smaller after interstate banking.

### Regulation of work, food and markets

| Rule | What it seems to have done | What it cost, or doubts |
|---|---|---|
| Workers' compensation | Fatal accidents fell in manufacturing | Rose in coal, where prevention was dear. Non-union workers paid part of it in lower wages (Fishback and Kantor) |
| Safety Appliance Act 1893 | Coupling deaths fell by more than half | All-cause rail deaths barely moved: 2.67 to 2.50 per 1,000 from 1889 to 1901 |
| Weak mine rules | US soft-coal deaths 3.53 per 1,000 against 1.28 in Britain, 1900-04 | Geology and piece rates differ too |
| Child labor laws | Boys aged 10-15 at work: 32.5% (1880), 26.1% (1900), 6.4% (1930) | Moehling (1999) finds the laws explain little. Income, schooling and machines did most. Others blame weak enforcement |
| Water filtration | Typhoid deaths down nearly 40% (Anderson, Charles and Rees) | They find little effect on total deaths. Cutler and Miller find a large one, later revised down |
| 1906 food and drug law | Law and Libecap: consumer protection, industry rivalry and publicity all drove it | Effect on consumers is not settled |
| Sherman Act | Little enforcement before 1904 | It may have pushed cartels to merge (Bittlingmayer). Smythe disagrees. Lamoreaux: many merged firms soon lost share to rivals |

Costs of modern regulation: Coffey, McLaughlin and Peretto estimate 0.8 points of annual US growth lost
over 1980-2012. Dawson and Seater find a larger drag. Both come from authors who lean on counts of
pages or restrictions, and cause is hard to show. On the other side, OMB put major rules of 2006-2016
at $219-695 billion a year in benefits against $59-88 billion in costs, as reported in the press.
Agencies write those estimates themselves and only 137 of 609 major rules had both sides in money terms
in the draft. The two methods measure different things, so neither refutes the other.

### Inequality

WID puts the top 1% wealth share near 35% in 1880-1910, 47% in 1913 and 49% in 1928. The jump from 1910
to 1913 is a change of method, not an event. Sutch argues the pre-1913 US figures are weak.

## 3. For the model

| Mechanism | Low | Central | High | Basis |
|---|---|---|---|---|
| Major panic chance per year, unit banks, no lender of last resort | 0.06 | 0.08 | 0.14 | Jalil: 1 per 12.9 years. High end is my judgement. Miron's 0.316 is disputed |
| Same, branch banking (Canada) | 0 | 0.01 | 0.03 | No panics before 1914. Nonzero values are my judgement |
| Industrial output fall, downturn with major panic | 6% | 12% | 16% | Jalil tables 6 and 9 |
| Industrial output fall, no major panic | 3% | 4.5% | 6% | Jalil table 9 |
| Recovery time to old peak, with / without panic | 2 / 1 yr | 2.7 / 1 yr | 3 / 1 yr | Jalil table 9 |
| Banks suspended in a panic year | 0.4% | 1.2% | 5.2% | HSUS: 1907, 1873, 1893. Pre-1892 counts are incomplete |
| Bank failures per year, 1870-1913 | 0.3% | 0.5% | 1.7% | HSUS: 10th percentile, median, 90th. Mean 0.9% |
| Rate jump in a panic year, commercial paper | 0.4 pt | 1 pt | 2.2 pt | 1907 against 1906, 1893 against 1892. Central is my judgement |
| M2 change in the panic year or next | -1% | -4% | -6% | 1908, 1893. High is 1921 |
| Trend inflation under gold | -1.6% | 0% | 1.0% | CPI, two halves of the era |
| Quarterly inflation persistence, gold / Fed | 0.0 / 0.7 | 0.2 / 0.8 | 0.3 / 0.9 | Selgin et al. |
| Autumn cash demand shock with no elastic currency | off | on | on, larger with bad cotton crop | Miron; Hanes and Rhode |
| Effect of lender of last resort on autumn rate volatility | 0% | -40% | -70% | Bernstein et al.; low end is Clark's view, central my judgement |
| Federal spending, share of GNP | 1.9% | 2.5% | 4.2% | HSUS, 1870-1913 |
| All government spending, share of GNP | 7% | 8% | 9% | HSUS 1902, 1913 |
| Growth drag from full modern regulation, per year | 0 | 0.2 pt | 0.8 pt | Low is no effect, high is Coffey et al., central my judgement |
| Benefit per $1 of cost, major rules | 2.5 | 5 | 12 | From the OMB range (computed). Central is my judgement |

Mechanisms to have:

1. A switch between unit and branch banking, separate from the central bank switch. The history says
   the two are different treatments.
2. A money base set by gold flows, with a slow drift from gold supply.
3. Reserves held at city banks, so country withdrawals in autumn drain the centre.
4. Runs that end in suspension of cash payments, not only in failure.
5. A central bank whose policy can be bad. 1921 and 1930-33 should be reachable with the Fed on.
6. Wages or debts that do not adjust to deflation in step with prices.
7. Regulation with both a cost and a benefit channel. Without the benefit side, "minimal government"
   wins by construction.

### Target facts for a no-Fed replay (1870-1913)

| Fact | Target | Tolerance |
|---|---|---|
| Real GDP per head growth | 1.7% a year | +/- 0.4 |
| SD of annual GDP growth | 3.4% (4.6% per head on Maddison) | 2.5 to 5.0 |
| Mean CPI inflation | -0.6% a year | +/- 1.0 |
| SD of annual CPI inflation | 2.8% | 2.0 to 3.6 |
| Major panics in 44 years | 3 | 2 to 5 |
| Share of time in recession | 23% (Davis) to 50% (NBER) | anywhere inside |
| Unemployment, 1893-98 peak | 12.4% (Romer), 18.4% (Lebergott) | 11 to 19 |
| M2 to GNP ratio | 0.18 (1870) to 0.41 (1913) | +/- 0.05 |
| Farm share of the labor force | 53% (1870) to 31% (1910) | +/- 4 points |
| Federal debt to GNP | 33% (1870) to 3% (1913) | +/- 4 points |

Comparisons between runs:

- The Fed on, 1919-1941: growth volatility about twice that of 1870-1913 (7.4 against 3.4).
- Branch banking with no central bank should give almost no bank failures but similar output volatility.
- No result here supports a large, certain gain or loss from removing the Fed. Report a spread.

## 4. Gaps

- No yearly unemployment before 1890. Vernon (1994) covers 1869-1899 but I could not read his table.
- No yearly real GDP from Johnston and Williamson. `real_gdp` is Romer's GNP in 1982 dollars. The
  Balke-Gordon yearly series was not readable either, only its volatility.
- `real_gdp_per_head` is Maddison, a different source from `real_gdp`. Do not divide one by the other.
- CPI before 1913 is published in whole numbers, so yearly inflation has rounding steps of about 3.5
  points. `gnp_deflator` is smoother to work with.
- `bank_count` breaks at 1896 (9,469 on the old basis, 12,112 on the new). Bank suspensions before
  1892 are incomplete, use a June year, and leave some private banks out. Failure rates for the 1870s
  and 1880s are probably too low.
- Fiscal ratios divide a June fiscal year by calendar GNP. All-government totals cover four years only.
- Fiscal, bank, population, rate and stock figures were read by eye from page scans. The budget rows
  pass receipts minus spending equals surplus. The others passed only length and spot checks.
- NBER recession dates came through Wikipedia. Population before 1900 is interpolated between censuses.
- These were read only as search summaries or abstracts: Rolnick and Weber, Williamson, Miron,
  Bernstein et al., Hanes and Rhode, Fishback and Kantor, Moehling, Law and Libecap, Bittlingmayer,
  Jayaratne and Strahan, Coffey et al., OMB. Check the originals before quoting exact figures.
- Not found: Stigler on Sherman Act effects, Peltzman on drug rules, losses to depositors by panic.
