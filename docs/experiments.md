# Experiments

Three sets of "what if" questions. Every experiment compares runs with the same seed, so differences come from the
change and what follows from it. Tables show the middle of 20 seeds, with the lowest and highest in brackets.

    cargo run --release -p econ-sim --example experiments -- whatif 20
    cargo run --release -p econ-sim --example experiments -- models 20
    cargo run --release -p econ-sim --example experiments -- future 20
    cargo run --release -p econ-sim --example facts

How the replays compare with the record is in [replays.md](replays.md), America after 2025 in
[america.md](america.md), and invented worlds in [worlds.md](worlds.md).

## What if history had gone differently?

![What if history had gone differently](img/whatif.png)

- **Acting early in the Depression helped most.** New Deal measures from 1930 leave income 21% higher after five years, and
  peak unemployment 16 points lower. A modern central bank from 1929 adds 13%. By 1941 both gains
  are gone, because the economy recovers anyway.
- **No New Deal** costs 10% of income after two years and 20% after five. By 1941 the difference is gone in the middle, and
  some runs end 28% poorer.
- **Holding on to gold** costs 6% of income in 1941, with a wide range (25% lower to 8% higher). The version before had 19%. The sign fits
  the view that countries recovered once they left gold (see
  [research/great_depression.md](research/great_depression.md)).
- **A Fed in 1870 changes almost nothing.** Studies of that time do not find a clear gain or loss either
  ([research/before_the_fed.md](research/before_the_fed.md)).
- **No rescue in 2008** costs 3% of income after five years. Peak unemployment rises by only 1.1 points, which is probably
  too little.
- **Strict lending rules before 2008** cost about 4% of income over the first five years, and do not prevent the crash.
  The benefit may be missing because the crash is a fixed shock here.

**Do not trust** the lower debt after "No rescue" and "Austerity" (-53 and -58 points) as free money. The model
recovers from slumps too easily, so it makes cuts look cheap.

Income "at the end" means 1913, 1941, 1999 or 2024. Changes in unemployment, inflation and debt are in
percentage points.

| Period | Change | Income 2 years on | Income 5 years on | Income at the end | Peak unemployment, change | Mean inflation, change | Public debt at the end, change |
|---|---|---|---|---|---|---|---|
| gilded | Fed from 1870 | +0.1% (-0.0% to +0.2%) | +0.6% (-1.0% to +2.5%) | -0.7% (-6.7% to +6.4%) | +0.1% (-2.7% to +1.2%) | +0.0% (-0.1% to +0.1%) | +0.0% (+0.0% to +0.0%) |
| gilded | Modern rules and services | +4.1% (+2.1% to +6.3%) | +5.4% (+2.1% to +9.8%) | +13.9% (+5.3% to +25.7%) | +4.4% (+1.6% to +9.6%) | +1.1% (+0.6% to +1.7%) | +14.0% (+0.0% to +22.6%) |
| depression | No New Deal | -10.2% (-14.8% to -2.2%) | -19.7% (-33.5% to +7.6%) | +2.3% (-28.1% to +11.5%) | +1.6% (+0.0% to +10.9%) | -3.1% (-9.9% to -0.9%) | -15.8% (-25.4% to +37.1%) |
| depression | New Deal in 1930 | +12.0% (+7.6% to +18.3%) | +20.7% (+1.9% to +26.3%) | +0.3% (-6.8% to +7.3%) | -16.3% (-23.4% to -8.4%) | +2.9% (+1.0% to +4.0%) | +9.1% (+1.9% to +17.0%) |
| depression | 2008-style Fed in 1929 | +8.6% (+5.4% to +19.5%) | +13.1% (+0.9% to +21.2%) | -1.7% (-8.8% to +3.7%) | -11.5% (-18.5% to -5.4%) | +3.5% (+0.7% to +5.5%) | -6.9% (-16.4% to +4.3%) |
| depression | Never leave gold | -5.8% (-9.2% to +0.7%) | -3.1% (-28.2% to +11.7%) | -6.0% (-24.7% to +7.9%) | +0.0% (+0.0% to +8.9%) | -1.9% (-7.9% to -0.9%) | +4.5% (-4.9% to +49.6%) |
| postwar | No central bank | -0.8% (-1.5% to +0.3%) | +1.3% (-4.9% to +4.4%) | -2.3% (-30.8% to +3.7%) | +3.0% (-1.6% to +6.2%) | -2.3% (-3.0% to -2.0%) | +25.0% (+18.1% to +39.4%) |
| postwar | Keep gold after 1971 | +0.5% (-0.9% to +1.4%) | +1.4% (-2.1% to +4.5%) | +10.0% (-31.3% to +14.9%) | +0.5% (-0.7% to +4.5%) | -3.2% (-5.5% to -1.4%) | +21.1% (+5.0% to +60.4%) |
| postwar | No Volcker | +0.3% (-0.1% to +0.8%) | +0.3% (-2.0% to +2.0%) | +0.9% (-4.8% to +5.6%) | -1.6% (-4.6% to -0.1%) | +1.4% (+0.5% to +1.9%) | -8.9% (-13.4% to -2.2%) |
| recent | No rescue in 2008 | -1.7% (-2.2% to -1.2%) | -3.3% (-5.5% to -1.7%) | -0.7% (-5.6% to +3.8%) | +1.1% (+0.1% to +1.8%) | -1.7% (-2.0% to -1.3%) | -52.9% (-55.8% to -42.3%) |
| recent | Austerity from 2010 | -0.8% (-1.6% to -0.4%) | +0.7% (-4.5% to +4.1%) | +2.8% (-10.8% to +8.2%) | +0.0% (+0.0% to +0.0%) | -0.5% (-0.8% to -0.2%) | -58.3% (-60.9% to -31.3%) |
| recent | Strict lending rules | -4.2% (-5.0% to -3.2%) | -3.8% (-5.3% to -0.3%) | -0.8% (-4.5% to +6.5%) | +1.0% (-7.4% to +6.2%) | -0.2% (-0.4% to +0.1%) | +0.3% (-3.9% to +4.3%) |
| recent | No COVID checks | +1.4% (+0.8% to +1.7%) | +1.1% (-1.7% to +2.8%) | +1.1% (-1.7% to +2.8%) | -0.1% (-0.5% to -0.1%) | -1.8% (-1.9% to -1.3%) | +0.7% (-1.1% to +2.4%) |

