# America to 2060

What happens to the United States if the law stays as it is, and what could change that? The simulation starts with
the real numbers and rules of 2025: eight groups of states with their own housing markets and budgets, a power
system, Congress, people by age, health insurance, Social Security, tariffs and debt.

It ran about 6,000 times:

- 48 runs of **current law**, and 48 for each of **87 law changes** passed in 2027 and five kinds of AI
- **300 futures**, each with its own random productivity, AI speed, migration, climate damage and bad luck
- smaller sets for single assumptions, for answers to AI, and for reactor costs

This is a model, not a forecast. It shows what follows from its assumptions. [An interactive page](america.html) has every number
(download it and open it in a browser).

## What is likely

![What is likely](img/us_fans.png)

| | 2025 | 2055, middle | 2055, 9 of 10 futures |
|---|---|---|---|
| Income per person, 2025 = 100 | 100 | 141 | 104 to 189 |
| Real pay, 2025 = 100 | 100 | 127 | 101 to 157 |
| Public debt, share of GDP | 101% | 144% | 96% to 236% |
| Interest on it, share of GDP | 3.4% | 7.7% | 3.7% to 14.8% |
| Unemployment | 4.4% | 5.1% | 4.1% to 8.9% |
| Inflation | 2.0% | 2.5% | -0.5% to 4.4% |
| Real rent, 2025 = 100 | 100 | 113 | 94 to 134 |
| Share of income paid as wages | 59% | 54% | 43% to 60% |

- **Very likely:** people end up richer. In 97% of futures income per person in 2059 is above today's.
- **Likely:** debt keeps growing faster than the economy until about 2045. In 94% of futures it is above 100% of GDP in 2055. Interest
  doubles as a share of the economy and becomes one of the largest things the state pays for.
- **Likely:** at least one hard slump on the way. Unemployment passes 10% in some year in 72% of futures.
- **Likely:** Social Security's fund runs out around 2033. After that the model pays in full from other money.
- **Likely:** wages fall behind output. Pay grows less than income in 82% of futures. In 4% it is lower in 2055 than today.
- **Unlikely, but real:** a debt crisis, in 10% of futures and in none of 48 runs with ordinary luck and assumptions. A crisis means
  that the state defaults or cannot pay a tenth of its budget in some year.

## How that compares with official forecasts

![Debt](img/us_debt.png)

| | Year | Simulated | Budget Office |
|---|---|---|---|
| Public debt, share of GDP | 2036 | 138% | 120% |
| | 2055 | 145% | 172% |
| Interest, share of GDP | 2036 | 4.8% | 4.6% |
| | 2055 | 7.3% | 6.8% |
| Unemployment | 2036 | 5.4% | 4.2% |
| Inflation | 2036 | 1.8% | 2.3% (consumer prices) |

The simulated debt climbs faster at first and then levels off. Two reasons are likely. The model has slumps, which the
official baseline leaves out, and its inflation is low at first. Later, tax receipts rise faster than output. The
Budget Office line lies inside the band of futures the whole way. If the tax cuts are extended for good, an outside estimate (Gale and
Auerbach) has debt above 200%, which only the worst twentieth of these futures reaches.

Migration and aging come from official projections, and tax and spending rules are the same laws. So agreement is only a
weak test.

## Which laws matter

![Law changes](img/us_laws.png)

Only 27 of 87 changes move income by more than luck can explain. The big ones:

- **Building more** (homes, power, faster reviews, fewer licenses, at every level) adds 16% to income in the 2050s and takes 17
  points off the debt. No single law comes close. **Blocking more** costs 9%.
- **Doubling public research** adds 12%. Halving it costs 6%. This rests on studies that find high returns to
  research, and the model may stretch them too far.
- **People.** More immigration adds 2% to income per person and cuts debt by 36 points, because newcomers work and pay taxes, but
  rents rise 18%. Zero net migration does the reverse: 7% less income, 34 points more debt, 11% lower rent.
- **Taxes.** A 5 point rise in income tax cuts debt by 91 points and costs 3% of income. A 3 point cut ends in a debt crisis in 96%
  of runs. Taxing the rich more does about the same as the general rise, and lowers inequality most (5 Gini points).
