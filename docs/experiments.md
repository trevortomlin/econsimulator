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

- **Acting early in the Depression helped most.** New Deal measures from 1930 leave income 13% higher after two years, and
  peak unemployment 11 points lower. A modern central bank from 1929 does about the same. By 1941 both gains
  are gone, because the economy recovers anyway.
- **Holding on to gold is the costliest choice.** Income in 1941 is 18% lower and debt 22 points higher. This is in line
  with the view that countries recovered once they left gold (see
  [research/great_depression.md](research/great_depression.md)).
- **No New Deal** costs 9% of income after two years and about as much by 1941, though a few runs end better off.
- **A Fed in 1870 changes almost nothing.** Studies of that time do not find a clear gain or loss either
  ([research/before_the_fed.md](research/before_the_fed.md)).
- **No rescue in 2008** costs 3% of income after five years. Peak unemployment rises by only 0.7 points, which is probably
  too little.
- **Strict lending rules before 2008** cost about 4% of income over the first five years, and do not prevent the crash.
  The benefit may be missing because the crash is a fixed shock here.

**Do not trust** the lower debt after "No rescue" and "Austerity" (-55 and -59 points) as free money. The model
recovers from slumps too easily, so it makes cuts look cheap.

Income "at the end" means 1913, 1941, 1999 or 2024. Changes in unemployment, inflation and debt are in
percentage points.

| Period | Change | Income 2 years on | Income 5 years on | Income at the end | Peak unemployment, change | Mean inflation, change | Public debt at the end, change |
|---|---|---|---|---|---|---|---|
| gilded | Fed from 1870 | +0.0% (-0.5% to +0.2%) | +0.5% (-0.3% to +3.0%) | +0.5% (-3.9% to +9.1%) | -0.1% (-1.4% to +0.9%) | -0.0% (-0.1% to +0.2%) | +0.0% (+0.0% to +0.0%) |
| gilded | Modern rules and services | +3.1% (+1.4% to +5.3%) | +6.1% (+4.9% to +12.0%) | +13.8% (+6.5% to +23.5%) | +3.0% (-0.1% to +6.0%) | +1.2% (+0.8% to +1.9%) | +11.8% (+0.0% to +18.5%) |
| depression | No New Deal | -8.8% (-12.6% to -1.8%) | -4.5% (-18.2% to +6.6%) | -9.5% (-19.7% to +3.4%) | +0.0% (+0.0% to +8.5%) | -3.4% (-4.8% to -1.9%) | -14.1% (-21.7% to -4.6%) |
| depression | New Deal in 1930 | +12.6% (+8.0% to +16.2%) | +9.1% (-0.1% to +21.9%) | +1.4% (-6.0% to +8.6%) | -11.0% (-16.9% to -6.3%) | +2.9% (+0.9% to +4.2%) | +7.2% (+0.1% to +13.4%) |
| depression | 2008-style Fed in 1929 | +9.4% (+2.6% to +12.8%) | +11.2% (+0.1% to +18.5%) | +0.7% (-3.5% to +8.9%) | -11.4% (-17.2% to -6.2%) | +3.6% (+0.9% to +5.3%) | -8.0% (-17.1% to +3.1%) |
| depression | Never leave gold | -3.0% (-5.8% to +0.2%) | +2.8% (-7.9% to +6.2%) | -17.7% (-30.0% to -7.6%) | +0.2% (+0.0% to +14.1%) | -3.1% (-3.8% to -1.5%) | +21.8% (+6.1% to +41.6%) |
| postwar | No central bank | -0.5% (-1.7% to +0.5%) | +0.7% (-4.3% to +3.6%) | -0.9% (-22.1% to +3.8%) | +3.6% (-1.4% to +8.0%) | -2.3% (-3.4% to -1.9%) | +19.7% (+15.4% to +45.4%) |
| postwar | Keep gold after 1971 | +0.9% (-1.4% to +2.4%) | +1.7% (-0.8% to +5.4%) | +12.7% (-19.5% to +19.0%) | -0.3% (-9.5% to +3.1%) | -2.1% (-4.2% to -0.8%) | +7.7% (-0.9% to +44.3%) |
| postwar | No Volcker | +0.1% (-0.4% to +1.2%) | -0.1% (-2.2% to +1.2%) | -0.3% (-4.6% to +3.0%) | -0.5% (-3.1% to +0.0%) | +1.8% (+0.7% to +2.1%) | -10.4% (-13.2% to +10.8%) |
| recent | No rescue in 2008 | -1.6% (-2.2% to -1.3%) | -3.1% (-5.4% to -0.9%) | -0.4% (-10.6% to +5.3%) | +0.7% (-0.1% to +1.3%) | -1.4% (-1.6% to -0.8%) | -55.0% (-58.0% to -48.6%) |
| recent | Austerity from 2010 | -0.5% (-1.1% to -0.1%) | -0.3% (-2.8% to +3.0%) | +2.1% (-2.0% to +4.8%) | +0.0% (-4.0% to +5.9%) | -0.4% (-1.2% to -0.3%) | -59.2% (-61.0% to -43.5%) |
| recent | Strict lending rules | -4.5% (-5.5% to -3.2%) | -3.9% (-5.9% to -2.4%) | -1.5% (-5.0% to +7.8%) | +1.6% (-1.6% to +4.1%) | -0.2% (-0.4% to +0.0%) | +2.1% (-4.9% to +4.6%) |
| recent | No COVID checks | +1.4% (-0.4% to +1.7%) | +1.2% (-1.3% to +4.5%) | +1.2% (-1.3% to +4.5%) | -0.2% (-0.7% to -0.1%) | -1.5% (-2.4% to -0.9%) | -0.4% (-4.6% to +1.2%) |

