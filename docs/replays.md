# How closely does it match real history?

Four periods of United States history are replayed with real policies, deficits, military budgets and shocks at
their real dates. Income, jobs, prices, investment and debt then come out of the model. This page puts them next
to the record. Each period runs 20 times with different maps, firms and luck. Four periods of other countries follow as a [fair test](#a-fair-test-other-countries).

    cargo run --release -p econ-sim --example replay -- csv 20 > RESULTS/replay.csv
    cargo run --release -p econ-sim --example replay -- csv 20 abroad > RESULTS/abroad.csv
    cargo run --release -p econ-sim --example experiments -- replay 20

![Scorecard](img/replay_scorecard.png)

*Left: do the simulated and the real number rise and fall in the same years? Right: how far apart are they?*

## The verdict

- **Good:** the start of big crashes (1929, 1982, 2008, 2020), the fall of prices in the Depression, war
  debt, growth from 1948 to 1999.
- **Fair:** how long the Depression lasts, income in it, public debt after 2008, household debt, investment, inflation after COVID.
- **Poor:** the recession of 1975, inflation in the 1970s, prices before 1913, inequality and labor share, the effect of public spending.
- **Abroad:** it works for Britain and Germany between the wars, and fails for Japan and Russia.

In one sentence: slumps now last longer than they did, but still not long enough.

## Income

![Income](img/replay_income.png)

Growth over a century is close, partly because yearly productivity trends come from the record. The crash after
1929 is too shallow (down 22%, real 29%) and the war boom too weak. After 2000 simulated income grows 18%, against a
real 38%.

## Unemployment

![Unemployment](img/replay_unemployment.png)

The Depression peaks at 30% in 1932 (real 25% in 1933) and 2009 at 13% (real 10% in 2010), so both peaks are now somewhat too high. The way
down is slower than before and still too fast:

| Year | Earlier version | Now | Record |
|---|---|---|---|
| 1934 | 7% | 19% | 22% |
| 1935 | 2% | 10% | 20% |
| 1936 | 2% | 5% | 17% |
| 1982 | 3% | 9% | 10% |

Part of the gap in the 1930s is a matter of counting, since the record used here counts people in New Deal relief jobs as unemployed. That explains
up to 7 points.

The recession of 1982 is there now, because high interest rates make households and firms cautious. The one of 1975 is
still missing: unemployment stays at 4%, when it was really 8.5%.

## Inflation

![Inflation](img/replay_inflation.png)

| Years | Simulated, a year | Record |
|---|---|---|
| 1950 to 1964 | 1.7% | 1.8% |
| 1965 to 1972 | 2.5% | 3.8% |
| 1973 to 1980 | 6.0% (5.0% before) | 8.9% |
| 1983 to 1999 | 2.6% | 3.3% |
| 2022 | 9.1% | 8.0% |

The two oil shocks show up as two peaks now, in 1974 and 1979, at 6.9% and 8.1%. The real ones were 11.1% and 13.5%. So the 1970s still have only about two thirds
of their real inflation. Raising the central bank's aim, the money it may print, how firmly people expect that aim, or the pass-through of energy
did not close the gap without hurting other periods.

## Public debt

![Public debt](img/replay_debt.png)

From 1929 to 1945 debt is within 9 points and moves with the record (+0.91). After 2000 it follows the shape but ends at 72% of
GDP where the real figure is 96%, mainly because the jump in 2020 is too small.

## A fair test: other countries

![Other countries](img/replay_abroad.png)

The strengths in the model were fitted to the United States. These four countries got their own policies, deficits and shocks from the record, and
nothing was adjusted after looking at the results. The size of their shocks is a judgment made beforehand. So this shows how far the model can be trusted outside its home.

| | Income moves together | Unemployment moves together | Typical gap in unemployment |
|---|---|---|---|
| Britain 1920 to 1938 | +0.61 | +0.69 | 4 points |
| Germany 1925 to 1938 | +0.71 | +0.80 | 9 points |
| Japan 1985 to 2019 | +0.18 | +0.29 | 4 points |
| Russia 1989 to 2008 | -0.07 | -0.01 | 9 points |

- **Britain** is about as good as the United States. The slump of 1931 and the end of the 1930s fit. The price collapse of 1921 and 1922 is missing.
- **Germany** falls and recovers in the right years. Real unemployment was already 10% before the crash, and here it is 3%.
- **Japan** fails. The boom of the 1980s is missing, both banking crises hit jobs far too hard (15%, real 5%), and prices
  rise where they really stood still. Japanese firms kept people on and cut pay instead, and the model has no such habit.
- **Russia** fails completely. Output drops by 42% within two years and is back after eight. Really it fell for nine years, because
  the old links between firms were gone and the new ones took a decade. Prices rose more than eight times in 1993 alone, and here by 16%. The model
  has no way to show a whole economic order falling apart.

German unemployment is only on record here from 1929 to 1933, and no German prices were found. British and Japanese deficits were
worked out from debt and growth. The sources are in each row of `data/gb_1920.csv`, `de_1925.csv`, `jp_1985.csv` and `ru_1989.csv`.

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

Three things got worse then: income from 1948 to 1999 (15 to 20 index points), income inequality in the same period (5 to 7
points) and income after 2000 (7 to 9).

## What changed in the slump round

Households save when credit is dear, jobs look unsafe or a banking crisis is fresh. Firms remember bank crises too. People out of work for long
become hard to hire. Energy costs pass into other prices at once.

| | Before | Now |
|---|---|---|
| Unemployment 1925 to 1945, gap | 8.2 points | 7.3 |
| Unemployment 2000 to 2024, gap | 2.1 | 1.8 |
| Unemployment 1870 to 1913, gap | 5.0 | 5.4 |
| Income 2000 to 2024, gap | 9 index points | 7 |
| Interest rate 1948 to 1999, gap | 2.3 points | 3.1 |
| Inflation 2000 to 2024, gap | 1.9 | 2.2 |
| Extra output per borrowed dollar in a slump | 0.63 | 0.56 |

The last row is the main failure. Studies find about 1.4, and nothing tried here moved it reliably.

Wars, faith and chance from the invented worlds are switched off in replays.

## How the constants were set

The constants (how fast prices and wages move, how strongly fear affects spending, and so on) were first
searched by computer to fit the first three periods, plus one demand: an ordinary modern economy must keep
inflation near its target with about 5.5% unemployment. Later some were changed by hand while looking at all
four periods, and in the slump round 17 were searched again on all four, with a few then set by hand. So the American replays are **not a clean test**. The other countries are. The sizes of the 2008 and COVID shocks were also set by hand, from
the notes in [research](research).

## All scores

Gap is the typical distance from the real value (root mean square). Index points are relative to the first year =
100. "Moves together" is the correlation of yearly changes, from -1 to 1. Middle of 20 runs, lowest and
highest in brackets.

**US 1870 to 1913, before the Fed**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 16 index points (10 index points to 26 index points) | +0.01 (-0.18 to +0.16) |
| Unemployment | 5.4 points (4.9 points to 6.4 points) | +0.18 (+0.05 to +0.31) |
| Price level | 26 index points (20 index points to 29 index points) | +0.18 (+0.05 to +0.26) |
| Inflation | 4.8 points (4.2 points to 5.2 points) | +0.28 (+0.17 to +0.32) |
| Public debt to GDP | 5.0 points (3.3 points to 8.0 points) | +0.13 (-0.01 to +0.28) |

**US 1925 to 1945, Depression and war**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 21 index points (19 index points to 28 index points) | +0.61 (+0.38 to +0.78) |
| Unemployment | 7.3 points (5.8 points to 10.4 points) | +0.68 (+0.42 to +0.77) |
| Price level | 10 index points (4 index points to 22 index points) | +0.79 (+0.69 to +0.87) |
| Inflation | 3.2 points (2.6 points to 4.1 points) | +0.59 (+0.34 to +0.73) |
| Interest rate | 3.2 points (2.4 points to 3.5 points) | +0.20 (+0.14 to +0.27) |
| Investment to GDP | 5.6 points (3.7 points to 8.5 points) | +0.67 (+0.34 to +0.75) |
| Public debt to GDP | 9.2 points (5.4 points to 14.0 points) | +0.91 (+0.80 to +0.98) |

**US 1948 to 1999, postwar**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 19 index points (13 index points to 64 index points) | +0.55 (+0.49 to +0.66) |
| Unemployment | 2.5 points (2.2 points to 3.9 points) | +0.32 (+0.18 to +0.46) |
| Price level | 154 index points (136 index points to 206 index points) | +0.69 (+0.44 to +0.75) |
| Inflation | 2.9 points (2.7 points to 3.5 points) | +0.61 (+0.46 to +0.67) |
| Interest rate | 3.1 points (2.8 points to 3.9 points) | +0.43 (+0.32 to +0.57) |
| Investment to GDP | 1.9 points (1.5 points to 2.2 points) | +0.31 (+0.05 to +0.45) |
| Public debt to GDP | 8.6 points (6.4 points to 27.8 points) | +0.58 (+0.26 to +0.74) |
| Income inequality (Gini) | 0.07 (0.06 to 0.15) | +0.13 (-0.12 to +0.32) |
| Labor share of GDP | 4.9 points (3.8 points to 5.3 points) | +0.26 (+0.13 to +0.37) |

**US 2000 to 2024, 2008 and COVID**

| Series | Gap | Moves together |
|---|---|---|
| Real GDP per person | 7 index points (4 index points to 10 index points) | +0.37 (+0.24 to +0.50) |
| Unemployment | 1.8 points (1.6 points to 3.0 points) | +0.81 (+0.70 to +0.88) |
| Price level | 14 index points (11 index points to 25 index points) | +0.68 (+0.54 to +0.72) |
| Inflation | 2.2 points (1.8 points to 2.6 points) | +0.66 (+0.50 to +0.77) |
| Interest rate | 4.2 points (3.8 points to 4.7 points) | +0.18 (-0.08 to +0.35) |
| Investment to GDP | 2.0 points (1.6 points to 2.7 points) | +0.35 (+0.00 to +0.56) |
| Public debt to GDP | 15.9 points (12.3 points to 19.8 points) | +0.52 (+0.35 to +0.60) |
| Household debt to GDP | 12.3 points (9.5 points to 15.4 points) | +0.59 (+0.51 to +0.67) |
| Income inequality (Gini) | 0.02 (0.01 to 0.07) | +0.00 (-0.17 to +0.13) |
| Labor share of GDP | 6.1 points (5.5 points to 7.9 points) | +0.08 (-0.23 to +0.42) |
