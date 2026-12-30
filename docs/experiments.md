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

- **Acting early in the Depression helped most.** New Deal measures from 1930 leave income 12% higher after two years, and
  peak unemployment 11 points lower. A modern central bank from 1929 does about the same. By 1941 both gains
  are gone, because the economy recovers anyway.
- **Holding on to gold is the costliest choice.** Income in 1941 is 19% lower and debt 24 points higher. This is in line
  with the view that countries recovered once they left gold (see
  [research/great_depression.md](research/great_depression.md)).
- **No New Deal** costs 9% of income after two years and about as much by 1941, though a few runs end better off.
- **A Fed in 1870 changes almost nothing.** Studies of that time do not find a clear gain or loss either
  ([research/before_the_fed.md](research/before_the_fed.md)).
- **No rescue in 2008** costs 3% of income after five years. Peak unemployment rises by only 0.8 points, which is probably
  too little.
- **Strict lending rules before 2008** cost about 4% of income over the first five years, and do not prevent the crash.
  The benefit may be missing because the crash is a fixed shock here.

**Do not trust** the lower debt after "No rescue" and "Austerity" (-54 and -58 points) as free money. The model
recovers from slumps too easily, so it makes cuts look cheap.

Income "at the end" means 1913, 1941, 1999 or 2024. Changes in unemployment, inflation and debt are in
percentage points.

| Period | Change | Income 2 years on | Income 5 years on | Income at the end | Peak unemployment, change | Mean inflation, change | Public debt at the end, change |
|---|---|---|---|---|---|---|---|
| gilded | Fed from 1870 | +0.0% (-0.1% to +0.3%) | +0.5% (-1.2% to +1.8%) | +0.8% (-5.3% to +5.8%) | -0.1% (-1.5% to +1.7%) | +0.0% (-0.1% to +0.1%) | +0.0% (+0.0% to +0.0%) |
| gilded | Modern rules and services | +3.6% (+1.6% to +5.5%) | +6.0% (+2.0% to +11.6%) | +13.0% (+6.5% to +24.7%) | +2.9% (-1.9% to +10.4%) | +1.2% (+0.8% to +2.0%) | +12.9% (+0.0% to +18.9%) |
| depression | No New Deal | -9.4% (-14.1% to +0.2%) | -2.5% (-19.3% to +7.1%) | -8.9% (-22.7% to +1.0%) | +0.0% (-2.2% to +12.0%) | -3.2% (-4.6% to -1.7%) | -15.2% (-22.9% to -6.1%) |
| depression | New Deal in 1930 | +12.0% (+7.8% to +15.6%) | +10.0% (-1.4% to +23.4%) | +0.6% (-5.5% to +8.1%) | -10.8% (-19.4% to -5.2%) | +3.3% (+0.7% to +4.1%) | +5.4% (+1.5% to +13.2%) |
| depression | 2008-style Fed in 1929 | +8.6% (+6.0% to +12.5%) | +10.5% (+1.9% to +18.5%) | +0.5% (-5.0% to +11.7%) | -10.4% (-19.3% to -4.3%) | +3.5% (+0.7% to +5.2%) | -7.4% (-22.8% to -1.8%) |
| depression | Never leave gold | -3.0% (-7.4% to +0.5%) | +0.9% (-8.7% to +5.4%) | -19.4% (-28.8% to -11.6%) | +0.5% (+0.0% to +20.2%) | -3.1% (-4.4% to -2.4%) | +23.7% (+13.7% to +38.1%) |
| postwar | No central bank | -0.5% (-2.0% to +0.6%) | +0.6% (-3.0% to +2.6%) | -2.2% (-15.6% to +4.8%) | +2.7% (-2.8% to +7.3%) | -2.3% (-3.6% to -1.8%) | +19.9% (+10.8% to +46.1%) |
| postwar | Keep gold after 1971 | +0.8% (-3.1% to +2.9%) | +2.2% (-2.3% to +5.8%) | +12.3% (-29.1% to +19.2%) | -0.2% (-6.3% to +3.4%) | -2.2% (-4.8% to -0.8%) | +10.1% (-1.5% to +55.9%) |
| postwar | No Volcker | +0.2% (-0.3% to +0.4%) | +0.2% (-1.3% to +1.4%) | +0.7% (-4.6% to +12.4%) | -0.3% (-1.6% to +0.0%) | +1.8% (+0.3% to +2.0%) | -10.3% (-11.9% to +16.6%) |
| recent | No rescue in 2008 | -1.7% (-2.1% to -1.3%) | -2.9% (-5.2% to -1.0%) | -0.0% (-7.7% to +4.6%) | +0.8% (+0.2% to +1.4%) | -1.5% (-1.6% to -1.2%) | -54.3% (-57.8% to -49.9%) |
| recent | Austerity from 2010 | -0.7% (-1.3% to -0.4%) | -0.1% (-2.9% to +3.3%) | +3.0% (-2.7% to +7.6%) | +0.0% (+0.0% to +0.4%) | -0.4% (-0.9% to -0.2%) | -57.7% (-61.4% to -47.3%) |
| recent | Strict lending rules | -4.2% (-5.2% to -2.9%) | -3.5% (-6.1% to -1.4%) | -0.6% (-3.5% to +4.5%) | +1.1% (-2.7% to +2.9%) | -0.2% (-0.4% to -0.0%) | +2.1% (-6.0% to +5.0%) |
| recent | No COVID checks | +1.5% (+0.4% to +1.8%) | +1.0% (-3.5% to +2.9%) | +1.0% (-3.5% to +2.9%) | -0.1% (-0.3% to -0.1%) | -1.5% (-1.7% to -0.7%) | +0.2% (-1.9% to +1.9%) |

