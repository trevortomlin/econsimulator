# America today: starting point 2025 and official forecasts

Data: `data/us_2025.csv` (levels) and `data/us_forecasts.csv` (forecasts by year). Written 29 December 2026.

[V] read on a page or in a document. [S] search excerpt only. [U] memory, not confirmed.
"Computed" means worked out here from the tagged numbers. CBO, SSA and OECD pages refused automated
reading, so CBO numbers come from Tax Policy Center, CRFB, the House Budget Committee and press reports.
[V] on a CBO number therefore means "read in the secondary source". Web page reads went through a
summarizing tool. The CBO fiscal tables were read from the PDF text itself.

## 1. The economy in 2025 and 2026
| Fact | 2025 | Latest 2026 | Tag |
|---|---|---|---|
| Real GDP, billion 2017 USD | 23,943 | | [V] BEA via FRED |
| Nominal GDP, billion USD | 30,861 | 33,068 (Q3, annual rate) | [V] |
| Real GDP growth | 2.3% (annual average) | 2.2% in Q2, 4.3% in Q3 (annual rate) | [V] |
| Nominal GDP growth, GDP price growth | 5.0%, 2.6% | | [V] computed |
| CPI inflation | 2.7% | 3.7% (12 months to November) | [V] computed |
| Unemployment | 4.3% | 4.0% (November) | [V] |
| Fed funds rate | 4.21% average, 3.72% in December | 3.88% (November), then raised to 4.00-4.25% on 9 December | [V], the raise [S] |
| 10 year Treasury | 4.29% | 4.97% (November) | [V] |
| Population | 341.8 million | 342.3 million | [S] |
| GDP per head | $90,300 | | computed |
| Median household income, and after tax | $87,460, $76,060 | | [V], [S] |
| Investment to GDP (private, gross) | 18.0% | | [V] |
| Net exports, defense (BEA definition) to GDP | -3.0%, 3.6% | | [V] |
| Health spending to GDP | 18.5% | 18.7% (older projection) | [S] |

The big change since early 2026 is higher inflation and higher rates. The Fed cut to about 3.6% and is now
raising. PCE inflation is put at 3.7% for 2026 by both the Fed and CBO [V]. The 2025 levels alone would
start a run with calmer prices than the country now has.

### Work by age, 2025 [V, BLS, 11 months because October was not collected]
Participation is 71.4% at 20-24, 83.6% at 25-34, 84.4% at 35-44, 82.5% at 45-54, 66.6% at 55-64 and 19.1% at 65+.
Unemployment falls with age: 14.0% at 16-19, 8.3% at 20-24, 4.3% at 25-34, about 3% after that. All ages are in the CSV.

### Households
- Total household debt was 67.8% of GDP at the end of 2025: mortgages 44.7%, everything else 23.2% [V, computed]. This is the Fed's Z.1 measure and includes nonprofits.
- The New York Fed credit report uses a narrower measure: $19.1 trillion in Q3 2026, with $13.4 trillion of mortgages, $1.73 trillion of car loans, $1.66 trillion of student loans and $1.29 trillion on cards [S].
- A median new house cost $415,400, or 4.75 times median household income [V, computed]. This covers new houses only. The usual ratio uses existing homes, which I did not find.
- Homeownership was 65.3% in 2025 and 65.5% in Q3 2026 [V].

### Income and wealth
- Gini of household money income: 0.490 [S, Census]. After taxes and credits it is 8.7% lower [S], so about 0.447 (computed).
- These are survey measures. The after-tax one leaves out non-cash transfers such as health cover. CBO publishes a wider "after taxes and transfers" Gini, which I did not get.
- Top 1% share of wealth: 28.2% in 2025 (mean of quarters), 29.0% in Q3 2026 [V, Fed DFA].
- Official poverty 10.2%, supplemental measure 13.1%, uninsured all year 7.9% [V].
- Labor share. Only the narrowest definition was found: wages and salaries were 42.0% of gross domestic income [V]. It leaves out employer benefits, payroll contributions and self-employment income. Wider definitions give much higher numbers. Do not compare 42% with the model's wage share unless the model also leaves out benefits.

### Trade
- Tariffs collected were 7.8% of imports in 2025 and 6.7% in July 2026, against 2.3% in 2024. Copied from `us_people_budget.csv`, not checked again here.
- The Supreme Court ended the emergency-powers tariffs on 20 February 2026. Refunds began in May. New section 301 tariffs of 10% to 12.5% now cover more than 80 countries [S, CBO August 2026].