## Nine economic models

![Nine economic models](img/models.png)

An invented modern world from 1970 to 2050, with one set of policies applied to every nation.

- **Laissez-faire ends 20% poorer**, with 12.5% unemployment, falling prices and 13 fewer years of life. Without a central
  bank, deposit insurance or public health, slumps last longer and people die younger.
- **State planning ends 33% poorer** but has the least unemployment.
- **Few rules adds 6% to income and costs 6 years of life.** Both follow directly from the assumed costs and benefits of
  rules.
- **Nordic policies keep income level** with the least inequality, at 2 more points of unemployment.
- **No central bank and gold** lose 3% to 5% of income in the middle, but the ranges include zero. Gold raises
  unemployment by about 3 points.

These are the model's assumptions played out over 80 years. They are not evidence about real countries.
[research/economic_systems.md](research/economic_systems.md) compares them with real cases.

| Model | Income in 2050 against normal policy | Growth swings | Unemployment | Inflation | Gini | Life expectancy |
|---|---|---|---|---|---|---|
| Normal policy | +0.0% (+0.0% to +0.0%) | 3.9% (3.6% to 4.9%) | 6.9% (6.4% to 7.6%) | 1.9% (1.8% to 2.2%) | 0.49 (0.48 to 0.50) | 87 (85 to 87) |
| Laissez-faire | -19.6% (-30.2% to -13.7%) | 5.9% (5.4% to 7.1%) | 12.5% (10.9% to 13.8%) | -1.7% (-2.6% to -1.1%) | 0.54 (0.52 to 0.55) | 74 (73 to 75) |
| No central bank | -4.9% (-9.8% to +1.7%) | 3.9% (3.5% to 4.5%) | 7.8% (6.7% to 9.1%) | 2.6% (2.1% to 3.3%) | 0.47 (0.46 to 0.49) | 86 (83 to 87) |
| Gold standard | -2.8% (-8.3% to +9.4%) | 4.4% (4.0% to 4.9%) | 9.6% (8.1% to 10.9%) | 0.6% (0.0% to 1.0%) | 0.48 (0.47 to 0.49) | 87 (85 to 87) |
| Few rules | +6.0% (+1.3% to +13.6%) | 4.1% (3.5% to 4.5%) | 7.2% (6.4% to 7.6%) | 1.9% (1.3% to 2.2%) | 0.53 (0.52 to 0.54) | 81 (80 to 81) |
| Nordic | +1.6% (-4.0% to +8.4%) | 3.8% (3.5% to 4.1%) | 9.2% (8.6% to 9.8%) | 1.8% (1.7% to 2.0%) | 0.43 (0.42 to 0.44) | 88 (88 to 88) |
| State planning | -33.0% (-37.4% to -27.3%) | 3.8% (3.4% to 4.7%) | 4.6% (4.4% to 4.9%) | 1.8% (1.7% to 1.9%) | 0.45 (0.44 to 0.45) | 83 (81 to 85) |
| Green push | +1.6% (-6.6% to +9.2%) | 4.0% (3.6% to 4.4%) | 7.1% (6.1% to 7.9%) | 1.9% (1.8% to 2.2%) | 0.49 (0.48 to 0.50) | 87 (83 to 87) |
| Space race | +5.7% (-0.6% to +13.9%) | 4.0% (3.6% to 5.0%) | 7.0% (6.1% to 7.8%) | 2.0% (1.8% to 2.2%) | 0.48 (0.48 to 0.50) | 86 (84 to 87) |

## Energy, space, implants and long life

![The future to 2100](img/future.png)

An invented world from 2025 to 2100.