## Nine economic models

![Nine economic models](img/models.png)

An invented modern world from 1970 to 2050, with one set of policies applied to every nation. Wars, revolts and panics now
happen in it too, so the ranges are wider than in a quiet world.

- **Laissez-faire ends 29% poorer**, with 13% unemployment, falling prices and 12 fewer years of life. Without a central
  bank, deposit insurance or public health, slumps last longer and people die younger.
- **State planning ends 35% poorer** but has the least unemployment.
- **Few rules adds 6% to income and costs 6 years of life.** Both follow directly from the assumed costs and benefits of
  rules. The range of the gain includes zero.
- **Nordic policies keep income level** with the least inequality, at 3 more points of unemployment.
- **No central bank and gold** lose 5% to 9% of income in the middle, but the ranges include zero. Gold raises
  unemployment by about 2 points.

These are the model's assumptions played out over 80 years. They are not evidence about real countries.
[research/economic_systems.md](research/economic_systems.md) compares them with real cases.

| Model | Income in 2050 against normal policy | Growth swings | Unemployment | Inflation | Gini | Life expectancy |
|---|---|---|---|---|---|---|
| Normal policy | +0.0% (+0.0% to +0.0%) | 4.5% (4.2% to 5.7%) | 7.8% (6.9% to 8.8%) | 2.2% (2.0% to 2.9%) | 0.48 (0.47 to 0.49) | 87 (84 to 87) |
| Laissez-faire | -28.9% (-37.1% to -12.5%) | 7.9% (6.8% to 11.2%) | 13.4% (11.7% to 15.6%) | -2.1% (-2.9% to -1.3%) | 0.53 (0.51 to 0.54) | 75 (72 to 75) |
| No central bank | -5.3% (-13.9% to +7.1%) | 4.8% (4.2% to 5.3%) | 9.3% (7.5% to 10.7%) | 2.8% (2.1% to 3.4%) | 0.46 (0.45 to 0.49) | 86 (83 to 87) |
| Gold standard | -9.2% (-17.8% to +10.0%) | 5.5% (5.0% to 6.4%) | 10.1% (8.5% to 12.0%) | 0.6% (-0.3% to 1.9%) | 0.47 (0.46 to 0.48) | 86 (80 to 87) |
| Few rules | +5.6% (-3.1% to +22.7%) | 4.5% (4.1% to 5.2%) | 7.9% (7.1% to 8.7%) | 2.2% (1.9% to 2.6%) | 0.52 (0.51 to 0.53) | 81 (79 to 82) |
| Nordic | +0.2% (-9.0% to +10.9%) | 4.1% (4.0% to 4.9%) | 10.8% (9.7% to 11.8%) | 2.2% (2.0% to 2.6%) | 0.41 (0.40 to 0.42) | 88 (84 to 89) |
| State planning | -34.9% (-40.7% to -28.1%) | 3.7% (3.4% to 4.7%) | 5.0% (4.6% to 5.3%) | 2.0% (1.8% to 2.1%) | 0.45 (0.44 to 0.45) | 84 (80 to 85) |
| Green push | -1.1% (-13.1% to +9.9%) | 4.5% (4.1% to 5.8%) | 7.9% (7.0% to 8.6%) | 2.3% (2.0% to 3.1%) | 0.48 (0.46 to 0.49) | 86 (83 to 87) |
| Space race | +5.4% (-0.0% to +13.1%) | 4.5% (3.9% to 6.1%) | 8.0% (7.4% to 8.8%) | 2.3% (2.0% to 3.0%) | 0.48 (0.46 to 0.49) | 86 (81 to 87) |

