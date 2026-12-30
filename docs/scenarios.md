# 80 scenarios

What happens when all office work goes to machines, when two blocs start a world war, or when three volcanoes blow in ten years?
Each story below runs in 24 worlds, next to the same 24 worlds where it does not happen. So a difference comes from the story and
what follows from it, not from another map.

    cargo run --release -p econ-sim --example scenarios -- 24 scenarios.csv > scenario-table.md    # 2 to 3 minutes
    cargo run --release -- --story "World war"                                                    # watch one
    cargo run --release -- --build                                                                # make your own

Numbers are the middle of 24 runs. **[Every number is here](scenario-table.md)**, with a star where at least 80% of the runs agree on the
direction. Without a star, read it as "no clear effect". With this many numbers a few stars are luck. The model is good for comparing stories,
not for forecasting.

## If AI does the work

![Who gains and who loses](img/scenario_ai.png)

America from 2027, against a slow AI that mostly helps people.

| After 30 years | Income | Average pay | Manual pay | Office pay | Poorest group | Share paid as wages |
|---|---|---|---|---|---|---|
| Office work replaced | +48% | +3% (unclear) | +16% | +14% | +23% | -17 points |
| Same, competition shares the gains | +46% | +39% | +52% | +48% | +36% | -1 (unclear) |
| Office and physical work | +67% | -0% (unclear) | +11% | +18% | +28% | -24 |
| **All work, fast, no new jobs** | **+215%** | **-28%** | **-42%** | +43% | +76% | -45 |

- **The first 15 years hurt offices.** If office work is replaced, office pay is 15% lower after 15 years and joblessness 2 points higher.
  Those people move into manual and skilled work, which holds manual pay flat (-2%, unclear) while the country gets 29% richer.
- **Manual pay does not collapse as long as hands stay scarce.** A richer country wants more building, care and repair. If only offices are
  automated, manual pay is up 16% after 30 years.
- **It does collapse when robots take that work too.** Then there is nowhere to go. That is the case most people fear, and
  the model agrees with them: income triples, manual pay falls by two fifths.
- **Who owns the machines decides the rest.** The same technology gives +3% or +39% average pay, depending on whether owners keep all the gains or
  rivals compete them away. Nobody knows which it will be, and studies do not settle it.
- **The poorest gain even when pay falls**, because the taxes of a rich country pay for transfers. That is true only if the law stays as it is.

What could be done about it, with office AI:

| After 30 years, against slow AI | Income | Average pay | Poorest | Public debt, points |
|---|---|---|---|---|
| Nothing | +48% | +3% (unclear) | +23% | -54 |
| Wage subsidy of 25% | +49% | +45% | +41% | +65 |
| Basic income of 20% | +46% | +9% | +45% | +68 |
| Job guarantee | +57% | +4% | +40% | -35 |
| Public wealth fund, 2% of shares a year | +49% | +3% (unclear) | +36% | -57 |
| Same, with limits on campaign money | +48% | +2% | +37% | -59 |
| Retraining | +51% | +4% (unclear) | +27% | -26 |
| Four-day week | +24% | +7% | +6% | -26 |
| Tax on automation | +48% | +4% | +22% | -56 |
| Strong unions | +48% | +2% (unclear) | +22% | -67 |
| Law keeps half of offices human | +9% | -3% (unclear) | +0% (unclear) | -4 |

A public wealth fund helps the poorest nearly as much as a basic income and costs no debt. If AI does *all* work both give the poorest +158%,
against +76% with no answer, and the basic income adds 57 points of debt where the fund takes 125 away. The fund takes from owners, and owners now lobby against it. That
makes it weaker: before they did, the poorest gained 44% from it with office AI. Limits on campaign money win back little.
Strong unions do not raise average pay, but the income gap widens by only 1 point where it otherwise widens by 6. A tax on automation changes hardly
anything here, probably because AI is so much cheaper than people that firms simply pay it.

## War, revolt, nature and panic