### Sectors
- Payroll jobs: goods 13.6%, private services 71.6%, government 14.8% [S, BLS]. Farm self-employed are outside this count.
- GDP: private services 73.0%, information 5.5%, both Q3 2025 [S, BEA]. Goods and government together make the other 27%.

### Energy
- Electricity: 4,429 TWh at utility scale, up 2.8%. Gas 41%, nuclear 18%, coal 17%, wind 11%, solar 7%, hydro 6% [S, EIA]. That is about 13,000 kWh per person (computed).
- EIA's outlook gives nuclear 17% and coal 16% for the same year [V]. The gap is rounding and what is counted.
- Total primary energy has stayed between 88 and 99 quadrillion Btu for about 30 years [V]. No exact 2025 figure was found.

## 2. Who taxes and who spends
### What was found, % of GDP

| | Federal | State and local | Tag |
|---|---|---|---|
| Total revenue | 17.2 (FY2025) | not found | [V] |
| Total taxes | not found | 7.2 | [S] computed, Census |
| Personal income tax | not found | 1.9 | [S] computed, BEA |
| Total outlays, of which net interest | 23.1, 3.2 (FY2025) | not found | [V] |
| Social Security plus federal health care | 11.2 | | [V, CRFB] |
| Social Security alone | 5.2 | | [V, CRS] computed |
| Veterans, mandatory | 0.8 | | [V, CRFB] |
| Mandatory without interest (FY2026) | 14.2 | | [V, House] |
| Discretionary (FY2026) | 5.9 | | [V, House] |

All governments together took 26.2% of GDP in tax in 2025 [S, OECD, preliminary]. Do not add the rows above to
get it: OECD, Census and CBO count different things.

Penn Wharton's revenue table lists 2025 federal receipts by source, but its total is $4.6 trillion against
CBO's $5.2 trillion [V]. I could not explain the difference, so those rows are not in the CSV.

### Who does what
- Old splits show who does the job; the amounts are out of date. Police 2005: localities $64.7 billion, states $10.0 billion. Roads 2005: states $76.6 billion, localities $48.0 billion. Welfare 2004: states $292 billion of $335 billion [S].
- Schools in 2020-21: 11% federal, 46% state, 44% local. See section 7 of `people_and_budget.md`.

## 3. Official forecasts
### Economy

| | 2026 | 2027 | 2028 | 2029 | Later | Tag |
|---|---|---|---|---|---|---|
| Real growth, CBO December 2026 | 2.6 | 2.2 | 2.2 | 2.0 | | [V] |
| Real growth, CBO February 2026 | 2.2 | 1.8 | 1.8 | 1.8 | 1.8 to 2036, 1.5 by 2056 [S] | [V] |
| Real growth, Fed December 2026 | 2.9 | 2.5 | 2.2 | 2.3 | 2.2 | [V] |
| Real growth, OMB September 2025 | 3.2 | 3.1 | 3.1 | 3.1 | 2.9 to 2035 | [V] |
| Real growth, Penn Wharton | 2.2 | | | | 1.8, then 1.6, then 1.3 by decade | [V] |
| Real growth, IMF October 2026 | 2.3 | 2.3 | | | | [S] |
| PCE inflation, CBO December | 3.7 | 2.4 | 2.2 | 2.1 | 2.0 (February) | [V] |
| PCE inflation, Fed | 3.7 | 2.4 | 2.2 | 2.0 | 2.0 | [V] |
| Unemployment, CBO December | 4.0 | | | 4.1 | 4.2 from 2032 (February) | [V] |
| Unemployment, Fed | 4.1 | 4.2 | 4.2 | 4.2 | 4.2 | [V] |
| Fed funds, CBO December | 3.9 | 4.4 | 4.2 | 4.1 | | [V] |
| Fed funds, Fed | 4.1 | 4.6 | 4.1 | 3.6 | 3.4 | [V] |
| 10 year, CBO December | 5.0 | 4.9 | 4.8 | 4.7 | 4.4 (February) | [V] |

Most rows are Q4 over Q4 or year end. IMF and Penn Wharton rows are annual. OMB assumes the
administration's policies work as planned [U]. It is the only one near 3% growth.

