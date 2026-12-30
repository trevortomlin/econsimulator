# 64 invented worlds

What happens when you drop about 14 tribes on a random map and let them farm, trade, fight and invent for
6,000 years? This page runs that 64 times. Each world has its own map, people and luck. The rules are the
same everywhere, and nobody steers.

![One world at four dates](img/world_maps.png)

*World 5 at four dates. Colors are nations, dots are towns, lines are trade routes.*

Each world was also run twice more from the same seed: once with trade closed, and once with wars switched
off. To repeat it (about 4 minutes on 8 threads):

    cargo run --release -p econ-sim --example worlds -- OUT_DIR 64 2100
    python3 docs/tools/worlds.py OUT_DIR

A world stops 330 years after its first steam engine, or in 2097.

## The short version

1. **For thousands of years nothing happens to income.** People get more numerous, not richer.
2. **Then it all happens at once.** Industry begins in 23 of 64 worlds by 2097, in a middle year of 1719. The first world gets there in 876.
   In the real world it was about 1770.
3. **War is what holds the world back.** Without wars 62 of 64 worlds industrialize, and those that do it either way do it about 350 years
   earlier. This is the clearest result on this page.
4. **Knowledge beats land.** The best sign of a rich future is how much a nation knows.
5. **Ideas spread faster every age.** Iron took 540 years to reach the middle nation, steam 97, computers 8.
6. **Empires come and go.** The largest nation usually holds 14% to 21% of all people before steam. After steam one power often takes half.
7. **The gap between nations opens** about 100 years after steam and is still growing 300 years after.

These numbers come from the version with alliances, faith, rebellions and rare disasters. Earlier versions of this page had empires with two
thirds of all people, and an industrial age in 51 of 64 worlds. They also undercounted what trade is worth.

## A long wait, then a jump

![Income and life expectancy in every world](img/worlds_long_run.png)

Income sits near $1,000 a year (in 2011 dollars) for about 5,000 years. New crops and tools do raise output, but
more children survive and share it. Economists call this the Malthusian trap. Real historical estimates show
the same flat line, at about $1,300 to $1,500 for the world after 1500.

Steam breaks the pattern. Output starts to grow faster than population can, families get smaller as fewer
children die, and income keeps rising.

![When industry begins](img/worlds_takeoff.png)

The date is mostly luck and map. It needs coal, metal, enough people who can read, and a chain of earlier
ideas, all in the same nation. 41 worlds never get there by 2097. So in this model an industrial age is no matter of
course: about one world in five has it by 1770. It cannot say whether that is true of our own world, because we only have one.

## How close is this to real history?

![Invented worlds against the real one](img/worlds_vs_real.png)

Lining up year zero with the first steam engine, and with 1770 in the real world:

| Years after steam | Richest large nation, simulated | Britain | United States |
|---|---|---|---|
| 0 | $2,000 | $2,900 | $2,700 |
| 50 | $2,900 | $3,300 | $2,700 |
| 100 | $4,100 | $5,800 | $4,800 |
| 130 | $5,600 | $7,600 | $8,000 |
| 180 | $15,700 | $11,100 | $15,200 |
| 210 | $42,000 | $20,600 | $29,600 |
| 250 | $90,900 | $38,600 | $57,000 |

(The real numbers are read off the record between known years.)

- **Good match:** the leader's path stays near the United States for about 180 years, a little behind it at first. World population doubles in
  about 140 years, as it really did, and income before steam sits at the real level. Only the industrial start was tuned to a century of
  growth, not these paths.
- **Too fast later on.** After about 200 years the leader pulls ahead of any real country.
- **The rest catch up too early.** World income after 180 years is $12,500 against a real $4,600. The real world
  had colonies and decades of closed economies.
- **Too few people later.** Population grows 3 times in 250 years. The real world grew 9 times.
- **Health improves too soon.** The model reaches a life expectancy of 45 after 130 years, where the real world
  was at 32. It also starts lower, at 24.

## Who gets rich?

![What the winners had](img/worlds_winners.png)

This looks at 278 nations 50 years before steam, and asks what went with a high rank in income 150 years
after it.

- **Technologies known (0.44)** are the strongest sign, then **income before steam (0.38), literacy (0.37), population (0.33) and land (0.31)**.
  These come together: good soil feeds many people, and many people have more ideas.
- **Farmland (0.26) and coal and ore (0.23)** help.
- **A long coast is a bad sign (-0.32).** Here it mostly marks small nations on islands with little land. That is an
  explanation we have not tested.
- **Survival is close to random.** About 84% of nations still exist 150 years later. Size helps a little and
  nothing else shows.

The large nation that led before steam is still in front 150 years later in only 6 of 20 worlds. An early lead is easily lost.

These are links, not causes. The model does make literacy and population produce ideas, so part of the
result was put in by hand.

## How societies affect each other

### Ideas

![How fast ideas spread](img/worlds_ideas.png)