## Energy, space, implants and long life

![The future to 2100](img/future.png)

An invented world from 2025 to 2100.

- **Clean energy wins on price** in every case, so climate policy moves warming by at most 0.2 C. This leans on
  costs falling as they have so far.
- **If climate damage is severe, income in 2100 is about 9% lower**, with or without a green push.
- **A large space program** ends with 6% more income (the range includes zero) and halves launch costs. The gain comes from three assumed
  channels: more inventions, useful services from orbit, and ore from space.
- **Brain implants matter only if they raise output.** No study shows that in healthy people, so the default is zero. If
  they add 20%, public access more than doubles use and lifts the gain from 6% to 11%.
- **Slower aging** adds 2 years of life and no income.

| Case | Income against expected | Warming | Clean energy | Launch cost, $/kg | Implants | Gini | Life expectancy |
|---|---|---|---|---|---|---|---|
| As expected | +0.0% (+0.0% to +0.0%) | 1.8 C (1.8 C to 2.0 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 159) | 0.2% (0.2% to 0.2%) | 0.49 (0.48 to 0.51) | 87 (82 to 88) |
| Green push | -0.9% (-14.2% to +15.7%) | 1.7 C (1.7 C to 1.8 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 158) | 0.2% (0.2% to 0.2%) | 0.49 (0.46 to 0.51) | 87 (84 to 87) |
| No climate policy | -0.9% (-6.3% to +11.2%) | 1.9 C (1.8 C to 2.0 C) | 84.8% (84.8% to 84.8%) | 154 (152 to 158) | 0.2% (0.2% to 0.2%) | 0.49 (0.48 to 0.51) | 86 (73 to 88) |
| Harsh climate damage | -9.0% (-15.4% to +2.2%) | 1.9 C (1.8 C to 2.0 C) | 84.8% (84.8% to 84.8%) | 154 (152 to 161) | 0.2% (0.2% to 0.2%) | 0.49 (0.47 to 0.51) | 87 (74 to 88) |
| Harsh damage, green push | -7.7% (-18.1% to +6.6%) | 1.7 C (1.7 C to 1.8 C) | 84.9% (84.7% to 84.9%) | 154 (152 to 160) | 0.2% (0.2% to 0.2%) | 0.49 (0.48 to 0.51) | 87 (76 to 88) |
| Space race | +5.7% (-6.4% to +21.5%) | 1.8 C (1.8 C to 2.0 C) | 84.9% (84.9% to 84.9%) | 83 (83 to 86) | 0.2% (0.2% to 0.2%) | 0.49 (0.47 to 0.51) | 86 (85 to 88) |
| Implants raise output 20% | +5.7% (-2.6% to +14.6%) | 1.9 C (1.8 C to 2.0 C) | 84.9% (84.2% to 84.9%) | 154 (152 to 159) | 14.4% (14.2% to 14.5%) | 0.50 (0.49 to 0.51) | 87 (84 to 88) |
| Same, paid by the state | +10.8% (+5.1% to +23.6%) | 1.9 C (1.8 C to 2.0 C) | 84.9% (84.8% to 84.9%) | 154 (152 to 159) | 40.2% (40.1% to 40.2%) | 0.49 (0.48 to 0.51) | 86 (79 to 88) |
| Aging slowed by half | -0.4% (-8.1% to +8.4%) | 1.8 C (1.8 C to 2.0 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 159) | 0.2% (0.2% to 0.2%) | 0.50 (0.48 to 0.51) | 89 (88 to 90) |

## What a borrowed dollar does

Two years of extra spending, with output measured over three years.