### Federal budget, CBO February 2026, current law [V]
| % of GDP | 2025 | 2030 | 2036 | 2046 | 2056 |
|---|---|---|---|---|---|
| Revenue | 17.2 | 17.6 | 17.8 | 18.3 | 18.8 |
| Spending without interest | 19.9 | 19.7 | 19.8 | 20.3 | 21.0 |
| Net interest | 3.2 | 3.8 | 4.6 | 5.7 | 6.9 |
| Deficit | 5.8 | 5.9 | 6.7 | 7.7 | 9.1 |
| Debt held by the public | 99 | 108 | 120 | 144 | 175 |
| Debt if current policies are extended (Gale and Auerbach) | 99 | 110 | 129 | 166 | 211 |

- The CSV has every year from 2025 to 2056 for both paths.
- The primary deficit stays near 2% of GDP. Interest causes nearly all of the rise in the deficit.
- Worked out from these tables, the average rate on the debt goes from 3.3% to 4.1%, while nominal growth falls from 5.1% to 3.5%. The rate passes growth in 2032. After that debt grows by itself, even with a balanced primary budget.
- The February baseline is already too kind. CBO's August update puts the 2026 deficit at $2.1 trillion instead of $1.9 trillion and adds $0.9 trillion over 2027 to 2036 from lost tariffs [S]. The 10 year yield is now 0.6 points above the February path [V].
- Gross debt, which includes trust funds, was 123% of GDP in 2025 and reaches 190% in 2056 [S].

### Social Security and health
- The retirement fund runs out in Q4 2032. Retirement and disability funds combined run out in Q3 2034 [V, CRS on the 2026 trustees].
- Cost: 5.3% of GDP in 2026, peak of 6.9% around 2084 [S].
- Workers per beneficiary: 2.6 in 2025, 1.9 by 2075 [S].
- Health spending: 18.7% of GDP in 2026, 20.6% in 2034 [S, CMS June 2026].

### People
- CBO: 349 million in 2026, 364 million in 2056. Deaths pass births in 2030. Growth stops in 2056 [V, through a repost]. CBO counts the "Social Security area", which is larger than the Census resident count of 342 million.
- Penn Wharton: 343.5 million in 2026, 371.5 million in 2056. Participation at 16+ falls from 64.5% to 62.2%, mostly from ageing [V].
- Penn Wharton's 64.5% is an annual measure and does not match the BLS 62.4%. Use its change of -2.3 points, not its level.
- Age 65+: 18.4% in 2025. About 24% in 2056, worked out from Brookings ratios. See `us_people_budget.csv`.

### Electricity, EIA 2026 [V]
- Demand grows 0.9% to 1.6% a year to 2050, which adds up to 25% to 50%. The last five years ran at 2.1%.
- 2050 mix in the baseline: gas about 40%, wind about 20%, solar about 20%, nuclear 12% to 15%. Coal is under 1% if power plant greenhouse gas rules stay and about 5% if they go.
- Data centers and electric cars make 50% to 80% of the growth.

### AI
Added productivity growth, points a year over about ten years [S, from section on AI in `frontier_tech.md`]:

Acemoglu 0.07. CBO 0.1. Penn Wharton 0.2 at its 2032 peak. OECD 0.4 to 1.3. Aghion and Bunel 0.7.
Goldman Sachs (2023) about 1.5. McKinsey 0.5 to 3.4 (all automation).

The range is about 20 to 1 between Acemoglu and Goldman, so AI is the widest uncertainty here. None of these
were checked again for this note. CBO's growth path already contains its own 0.1, so do not add it twice.

## 4. For the model
### Recommended start, 2025

| Setting | Value | Setting | Value |
|---|---|---|---|
| Unemployment | 0.043 | Deficit / GDP | 0.058 |
| Participation 16+ | 0.624 | Primary deficit / GDP | 0.027 |
| Inflation (CPI) | 0.027 | Net interest / GDP | 0.032 |
| Policy rate | 0.042 | Public debt / GDP | 0.99 |
| 10 year yield | 0.043 | Federal revenue / GDP | 0.172 |
| Nominal growth | 0.050 | State and local taxes / GDP | 0.072 |
| Investment / GDP | 0.18 | Mortgage debt / GDP | 0.45 |
| Net exports / GDP | -0.03 | Other household debt / GDP | 0.23 |
| Tariff rate | 0.078 | House price / income | 4.75 |
| Gini before tax | 0.49 | Homeownership | 0.653 |
| Gini after tax | 0.447 | Top 1% wealth share | 0.282 |
| Age 65+ share | 0.184 | Health spending / GDP | 0.185 |

