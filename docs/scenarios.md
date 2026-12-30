# 71 scenarios

What happens when all office work goes to machines, when two blocs start a world war, or when three volcanoes blow in ten years?
Each story below runs in 24 worlds, next to the same 24 worlds where it does not happen. So a difference comes from the story and
what follows from it, not from another map.

    cargo run --release -p econ-sim --example scenarios -- 24 scenarios.csv > scenario-table.md    # 2 minutes
    cargo run --release -- --story "World war"                                                    # watch one

Numbers are the middle of 24 runs. **[Every number is here](scenario-table.md)**, with a star where at least 80% of the runs agree on the
direction. Without a star, read it as "no clear effect". With this many numbers a few stars are luck. The model is good for comparing stories,
not for forecasting.

## If AI does the work

![Who gains and who loses](img/scenario_ai.png)

America from 2027, against a slow AI that mostly helps people.

| After 30 years | Income | Average pay | Manual pay | Office pay | Poorest group | Share paid as wages |
|---|---|---|---|---|---|---|
| Office work replaced | +52% | +5% | +18% | +15% | +25% | -17 points |
| Same, competition shares the gains | +47% | +40% | +53% | +48% | +38% | -1 |
| Office and physical work | +72% | -1% (unclear) | +13% | +19% | +27% | -25 |
| **All work, fast, no new jobs** | **+272%** | **-27%** | **-35%** | +23% | +80% | -46 |

- **The first 15 years hurt offices.** If office work is replaced, office pay is 17% lower after 15 years and joblessness 3 points higher.
  Those people move into manual and skilled work, which holds manual pay flat (+1%) while the country gets 29% richer.
- **Manual pay does not collapse as long as hands stay scarce.** A richer country wants more building, care and repair. If only offices are
  automated, manual pay is up 18% after 30 years.
- **It does collapse when robots take that work too.** Then there is nowhere to go. That is the case most people fear, and
  the model agrees with them: income nearly quadruples, manual pay falls by a third.
- **Who owns the machines decides the rest.** The same technology gives +5% or +40% average pay, depending on whether owners keep all the gains or
  rivals compete them away. Nobody knows which it will be, and studies do not settle it.
- **The poorest gain even when pay falls**, because the taxes of a rich country pay for transfers. That is true only if the law stays as it is.

What could be done about it, with office AI:

| After 30 years, against slow AI | Income | Average pay | Poorest | Public debt, points |
|---|---|---|---|---|
| Nothing | +52% | +5% | +25% | -57 |
| Wage subsidy of 25% | +50% | +48% | +42% | +71 |
| Basic income of 20% | +47% | +8% | +45% | +64 |
| Job guarantee | +62% | +5% | +42% | -35 |
| Public wealth fund, 2% of shares a year | +54% | +4% | +44% | -66 |
| Retraining | +56% | +6% | +28% | -21 |
| Four-day week | +27% | +9% | +11% | -32 |
| Tax on automation | +55% | +5% | +25% | -57 |
| Law keeps half of offices human | +12% | -2% (unclear) | +4% (unclear) | -7 |

A public wealth fund helps the poorest about as much as a basic income and costs no debt. If AI does *all* work it does best of all: +193% for the poorest,
against +80% with no answer. It takes from owners, and
owners in this model do little to resist. A tax on automation changes hardly anything here, probably because AI is so much cheaper than
people that firms simply pay it.

## War, revolt, nature and panic

![First years](img/scenario_world.png)

**War**

- **A world war** in 1975 costs 3% of world income and 1% of all lives after three years. After 25 years income is back, and the dead are not.
- **A nuclear world war** costs 13% of income and 10% of all people within three years. Income per person returns within 25 years.
  That is surely too kind: the model has no lasting fallout, no loss of know-how and no collapse of supply chains.
- **An arms race** without a war (12% of income for every army) costs 5% of income and 12% of what the poorest have after 25 years. In the model that is more lasting
  damage than an ordinary world war does.
- **Eternal peace from 1860** does not make people richer after 40 years. It leaves 3% more people and far less public debt (-36 points). Over thousands
  of years peace matters much more, see [worlds.md](worlds.md).
- **A war in the steam age raises income per person at first** (+2.5%). Fewer people share the land, and the state buys more. It is not a gain: 2% are dead and
  office pay is down 18%.

**Rebellion and rulers**

- **A coup** cuts pay by 28% within 25 years and income by about 5% (unclear). Schooling suffers too. With coups everywhere, twice, the world ends 13% poorer.
- **One uprising rarely matters** for a whole nation's income. Its effects drown in the luck of the next 40 years.

**Faith**

- **A state church with no freedom** raises unrest by 1.4 points within five years. **Full freedom** lowers it by 1.7.
- Holy wars, schisms and zeal change who lives where and who trusts whom. They have no clear effect on income after decades.

**Nature**

- **Climate damage at the high end** costs 13% of income after 30 years, and 20% for the poorest. No other natural story here lasts like that.
- **A little ice age** in an old world kills 7% of people within 20 years. **Three volcanoes** kill 5%, and the survivors eat better, as after the Black Death.
- **A great plague** hits few people of the whole world at first, because it starts in one place and there is little travel.
- **A modern volcano** costs 2% of income, and 5% for the poorest, for a few years.

**Crowds and money**

- **A world crash** costs 4% after three years. Together with a pandemic, a drought and a war it costs 7%.
- **Closed borders** cost 3.5% after three years and 3% after 25. The nation we follow loses 10%.
- **A debt binge** buys 1.3% more income for three years. After 25 years that is gone, and debt is 69 points higher.
- **Hot heads** (people three times as moody) mean more unrest and no clear change in income.

## What the runs have in common

1. **Most shocks fade within a generation.** After 25 years only climate damage, closed borders, coups everywhere and an arms race still show up clearly in income.
2. **Lost people stay lost** much longer than lost output.
3. **The poorest are hit hardest** by almost everything that raises the price of food: volcanoes, climate, an arms race.

The model recovers from slumps more easily than real economies do ([replays.md](replays.md)), so read the first point with care.

## Which parts are guesses

The size of most of these events comes from judgment. What a study supports is marked in
[research/faith_war_chance.md](research/faith_war_chance.md). Try other sizes: every story is a few lines in `crates/sim/src/scenarios.rs`.