This is the strongest way that societies touch each other. Contact, trade and schooling all carry ideas, and each
gets better with time. In the real world, technologies took about 45 years on average to reach a country after they
were invented, and newer ones went faster ([Comin and Hobijn](https://www.nber.org/papers/w12314)).
The model gives 97 years for steam and 25 for electricity, so it is in the right range.

### Trade

Trade is tiny for most of history: 0.3% of output in ancient times and 2.5% in the early modern age. It jumps with
steamships and railways to 8%, then to 20% in the modern age.

### War

![Who fights whom](img/worlds_war.png)

- **Half of all pairs that can reach each other fight within a century**, neighbors slightly more often (47% to 60%) than nations across the sea
  (46% to 51%). Before alliances existed in the model, overseas wars were rare (10%). Now 37% of all wars are allies keeping their word.
- **Trade does not bring peace.** Neighbors that trade a lot fight a little more often, not less. This happens even though
  the model has trade calm relations a little.
- **Democracies fight each other less:** 27% a century, against 58% for pairs without a democracy. Alliances drag them in. Part of the
  difference was put in as an assumption, so it proves little.
- **War peaks in the early modern age** (63% a century) and falls to 40% in the modern age and 8% in the AI age. Armies cost more, land matters
  less, and nuclear weapons scare.

Researchers disagree about trade and peace in the real world. Sources are in
[research/model_checks.md](research/model_checks.md).

![Does attacking pay](img/worlds_conquest.png)

There were about 90,000 wars, counting each pair of enemies, and most were short (3 years). Attackers gained land in
35% of them and defenders in 3%. Picking a weak victim works: against an enemy a third as strong or weaker, attackers win land in more than half of
the wars, against an equal in 17%.

| Why wars start | Share |
|---|---|
| An ally called | 37% |
| Land | 27% |
| Rivalry | 19% |
| Resources | 9% |
| Faith | 8% |

One real encyclopedia of wars lists 7% as religious.

### World wars, rebellions and faith

Counted in 24 worlds from the stone age and 24 that start in 1850:

| | Before 1000 | 1000 to 1800 | Steam age | Nuclear age |
|---|---|---|---|---|
| Wars per nation and century | 0.9 | 1.3 | 1.3 to 1.7 | 0.2 |
| World wars per century | 0 | 1.2 | 1.1 to 2.0 | 0.3 to 0.5 |
| Rebellions per nation and century | 2.5 | 4.3 | 2.4 to 3.3 | 1.0 to 1.3 |
| People without religion | 0% | 0% | 1% to 10% | 16% to 40% |

- **A world war** is one that draws in at least half of all nations and 60% of world output. The real steam age had two in 175 years, or more if you count the
  wars of Napoleon.
- **Rebels usually lose.** About 65% of rebellions are crushed, 20% end in a deal, 10% to 15% in independence and about 5% in a revolution.
  Separatists are the most common kind. The real rate since 1945 is about 1.5 civil wars per country and century.
- **Faith fades where people are rich and schooled**, and hardly anywhere else.

## The gap between nations

![The great divergence](img/worlds_gap.png)

- Before steam the richest nation has about 1.6 times the income of the middle one. 200 years after, nearly 5 times.
- That first gap then shrinks again, because the middle nation catches up. The spread as a whole keeps
  growing, because some nations are left behind.
- **Inside nations** inequality rises for about 150 years (Gini from 0.41 to 0.52) and then falls to 0.46.
  Machine owners gain first. Wages, schools and taxes follow. Economists know this shape as the Kuznets curve. For the
  real world it is disputed, and since 1980 many rich countries have gone the other way.

## What comes with income

![What comes with income](img/worlds_development.png)

Taking all worlds together, three patterns stand out. People live longer, up to a ceiling near 87. Farm work falls from
88% of workers to about 10%. Inequality is highest at a middle income of $5,000 to $10,000. Real poor countries
(orange) live longer than simulated ones at the same income, because they got vaccines and clean water from
richer countries. The model has too little of that.

## Government

![How people are governed](img/worlds_governments.png)

Chiefs give way to despots by 2000 BC, those to feudal lords and kings, and democracy comes with reading and income.
The right edge misleads: worlds that industrialize early drop out of the count, so by 2000 it mostly shows the
slow ones, where most people still live under a king.

## Does war or trade change the outcome?

![The same worlds without trade and without wars](img/worlds_controls.png)

Each dot compares a world with itself.

- **Without wars** 62 of 64 worlds industrialize by 2097, against 23 with them. Where both do, steam comes a middle 351 years earlier (likely
  between 277 and 576). By the year 500 there are already 12% more people and income is 13% higher. War in this model burns roads, workshops and
  people, breaks up trade, and cuts short the slow piling up of knowledge.
- **But the model gives war no upside.** Some historians argue that rivalry between states pushed Europe to invent and to build strong states. If that is
  right, this result is too strong.
- **Without wars there are also fewer nations** (6 fewer in the year 500). New ones are mostly born when tired empires break up.
- **Without trade**, income in the year 500 is about 11% lower (likely between 8% and 15%) and there are 6% fewer people. The date of steam does not change
  reliably.
- A small change early on sends a world down a different path. That is why single stories about why one nation
  took off should be read with care, and it is probably true of real history as well.

## What to be careful with

- **One nation still gets too big after steam.** The largest holds about 56% of all people 150 years after. Before steam it is 14% to 27%, which fits
  history, where the largest empires held very roughly a quarter to a third.
- **At most 16 nations exist at a time.** The real world has about 200, so small states are missing. When all places are taken, rebels join a neighbor instead.
- The model has no colonies or slavery, both of which shaped the real gap between nations.
- Runs are only as good as their rules. Where a result follows from an assumption, the text above says so.
- **A bug found this way:** in an earlier batch, one world of 64 ended with incomes in the quadrillions. A collapsing nation's
  mortgage write-offs fed on themselves. It is fixed and has a test. Extreme worlds are a good way to find such things.