## Nine economic models

![Nine economic models](img/models.png)

An invented modern world from 1970 to 2050, with one set of policies applied to every nation. Wars, revolts and panics now
happen in it too, so the ranges are wider than in a quiet world.

- **Laissez-faire ends 27% poorer**, with 12% unemployment, falling prices and 13 fewer years of life. Without a central
  bank, deposit insurance or public health, slumps last longer and people die younger.
- **State planning ends 38% poorer** but has the least unemployment.
- **Few rules adds 6% to income and costs 6 years of life.** Both follow directly from the assumed costs and benefits of
  rules.
- **Nordic policies keep income level** with the least inequality, at 2 more points of unemployment.
- **No central bank and gold** lose 6% to 11% of income in the middle, but the ranges include zero. Gold raises
  unemployment by about 2 points.

These are the model's assumptions played out over 80 years. They are not evidence about real countries.
[research/economic_systems.md](research/economic_systems.md) compares them with real cases.

| Model | Income in 2050 against normal policy | Growth swings | Unemployment | Inflation | Gini | Life expectancy |
|---|---|---|---|---|---|---|
| Normal policy | +0.0% (+0.0% to +0.0%) | 4.2% (3.7% to 4.6%) | 7.3% (6.5% to 7.5%) | 2.1% (1.6% to 2.5%) | 0.48 (0.48 to 0.49) | 87 (82 to 87) |
| Laissez-faire | -27.1% (-37.3% to -20.7%) | 7.9% (6.7% to 9.9%) | 12.0% (10.7% to 13.7%) | -2.1% (-2.9% to -1.4%) | 0.54 (0.53 to 0.55) | 74 (71 to 75) |
| No central bank | -6.1% (-18.2% to +4.9%) | 4.6% (4.1% to 5.4%) | 8.0% (6.9% to 9.4%) | 2.8% (2.0% to 4.1%) | 0.47 (0.46 to 0.49) | 86 (83 to 87) |
| Gold standard | -10.5% (-20.7% to +3.2%) | 5.2% (4.4% to 6.2%) | 9.0% (7.5% to 9.8%) | 0.6% (0.0% to 2.1%) | 0.48 (0.47 to 0.49) | 86 (82 to 87) |
| Few rules | +5.9% (-4.7% to +15.2%) | 4.3% (3.9% to 5.1%) | 7.3% (6.5% to 7.9%) | 2.0% (1.7% to 2.3%) | 0.52 (0.52 to 0.53) | 81 (75 to 81) |
| Nordic | -0.5% (-10.2% to +8.2%) | 4.0% (3.7% to 4.7%) | 9.2% (8.7% to 10.1%) | 1.9% (1.6% to 2.1%) | 0.42 (0.42 to 0.43) | 88 (83 to 88) |
| State planning | -38.4% (-41.5% to -29.4%) | 3.7% (3.5% to 4.6%) | 5.0% (4.5% to 5.2%) | 1.9% (1.7% to 2.0%) | 0.45 (0.44 to 0.45) | 83 (79 to 84) |
| Green push | +1.2% (-6.0% to +8.2%) | 4.4% (3.7% to 5.0%) | 7.4% (6.5% to 7.7%) | 2.2% (1.8% to 2.3%) | 0.48 (0.48 to 0.49) | 87 (82 to 87) |
| Space race | +6.5% (-2.7% to +13.6%) | 4.2% (3.8% to 5.6%) | 7.3% (6.6% to 7.8%) | 2.2% (1.9% to 2.7%) | 0.48 (0.48 to 0.49) | 87 (82 to 87) |