- **Clean energy wins on price** in every case, so climate policy moves warming by only 0.1 to 0.2 C. This leans on
  costs falling as they have so far.
- **If climate damage is severe, income in 2100 is about 8% lower**, with or without a green push.
- **A large space program** ends with 8% more income and halves launch costs. The gain comes from three assumed
  channels: more inventions, useful services from orbit, and ore from space.
- **Brain implants matter only if they raise output.** No study shows that in healthy people, so the default is zero. If
  they add 20%, public access more than doubles use and lifts the gain from 5% to 12%.
- **Slower aging** adds 2 years of life and no income.

| Case | Income against expected | Warming | Clean energy | Launch cost, $/kg | Implants | Gini | Life expectancy |
|---|---|---|---|---|---|---|---|
| As expected | +0.0% (+0.0% to +0.0%) | 1.8 C (1.7 C to 1.9 C) | 84.9% (84.9% to 84.9%) | 155 (152 to 160) | 0.2% (0.2% to 0.2%) | 0.46 (0.45 to 0.47) | 87 (86 to 88) |
| Green push | +0.2% (-5.3% to +6.5%) | 1.7 C (1.7 C to 1.8 C) | 84.9% (84.9% to 84.9%) | 155 (152 to 161) | 0.2% (0.2% to 0.2%) | 0.46 (0.45 to 0.47) | 87 (85 to 88) |
| No climate policy | -1.1% (-8.7% to +5.4%) | 1.9 C (1.8 C to 2.0 C) | 84.8% (84.8% to 84.8%) | 155 (152 to 159) | 0.2% (0.2% to 0.2%) | 0.45 (0.44 to 0.47) | 87 (86 to 88) |
| Harsh climate damage | -8.1% (-15.6% to -5.3%) | 1.9 C (1.8 C to 2.0 C) | 84.8% (84.8% to 84.8%) | 155 (152 to 160) | 0.2% (0.2% to 0.2%) | 0.46 (0.45 to 0.46) | 87 (85 to 88) |
| Harsh damage, green push | -7.6% (-12.9% to -2.6%) | 1.7 C (1.6 C to 1.8 C) | 84.9% (84.9% to 84.9%) | 155 (152 to 160) | 0.2% (0.2% to 0.2%) | 0.46 (0.45 to 0.46) | 87 (86 to 88) |
| Space race | +7.6% (+0.1% to +17.3%) | 1.8 C (1.7 C to 1.9 C) | 84.9% (84.9% to 84.9%) | 84 (83 to 86) | 0.2% (0.2% to 0.2%) | 0.45 (0.45 to 0.47) | 87 (85 to 88) |
| Implants raise output 20% | +4.9% (-2.5% to +12.0%) | 1.8 C (1.7 C to 1.9 C) | 84.9% (84.9% to 84.9%) | 155 (152 to 160) | 15.7% (15.6% to 15.8%) | 0.46 (0.46 to 0.47) | 87 (85 to 88) |
| Same, paid by the state | +12.4% (+9.1% to +15.3%) | 1.8 C (1.7 C to 1.9 C) | 84.9% (84.9% to 84.9%) | 155 (152 to 160) | 40.2% (40.2% to 40.2%) | 0.46 (0.45 to 0.47) | 87 (85 to 88) |
| Aging slowed by half | -0.9% (-6.5% to +5.2%) | 1.8 C (1.7 C to 1.9 C) | 84.9% (84.9% to 84.9%) | 155 (152 to 160) | 0.2% (0.2% to 0.2%) | 0.46 (0.45 to 0.48) | 89 (88 to 90) |

## What a borrowed dollar does

Two years of extra spending, with output measured over three years.

```
Spend 2% of GDP, borrowed (estimate 0.8 per $)
  output per $ +0.53 (range +0.14 to +1.32), unemployment -0.52 points, inflation +0.37, rate +0.59
Same in a slump (estimate 1.4 per $)
  output per $ +0.69 (range +0.38 to +1.60), unemployment -0.65 points, inflation +0.34, rate +0.49
Checks of 2% of GDP, borrowed (estimate 0.4 to 0.8)
  output per $ +0.38 (range +0.11 to +0.73), unemployment -0.44 points, inflation +0.39, rate +0.61
Same in a slump
  output per $ +0.50 (range +0.27 to +0.73), unemployment -0.58 points, inflation +0.31, rate +0.46
Bond buying of 5% of GDP a year in a slump
  output per $ +0.10 (range +0.01 to +0.21), unemployment -0.28 points, inflation +0.31, rate +0.23
```

The middle of the studies is 0.8 in ordinary times and 1.4 in a slump. So the first is now closer than before
(0.27 to 0.53), and the second is still only half of what it should be. Each range is wide, because one seed can tip a bank over the edge.