### Suggestions
1. Give the 2026 price shock as an event: PCE inflation 3.7%, back to about 2.2% by 2028, and a 10 year yield near 5%.
2. Charge interest on the old debt at its average rate (3.3%), not the new-loan rate. Let the average drift toward the 10 year yield as debt rolls over.
3. Have two fiscal paths: current law, and current policy extended. They are 36 points of GDP apart by 2056.
4. Trigger a Social Security choice in late 2032: cut benefits, raise payroll tax, or borrow. CBO's debt path assumes full benefits are paid: capping them would cut 2036 debt by $3.4 trillion [V, CRFB].
5. Make AI a scenario knob from 0.1 to 1.5 points a year. Keep the default near 0.1 to 0.2 to match CBO and Penn Wharton.
6. Forecasts stop at 2056. For 2057 to 2060, hold 2056 growth and rates and let debt follow. That is our extension, not an official one.
7. Do not tune the model to hit forecasts. Use them as a comparison band. They are other models, not facts.

### Target facts
Tolerances are judgment calls, except where a range is quoted.

| Fact | Target | Tolerance | Basis |
|---|---|---|---|
| Real growth, average 2027-2036 | 1.8% a year | 1.2 to 2.5 | CBO, Penn Wharton; EIA low and high cases |
| Real growth, average 2047-2056 | 1.3 to 1.5% | 0.8 to 2.2 | Penn Wharton, CBO |
| Inflation, average 2028-2036 | 2.0 to 2.3% | +/- 0.7 | CBO, Fed |
| Unemployment, average outside slumps | 4.2% | 3.7 to 5.0 | CBO, Fed, OMB |
| 10 year yield, average 2030-2036 | 4.4% | 3.3 to 5.0 | CBO, OMB |
| Public debt / GDP, 2036 | 1.20 | 1.10 to 1.35 | CBO; current policy 1.29 |
| Public debt / GDP, 2056 | 1.75 | 1.40 to 2.15 | CBO; current policy 2.11 |
| Net interest / GDP, 2036 | 4.6% | 3.8 to 5.5 | CBO |
| Year the average debt rate passes nominal growth | 2032 | 2028 to 2040 | computed |
| Population, 2056 against 2026 | +4% to +8% | 0 to +15% | CBO, Penn Wharton |
| Participation 16+, change to 2056 | -2.3 points | -1 to -4 | Penn Wharton |
| Age 65+ share, 2056 | 24% | 21 to 26 | Brookings ratios |
| Health spending / GDP, 2034 | 20.6% | 19 to 22 | CMS |
| Electricity demand, 2050 against 2025 | +25% to +50% | +15% to +75% | EIA |
| Nuclear share, 2050 (no new policy) | 12 to 15% | 8 to 20% | EIA |
| Gas share, 2050 | 40% | 25 to 50% | EIA |

## 5. Gaps
**Wanted but not found**

- Federal, state and local taxes by type: federal income, payroll and corporate tax for 2025, property tax, sales tax, and the split between states and localities. This is the largest hole. The Census state and local finance tables for 2024 and Treasury's September 2025 statement have it.
- Current state and local spending on schools, health, roads and police as a share of GDP.
- Education, R&D and infrastructure spending as a share of GDP. Energy use per head.
- Mean household income. Existing-home price to income. Gini after all taxes and transfers (CBO definition).
- GDP and job shares below the big groups (manufacturing, farming, construction, finance, health).
- Labor share with benefits and self-employment included.
- CBO labor force by year, population by year and age structure by year. Only end points were readable.
- Year-by-year Social Security cost and worker ratio, IMF numbers after 2027, and most of CBO's December 2026 tables.

**Known conflicts**

- CBO's 2026 fiscal-year GDP is $31.9 trillion. BEA quarters now average $32.3 trillion for the same months. Debt shares computed on new GDP will be about 1% lower than CBO's.
- Fox Business gives 4.4% for CBO's end-2027 fed funds rate. Fortune gives 4.5% by the middle of 2027. Both can be right.
- Fox gives a 10 year yield of 5.0% for 2026. The CSV treats all four Fox yields as year-end values, which two other reports support.
- CPI for October 2025 does not exist, so the 2025 average uses 11 months.
- CBO's 2025 figures in the forecast file for growth, inflation and unemployment are February 2026 projections. Use `us_2025.csv` for actual 2025.