- **Public health insurance with no new tax** ends in a debt crisis every time. That says something about the missing tax, not
  about public insurance.

![Growth against debt](img/us_law_map.png)

What does not show up is as telling. Tolls, digital dollars, police budgets, child tax credits and state minimum wages move income by
less than half a percent. They may still matter for people's lives, but not for the size of the economy.

### Rent

![Rent](img/us_rent.png)

Looser zoning lowers rents by 10% in the 2050s, and by 18% in California, where the rules are tightest. In the Midwest it does little (3%). Rent
control raises rents overall by 10% here, because landlords take homes off the market. Taxing land instead of buildings lowers them by 5%.

### Energy

Solar and wind win on price, so the clean share of power doubles under current law. Fast nuclear permits do little while a reactor costs $10,000 per
kilowatt. At $4,000 they lift nuclear from 16% to 20% of power. A carbon tax cuts deaths from power plant smoke by a third. States blocking clean
power raise them by a third.

## What AI could do

![AI futures](img/us_ai.png)

- If AI takes over **office work**, income per person is 47% higher in the 2050s than with a gradual AI, but average pay only 2%. With robots
  too, income is 68% higher and pay 3% lower.
- Pay stands still for about 15 years while the change happens, then grows again.
- The share of income paid as wages falls from 59% to 36% at the low point around 2045, and below 30% with robots.
- Unemployment climbs to 8% or 9% around 2038 and then falls back, as pay adjusts and new work appears. That recovery is the
  least certain part. Nobody knows how much new work there will be.
- Debt falls, because a richer country collects more tax.

### Why does pay not collapse?

An earlier version had pay rising 19% in the office case. That was too kind: it handed 40% of what the machines earned to workers without
saying so. Now the owners keep it all, unless you change "Gains kept by owners". Office workers who lose their jobs do move into manual
and skilled work, and that does press on pay. Three things work against it:

- **Demand moves with them.** A richer country buys more building, care, repair and food. If machines do only office work, the hands
  left over are the scarce part.
- **It takes time.** Pay for office workers falls 17% in the first 15 years, then recovers.
- **Taxes and shares** pass some of the owners' income on.

So a collapse needs robots as well. When machines also take manual work, and no new jobs appear, manual pay ends 35% lower and average pay 27%
lower after 30 years, while income more than triples. The [scenarios](scenarios.md) show all of these cases.

![What the state can do](img/us_ai_policy.png)

- **Basic income** (a tenth of GDP per person) breaks the budget in every run unless it is paid for. With a 12 point higher income tax and a 2%
  wealth tax it holds at every speed of AI, and it is the answer that holds inequality down most. It costs 2 to 6 points of income.
- **A 32 hour week with retraining** costs 15 to 28 points of income, because people work less.
- **AI rules** cost little: 1.5% of income for a pause on large models, 0.5% for European-style rules (too little to tell from luck). Dropping all rules adds 1% and
  raises the odds of a large accident by half. All of these sizes are guesses. No study has measured them.

## What we do not know matters more than what we choose

![Unknowns](img/us_assumptions.png)

The trend in productivity (from 0.6% to 1.8% a year) moves income by 38 points from end to end. How far AI can go moves it by 23. Both are larger than any law
tested. For the debt, migration matters most: 101 points between the low and the high case.

## How far to trust this

- Tax rises look too good and spending too weak, so conclusions about cutting debt are rosier than they should be.
- The model still recovers from slumps too easily (see [replays.md](replays.md)).
- 33 of 209 laws have a size that rests on a study or official figure. The rest are judgments, marked as such in the app.
- Who keeps what machines earn is an assumption, and it decides whether pay rises 3% or about 39%.
- Owners now lobby. The more of all income goes to them, the more they weaken taxes on wealth, compute and automation. How strong that is, is a guess.
- Default is a rule of thumb. Real crises start earlier or later, and look messier.
- A default writes off debt, so an average can hide a crisis. Read debt together with the crisis odds.
- **An artifact we fixed:** in an earlier run "Tax the rich" ended in a depression. The state ran a surplus for decades and let the cash pile up
  after its debt was gone. Now it sends spare money back once little debt is left, as Washington did in 2001.