![First years](img/scenario_world.png)

**War**

- **A world war** in 1975 costs 4% of world income and 1% of all lives after three years. After 25 years income is back near where it was, and the dead are not.
- **A nuclear world war** costs 13% of income and 10% of all people within three years. Income per person returns within 25 years.
  That is surely too kind: the model has no lasting fallout, no loss of know-how and no collapse of supply chains.
- **An arms race** without a war (12% of income for every army) costs 6% of average pay and 15% of what the poorest have after 25 years. Those losses are
  clearer than the ones an ordinary world war leaves.
- **Eternal peace from 1860** does not make people richer after 40 years. It leaves far less public debt (-36 points). Over thousands
  of years peace matters much more, see [worlds.md](worlds.md).
- **A war in the steam age raises income per person at first** (+2.7%). Fewer people share the land, and the state buys more. It is not a gain: 2% are dead and
  office pay is down 16%.

**Empire and slavery**

- **A scramble for colonies** gives the first nation 11% more people within five years, and 4.5 points more unrest. Its income per person does not clearly
  change, then or after 40 years. Some historians say the same of real empires, that the gains went to a few. Others disagree.
- **For the world it means less schooling**: 2.4 points fewer people can read after 40 years.
- **How colonies are ruled** matters less than having them. Rule as equals costs 1.7 points of literacy against 2.2 when squeezed, and
  causes less unrest at home (3.4 points against 4.9). These are small differences.
- **Slavery** has no clear effect on a nation's income here, neither kept, spread nor banned. The poorest are 5% worse off after 40 years where it is
  kept. Research on Britain finds a gain for the places that owned slaves, and the model may miss that. It says nothing about the harm to
  the enslaved, which income does not measure.

**Rebellion and rulers**

- **A coup** cuts pay by 30% within 25 years and income by about 6% (unclear). Schooling suffers too. With coups everywhere for ten years the world ends 8% poorer, and pay
  27% lower.
- **One uprising rarely matters** for a whole nation's income. Its effects drown in the luck of the next 40 years.

**Faith**

- **A state church with no freedom** raises unrest by 1.6 points within five years. **Full freedom** lowers it by 1.8.
- Holy wars, schisms and zeal change who lives where and who trusts whom. They have no clear effect on income after decades.

**Nature**

- **Climate damage at the high end** costs 12% of income after 30 years, and 19% for the poorest. No other natural story here lasts like that.
- **A little ice age** in an old world kills 8% of people within 20 years. **Three volcanoes** kill 6%.
- **A great plague** hits few people of the whole world at first, because it starts in one place and there is little travel.
- **A modern volcano** costs 2% of income, and 5% for the poorest, for a few years.

**Crowds and money**

- **A world crash** costs 7% after three years, and joblessness rises 4 points. Together with a pandemic, a drought and a war it costs 9%, and joblessness rises 8 points.
  That is much deeper than before slumps were rebuilt (4% and 7%).
- **Closed borders** cost 3% after three years and 5% after 25. The nation we follow loses 12%.
- **A debt binge** buys 1.4% more income for three years. After 25 years that is gone, and debt is 57 points higher.
- **Hot heads** (people three times as moody) mean more unrest and no clear change in income.

## What the runs have in common

1. **Most shocks fade within a generation.** After 25 years only climate damage, closed borders and coups everywhere still show up clearly in world income.
2. **Lost people stay lost** much longer than lost output.
3. **The poorest are hit hardest** by almost everything that raises the price of food: volcanoes, climate, an arms race.

The model still recovers from slumps more easily than real economies do ([replays.md](replays.md)), so read the first point with care.

## Which parts are guesses

The size of most of these events comes from judgment. What a study supports is marked in
[research/faith_war_chance.md](research/faith_war_chance.md). Sources for colonies and slavery are in [research/slumps_empires.md](research/slumps_empires.md). Try other sizes: every story is a few lines in `crates/sim/src/scenarios.rs`.