## Energy, space, implants and long life

![The future to 2100](img/future.png)

An invented world from 2025 to 2100.

- **Clean energy wins on price** in every case, so climate policy moves warming by at most 0.2 C. This leans on
  costs falling as they have so far.
- **If climate damage is severe, income in 2100 is about 9% lower**, with or without a green push.
- **A large space program** ends with 8% more income and halves launch costs. The gain comes from three assumed
  channels: more inventions, useful services from orbit, and ore from space.
- **Brain implants matter only if they raise output.** No study shows that in healthy people, so the default is zero. If
  they add 20%, public access more than doubles use and lifts the gain from 4% to 11%.
- **Slower aging** adds 2 years of life and no income.

| Case | Income against expected | Warming | Clean energy | Launch cost, $/kg | Implants | Gini | Life expectancy |
|---|---|---|---|---|---|---|---|
| As expected | +0.0% (+0.0% to +0.0%) | 1.8 C (1.8 C to 2.0 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 160) | 0.2% (0.2% to 0.2%) | 0.50 (0.47 to 0.52) | 87 (81 to 88) |
| Green push | -1.6% (-11.1% to +8.0%) | 1.8 C (1.7 C to 1.8 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 159) | 0.2% (0.2% to 0.2%) | 0.50 (0.48 to 0.51) | 86 (81 to 88) |
| No climate policy | -0.3% (-6.3% to +6.4%) | 1.9 C (1.8 C to 2.0 C) | 84.8% (84.8% to 84.8%) | 154 (152 to 159) | 0.2% (0.2% to 0.2%) | 0.50 (0.47 to 0.51) | 87 (81 to 88) |
| Harsh climate damage | -8.9% (-16.2% to -0.1%) | 1.9 C (1.8 C to 2.0 C) | 84.8% (84.8% to 84.8%) | 154 (152 to 159) | 0.2% (0.2% to 0.2%) | 0.50 (0.49 to 0.52) | 86 (84 to 88) |
| Harsh damage, green push | -7.8% (-14.3% to +4.5%) | 1.7 C (1.7 C to 1.8 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 159) | 0.2% (0.2% to 0.2%) | 0.50 (0.47 to 0.51) | 87 (79 to 88) |
| Space race | +8.2% (+2.3% to +20.9%) | 1.9 C (1.8 C to 2.0 C) | 84.9% (84.9% to 84.9%) | 84 (82 to 86) | 0.2% (0.2% to 0.2%) | 0.50 (0.49 to 0.51) | 87 (86 to 88) |
| Implants raise output 20% | +4.1% (-4.9% to +12.2%) | 1.8 C (1.8 C to 2.0 C) | 84.9% (79.6% to 84.9%) | 154 (152 to 160) | 14.5% (13.7% to 14.6%) | 0.50 (0.48 to 0.52) | 87 (85 to 88) |
| Same, paid by the state | +11.3% (+4.5% to +20.3%) | 1.9 C (1.8 C to 2.0 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 160) | 40.2% (40.2% to 40.2%) | 0.50 (0.48 to 0.51) | 87 (83 to 87) |
| Aging slowed by half | -1.4% (-5.1% to +7.2%) | 1.8 C (1.8 C to 2.0 C) | 84.9% (84.9% to 84.9%) | 154 (152 to 160) | 0.2% (0.2% to 0.2%) | 0.50 (0.48 to 0.52) | 89 (88 to 90) |

## What a borrowed dollar does

Two years of extra spending, with output measured over three years.

```
Spend 2% of GDP, borrowed (estimate 0.8 per $)
  output per $ +0.46 (range -0.19 to +1.53), unemployment -0.38 points, inflation +0.41, rate +0.64
Same in a slump (estimate 1.4 per $)
  output per $ +0.63 (range +0.18 to +1.00), unemployment -0.61 points, inflation +0.30, rate +0.43
Checks of 2% of GDP, borrowed (estimate 0.4 to 0.8)
  output per $ +0.21 (range -0.22 to +0.70), unemployment -0.38 points, inflation +0.40, rate +0.53
Same in a slump
  output per $ +0.55 (range +0.24 to +0.88), unemployment -0.52 points, inflation +0.23, rate +0.36
Bond buying of 5% of GDP a year in a slump
  output per $ +0.11 (range +0.02 to +0.17), unemployment -0.37 points, inflation +0.29, rate +0.21
```

The middle of the studies is 0.8 in ordinary times and 1.4 in a slump. The model gives about 0.5 and 0.6, so spending is too
weak here, most of all in a slump. Each range is wide, because one seed can tip a bank over the edge.