```
Spend 2% of GDP, borrowed (estimate 0.8 per $)
  output per $ +0.45 (range -0.19 to +1.43), unemployment -0.45 points, inflation +0.49, rate +0.63
Same in a slump (estimate 1.4 per $)
  output per $ +0.56 (range +0.19 to +0.83), unemployment -0.81 points, inflation +0.47, rate +0.35
Checks of 2% of GDP, borrowed (estimate 0.4 to 0.8)
  output per $ +0.46 (range -0.21 to +2.02), unemployment -0.58 points, inflation +0.58, rate +0.65
Same in a slump
  output per $ +0.46 (range +0.09 to +0.77), unemployment -0.70 points, inflation +0.39, rate +0.31
Bond buying of 5% of GDP a year in a slump
  output per $ +0.08 (range -0.02 to +0.25), unemployment -0.27 points, inflation +0.21, rate +0.12
```

The middle of the studies is 0.8 in ordinary times and 1.4 in a slump. The model gives about 0.5 and 0.6, so spending is too
weak here, most of all in a slump. Each range is wide, because one seed can tip a bank over the edge.

## Which conclusions survive

![Which conclusions survive](img/sensitivity.png)

The model has many strengths that no study settles. This test moves 29 of them at once, each by up to 1.5 times up or down, in 64 different
mixes, and asks of each conclusion: does it still point the same way? Each mix runs in three worlds, with and without the change.
"Usual" is the result with the normal strengths.

| Conclusion | Usual | Holds in | Middle | Range of 90% | Depends most on |
|---|---:|---:|---:|---|---|
| Office AI raises income | +45.0% | 100% | +54.7% | +47.5% to +59.0% | How fast long joblessness makes people hard to hire (-0.39) |
| Office AI lowers office pay | -2.8% | 36% | +1.0% | -4.7% to +9.3% | nothing in particular |
| Office AI lowers labor's share of income | -21.5 pts | 100% | -20.8 pts | -21.6 pts to -19.5 pts | nothing in particular |
| Office AI widens the income gap | +8.7 pts | 100% | +7.2 pts | +6.3 pts to +8.8 pts | nothing in particular |
| Robots push manual pay below office AI alone | -0.1% | 89% | -2.9% | -9.4% to +0.8% | nothing in particular |
| A basic income lifts the poorest | +9.4% | 98% | +7.4% | +1.5% to +21.2% | nothing in particular |
| A wealth fund narrows the income gap | -4.9 pts | 100% | -4.1 pts | -4.9 pts to -2.8 pts | nothing in particular |
| Limits on campaign money make the fund work better | -0.2 pts | 94% | -0.5 pts | -1.1 pts to +0.2 pts | Power of owners over laws that cost them (-0.45) |
| Public borrowing raises output in the same three years | +0.64 | 98% | +0.32 | +0.10 to +0.62 | nothing in particular |
| A world war leaves people poorer 25 years on | -1.1% | 75% | -1.8% | -6.3% to +3.1% | nothing in particular |
| Closing all borders leaves people poorer | -2.9% | 84% | -4.5% | -14.0% to +1.8% | Productivity gained from trade (-0.71) |
| An arms race leaves people poorer | -1.6% | 95% | -4.4% | -9.6% to -0.2% | nothing in particular |
| Ten years of coups leave people poorer | -10.6% | 100% | -12.8% | -18.1% to -8.2% | nothing in particular |
| Colonies ruled as equals learn to read sooner | +0.6 pts | 70% | +0.5 pts | -1.1 pts to +2.2 pts | nothing in particular |
| Peace brings the steam engine sooner (in centuries) | -1.73 | 52% | -0.20 | -10.09 to +0.00 | Ideas that come from more people (-0.59) |

Read the last column as a hint. It names the guess that moves most in step with the result, and only where the link is not weak.

- **Safe within this model:** AI raises income, cuts labor's share and widens the income gap. A wealth fund narrows it. A
  basic income lifts the poorest. Repeated coups make people poor.
- **Likely, size unclear:** closed borders and arms races cost income. Public borrowing raises output, by anything from 0.10 to 0.62 per dollar.
- **Weak:** a world war leaves people poorer after 25 years in 3 of 4 mixes only.
- **Does not hold:** that office AI lowers office pay after 30 years. The sign depends on the mix.
- **Peace** brings steam sooner in 33 of 64 mixes, makes no difference in 29 and delays it in 2. In most of the 29 no
  steam engine came before the runs ended, with or without wars. How much more people means more ideas matters most.
- **Colonies ruled as equals** learn to read a little sooner than squeezed ones in 70% of mixes. The difference is half a point, so it is weak.

This tests the guesses only. A mechanism that is missing or wrong stays missing or wrong in all 64 mixes.

    cargo run --release -p econ-sim --example sensitivity -- 64 3 sens_america.csv america
