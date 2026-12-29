# How closely does it match real history?

Four periods of United States history are replayed with real policies, deficits, military budgets and shocks at
their real dates. Income, jobs, prices, investment and debt then come out of the model. This page puts them next
to the record. Each period runs 20 times with different maps, firms and luck.

    cargo run --release -p econ-sim --example replay -- csv 20 > RESULTS/replay.csv
    cargo run --release -p econ-sim --example experiments -- replay 20

![Scorecard](img/replay_scorecard.png)

*Left: do the simulated and the real number rise and fall in the same years? Right: how far apart are they?*

## The verdict

- **Good:** the start and depth of big crashes (1929, 2008, 2020), the fall of prices in the Depression, war
  debt, growth from 1948 to 1999, inflation after COVID.
- **Fair:** income in the Depression, public debt after 2008, household debt, investment.
- **Poor:** how long unemployment lasts, the recessions of 1975 and 1982, inflation in the 1970s, prices before
  1913, inequality and labor share.

In one sentence: it knows how slumps begin, and gets out of them too easily.

## Income

![Income](img/replay_income.png)

Growth over a century is close, partly because yearly productivity trends come from the record. The crash after
1929 is too shallow (down 20%, real 29%) and the war boom too weak. After 2000 simulated income grows 18%, against a
real 38%.

## Unemployment

![Unemployment](img/replay_unemployment.png)

The peaks are near the record: 25% in 1932 (real 25% in 1933) and 11% in 2009 (real 10% in 2010). But
the way down is too fast. By 1935 the simulated rate is 2%, when the real one was 20%. Part of that is a matter of
counting, since the record used here counts people in New Deal relief jobs as unemployed. That explains up to 7
points, not 18.

The model has no recession in 1975 or 1982. Real unemployment reached 9.7% in 1982, and here it stays below 4%.
The central bank's rate rises cool prices but hardly touch jobs.

## Inflation

![Inflation](img/replay_inflation.png)

| Years | Simulated, a year | Record |
|---|---|---|
| 1950 to 1964 | 1.6% | 1.8% |
| 1965 to 1972 | 2.3% | 3.8% |
| 1973 to 1982 | 5.4% | 8.8% |
| 1983 to 1999 | 3.0% | 3.3% |
| 2022 | 8.1% | 8.0% |

The rise and fall of the 1970s is there, at about 60% of its real size. The oil shocks of 1974 and 1980 pass through too
weakly. Prices from 1931 to 1933 and in 2022 are close.

## Public debt

![Public debt](img/replay_debt.png)

From 1929 to 1945 debt is within 8 points and moves with the record (+0.93). After 2000 it follows the shape but ends at 72% of
GDP where the real figure is 96%, mainly because the jump in 2020 is too small.

## What was fixed in the last round

| Weak point | Before | Now | What changed |
|---|---|---|---|
| Public debt 2000 to 2024 | 34 points off | 16 | Now compared with debt held by the public (34 to 21), then better behavior in 2008 |
| Household debt 2000 to 2024 | 29 | 12 | Milder, longer 2008 shock and slower rehiring |
| Price level 2000 to 2024 | 29 | 12 | Real bond-buying amounts, money growth tied to usual growth |
| Interest rate 1948 to 1999 | 4.1 | 2.3 | The central bank follows a rule that is weak before 1979 and strong after |
| Inflation 1973 to 1982 | 4.8% a year | 5.4% | The same rule. The record is 8.8% |
| Unemployment 1925 to 1945 | 9.0 | 8.3 | It takes time to find a job |
| Extra output per borrowed dollar | 0.27 | 0.53 | All of the above together. Studies find about 0.8 |

Three things got worse: income from 1948 to 1999 (15 to 20 index points), income inequality in the same period (5 to 7
points) and income after 2000 (7 to 9). In a slump, a borrowed dollar still adds only 0.69 where studies find about 1.4.

## How the constants were set

28 constants (how fast prices and wages move, how strongly fear affects spending, and so on) were first
searched by computer to fit the first three periods, plus one demand: an ordinary modern economy must keep
inflation near its target with about 5.5% unemployment. In the last round some were changed by hand while looking at all
four periods. So this is **not a clean test**. The sizes of the 2008 and COVID shocks were also set by hand, from
the notes in [research](research).

