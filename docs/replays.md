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
1929 is too shallow (down 19%, real 29%) and the war boom too weak. After 2000 simulated income grows 17%, against a
real 38%.

## Unemployment

![Unemployment](img/replay_unemployment.png)

The peaks are near the record: 25% in 1932 (real 25% in 1933) and 12% in 2009 (real 10% in 2010). But
the way down is too fast. By 1935 the simulated rate is 2%, when the real one was 20%. Part of that is a matter of
counting, since the record used here counts people in New Deal relief jobs as unemployed. That explains up to 7
points, not 18.

The model has no recession in 1975 or 1982. Real unemployment reached 9.7% in 1982, and here it stays below 4%.
The central bank's rate rises cool prices but hardly touch jobs.

## Inflation

![Inflation](img/replay_inflation.png)

| Years | Simulated, a year | Record |
|---|---|---|
| 1950 to 1964 | 1.7% | 1.8% |
| 1965 to 1972 | 2.3% | 3.8% |
| 1973 to 1982 | 5.4% | 8.8% |
| 1983 to 1999 | 3.0% | 3.3% |
| 2022 | 7.9% | 8.0% |

The rise and fall of the 1970s is there, at about 60% of its real size. The oil shocks of 1974 and 1980 pass through too
weakly. Prices from 1931 to 1933 and in 2022 are close.

## Public debt

![Public debt](img/replay_debt.png)

From 1929 to 1945 debt is within 8 points and moves with the record (+0.93). After 2000 it follows the shape but ends at 71% of
GDP where the real figure is 96%, mainly because the jump in 2020 is too small.

## What was fixed in version 1

| Weak point | Before | Now | What changed |
|---|---|---|---|
| Public debt 2000 to 2024 | 34 points off | 16 | Now compared with debt held by the public (34 to 21), then better behavior in 2008 |
| Household debt 2000 to 2024 | 29 | 12 | Milder, longer 2008 shock and slower rehiring |
| Price level 2000 to 2024 | 29 | 14 | Real bond-buying amounts, money growth tied to usual growth |
| Interest rate 1948 to 1999 | 4.1 | 2.3 | The central bank follows a rule that is weak before 1979 and strong after |
| Inflation 1973 to 1982 | 4.8% a year | 5.4% | The same rule. The record is 8.8% |
| Unemployment 1925 to 1945 | 9.0 | 8.2 | It takes time to find a job |
| Extra output per borrowed dollar | 0.27 | 0.46 | All of the above together. Studies find about 0.8 |

Three things got worse: income from 1948 to 1999 (15 to 20 index points), income inequality in the same period (5 to 7
points) and income after 2000 (7 to 9).

The speed work since then moved scores a little in both directions, because small rounding differences
lead to other firms failing. Wars, faith and chance from the invented worlds are switched off in replays. In a slump, a borrowed dollar still adds only 0.63 where studies find about 1.4.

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

**US 1870 to 1913, before the Fed**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 16 index points (11 index points to 23 index points) | +0.00 (-0.09 to +0.14) |
| Unemployment | 5.0 points (4.5 points to 5.6 points) | +0.19 (+0.03 to +0.33) |
| Price level | 26 index points (22 index points to 30 index points) | +0.21 (+0.06 to +0.30) |
| Inflation | 4.6 points (3.8 points to 5.2 points) | +0.29 (+0.18 to +0.36) |
| Public debt to GDP | 5.4 points (3.6 points to 8.6 points) | +0.16 (+0.01 to +0.29) |

**US 1925 to 1945, Depression and war**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 22 index points (20 index points to 28 index points) | +0.59 (+0.47 to +0.74) |
| Unemployment | 8.2 points (7.5 points to 9.7 points) | +0.56 (+0.24 to +0.65) |
| Price level | 9 index points (5 index points to 19 index points) | +0.75 (+0.52 to +0.84) |
| Inflation | 3.1 points (2.6 points to 3.9 points) | +0.61 (+0.34 to +0.71) |
| Interest rate | 2.8 points (2.5 points to 3.2 points) | +0.25 (+0.02 to +0.32) |
| Investment to GDP | 5.2 points (4.2 points to 6.1 points) | +0.63 (+0.51 to +0.71) |
| Public debt to GDP | 8.2 points (5.4 points to 11.4 points) | +0.93 (+0.83 to +0.96) |

**US 1948 to 1999, postwar**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 20 index points (12 index points to 41 index points) | +0.43 (+0.27 to +0.57) |
| Unemployment | 2.7 points (2.4 points to 4.1 points) | +0.25 (-0.22 to +0.36) |
| Price level | 142 index points (119 index points to 216 index points) | +0.86 (+0.41 to +0.91) |
| Inflation | 2.8 points (2.5 points to 4.3 points) | +0.65 (-0.04 to +0.76) |
| Interest rate | 2.3 points (2.1 points to 3.4 points) | +0.33 (-0.16 to +0.52) |
| Investment to GDP | 2.2 points (1.7 points to 2.7 points) | +0.15 (-0.15 to +0.42) |
| Public debt to GDP | 9.4 points (7.5 points to 48.0 points) | +0.50 (+0.11 to +0.64) |
| Income inequality (Gini) | 0.07 (0.07 to 0.15) | +0.11 (-0.13 to +0.20) |
| Labor share of GDP | 5.5 points (4.2 points to 6.6 points) | +0.11 (-0.09 to +0.20) |

**US 2000 to 2024, 2008 and COVID**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 9 index points (6 index points to 19 index points) | +0.36 (+0.28 to +0.54) |
| Unemployment | 2.1 points (1.9 points to 2.5 points) | +0.74 (+0.65 to +0.81) |
| Price level | 14 index points (11 index points to 17 index points) | +0.69 (+0.53 to +0.72) |
| Inflation | 1.9 points (1.5 points to 2.2 points) | +0.63 (+0.53 to +0.73) |
| Interest rate | 4.0 points (3.6 points to 4.5 points) | +0.24 (+0.07 to +0.47) |
| Investment to GDP | 1.8 points (1.6 points to 3.1 points) | +0.46 (+0.08 to +0.66) |
| Public debt to GDP | 15.6 points (12.0 points to 19.2 points) | +0.52 (+0.28 to +0.65) |
| Household debt to GDP | 12.4 points (10.9 points to 14.7 points) | +0.58 (+0.51 to +0.63) |
| Income inequality (Gini) | 0.02 (0.01 to 0.07) | +0.04 (-0.08 to +0.21) |
| Labor share of GDP | 6.3 points (6.0 points to 7.5 points) | +0.14 (-0.35 to +0.68) |