## All scores

Gap is the typical distance from the real value (root mean square). Index points are relative to the first year =
100. "Moves together" is the correlation of yearly changes, from -1 to 1. Middle of 20 runs, lowest and
highest in brackets.

**US 1870to 1913, before the Fed**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 17 index points (12 index points to 27 index points) | +0.06 (-0.08 to +0.09) |
| Unemployment | 5.0 points (4.3 points to 6.3 points) | +0.24 (+0.07 to +0.36) |
| Price level | 26 index points (22 index points to 30 index points) | +0.19 (+0.04 to +0.30) |
| Inflation | 4.6 points (4.1 points to 5.4 points) | +0.26 (+0.10 to +0.37) |
| Public debt to GDP | 5.3 points (3.4 points to 8.8 points) | +0.15 (+0.03 to +0.35) |

**US 1925 to 1945, Depression and war**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 22 index points (20 index points to 26 index points) | +0.58 (+0.51 to +0.69) |
| Unemployment | 8.3 points (7.7 points to 9.0 points) | +0.55 (+0.37 to +0.64) |
| Price level | 8 index points (4 index points to 19 index points) | +0.76 (+0.54 to +0.83) |
| Inflation | 3.0 points (2.6 points to 3.7 points) | +0.58 (+0.44 to +0.70) |
| Interest rate | 2.9 points (2.4 points to 3.6 points) | +0.23 (+0.14 to +0.29) |
| Investment to GDP | 5.5 points (4.2 points to 6.1 points) | +0.62 (+0.52 to +0.71) |
| Public debt to GDP | 7.9 points (5.2 points to 10.6 points) | +0.93 (+0.82 to +0.94) |

**US 1948 to 1999, postwar**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 20 index points (13 index points to 41 index points) | +0.42 (+0.13 to +0.52) |
| Unemployment | 2.6 points (2.4 points to 3.6 points) | +0.23 (-0.04 to +0.39) |
| Price level | 145 index points (114 index points to 214 index points) | +0.85 (+0.36 to +0.91) |
| Inflation | 2.8 points (2.7 points to 4.2 points) | +0.61 (+0.16 to +0.75) |
| Interest rate | 2.3 points (2.0 points to 3.7 points) | +0.31 (-0.05 to +0.51) |
| Investment to GDP | 2.1 points (1.9 points to 2.6 points) | +0.21 (-0.10 to +0.37) |
| Public debt to GDP | 8.8 points (7.8 points to 44.4 points) | +0.49 (+0.10 to +0.66) |
| Income inequality (Gini) | 0.07 (0.06 to 0.15) | +0.08 (-0.01 to +0.17) |
| Labor share of GDP | 5.6 points (4.5 points to 6.8 points) | +0.10 (-0.22 to +0.23) |

**US 2000 to 2024, 2008 and COVID**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 9 index points (4 index points to 16 index points) | +0.39 (+0.31 to +0.55) |
| Unemployment | 2.0 points (1.9 points to 2.6 points) | +0.76 (+0.51 to +0.83) |
| Price level | 12 index points (10 index points to 19 index points) | +0.69 (+0.50 to +0.72) |
| Inflation | 1.8 points (1.6 points to 2.4 points) | +0.64 (+0.47 to +0.71) |
| Interest rate | 3.9 points (3.6 points to 4.5 points) | +0.28 (+0.07 to +0.33) |
| Investment to GDP | 1.9 points (1.5 points to 3.2 points) | +0.37 (+0.04 to +0.67) |
| Public debt to GDP | 15.6 points (12.8 points to 18.5 points) | +0.52 (+0.20 to +0.62) |
| Household debt to GDP | 12.5 points (10.7 points to 13.5 points) | +0.60 (+0.53 to +0.68) |
| Income inequality (Gini) | 0.02 (0.01 to 0.07) | +0.05 (-0.20 to +0.16) |
| Labor share of GDP | 6.3 points (5.8 points to 7.9 points) | +0.22 (-0.06 to +0.86) |
