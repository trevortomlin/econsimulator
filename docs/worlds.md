# 64 invented worlds

What happens when you drop 10 tribes on a random map and let them farm, trade, fight and invent for
6,000 years? This page runs that 64 times. Each world has its own map, people and luck. The rules are the
same everywhere, and nobody steers.

![One world at four dates](img/world_maps.png)

*World 5 at four dates. Colors are nations, dots are towns, lines are trade routes.*

Each world was also run twice more from the same seed: once with trade closed, and once with wars switched
off. To repeat it (about 5 minutes on 8 threads):

    cargo run --release -p econ-sim --example worlds -- OUT_DIR 64 2100
    python3 docs/tools/worlds.py OUT_DIR

A world stops 330 years after its first steam engine, or in 2097.

## The short version

1. **For thousands of years nothing happens to income.** People get more numerous, not richer.
2. **Then it all happens at once.** Industry begins in 35 of 64 worlds by 2097, in a middle year of 1752. The first world gets there in 682.
   In the real world it was about 1770.
3. **War still holds the world back**, even though rivalry now makes states invent faster. Without wars 63 of 64 worlds industrialize, and those that do
   it either way do it about 450 years earlier.
4. **Knowledge and size beat land.** The best signs of a rich future are how much a nation knows and how many people it has, but both are weak.
5. **Ideas spread faster every age.** Iron took 550 years to reach the middle nation, steam 84, computers 4.
6. **Empires come and go.** The largest nation usually holds 13% to 25% of all people before steam. After steam it grows to about half.
7. **The gap between nations opens** about 150 years after steam and is still growing 300 years after.

These numbers come from the version with 24 nations, colonies, slavery, rivalry and medicine that travels. In the version before, 23 of 64 worlds
industrialized. The one before that had 51. So the count depends heavily on the rules, and the order of things much less.

## A long wait, then a jump

![Income and life expectancy in every world](img/worlds_long_run.png)

Income sits near $1,000 a year (in 2011 dollars) for about 5,000 years. New crops and tools do raise output, but
more children survive and share it. Economists call this the Malthusian trap. Real historical estimates show
the same flat line, at about $1,300 to $1,500 for the world after 1500.

Steam breaks the pattern. Output starts to grow faster than population can, families get smaller as fewer
children die, and income keeps rising.

![When industry begins](img/worlds_takeoff.png)

The date is mostly luck and map. It needs coal, metal, enough people who can read, and a chain of earlier
ideas, all in the same nation. 29 worlds never get there by 2097. So in this model an industrial age is no matter of
course: about 3 worlds in 10 have it by 1760. It cannot say whether that is true of our own world, because we only have one.

## How close is this to real history?

![Invented worlds against the real one](img/worlds_vs_real.png)

Lining up year zero with the first steam engine, and with 1770 in the real world:

| Years after steam | Richest large nation, simulated | Britain | United States |
|---|---|---|---|
| 0 | $1,900 | $2,900 | $2,700 |
| 50 | $2,600 | $3,300 | $2,700 |
| 100 | $3,300 | $5,800 | $4,800 |
| 130 | $4,100 | $7,600 | $8,000 |
| 180 | $9,900 | $11,100 | $15,200 |
| 210 | $15,600 | $20,600 | $29,600 |
| 250 | $44,900 | $38,600 | $57,000 |

(The real numbers are read off the record between known years.)

- **Good match:** the leader follows Britain from behind and catches up after 180 years. World population grows 7.5 times in 250 years, where the real world
  grew 9 times. Before colonies and borrowed medicine were added it was 3 times. Life expectancy reaches 57 after 180 years, really 46, and 79 after 250, really 73.
- **The leader is slow at first:** $4,100 after 130 years, where Britain and America had almost twice that.
- **The rest catch up too early.** World income after 180 years is $7,500 against a real $4,600. That is closer than the $12,500 of the version before.
- **Health improves too soon.** Life expectancy is 40 after 130 years, where the real world was at 32. It also starts lower, at 24.
- **Worlds differ a lot.** After 250 years the leader is anywhere from $10,000 to $84,000 in half of them.

## Who gets rich?

![What the winners had](img/worlds_winners.png)

This looks at 706 nations 50 years before steam, and asks what went with a high rank in income 150 years
after it.

- **Technologies known and population (both 0.26)** are the strongest signs, then **land (0.22), farmland (0.17), literacy (0.15) and income before steam (0.12)**.
  These come together: good soil feeds many people, and many people have more ideas.
- All of these links are weaker than in the version before (technologies had 0.44). With more nations, empires that break up and
  borrowed medicine, an early lead counts for less.
- **Coal, coast and trade** show nothing that luck could not.
- **Survival is close to random.** About 80% of nations still exist 150 years later. Land and people help a little.

These are links, not causes. The model does make literacy and population produce ideas, so part of the
result was put in by hand.

## How societies affect each other

### Ideas

![How fast ideas spread](img/worlds_ideas.png)

This is the strongest way that societies touch each other. Contact, trade and schooling all carry ideas, and each
gets better with time. In the real world, technologies took about 45 years on average to reach a country after they
were invented, and newer ones went faster ([Comin and Hobijn](https://www.nber.org/papers/w12314)).
The model gives 84 years for steam and 7 for electricity, so steam is slower than the real average and electricity too fast.

### Trade

Trade is tiny for most of history: 0.5% of output in ancient times and 3% in the early modern age. It grows with
steamships and railways to 7%, then to 22% in the modern age.

### War

![Who fights whom](img/worlds_war.png)

- **About half of all pairs that can reach each other fight within a century**, neighbors (49% to 64%) and nations across the sea
  (53% to 64%) alike. Almost half of all wars are allies keeping their word.
- **Trade does not bring peace.** Neighbors that trade a lot fight a little more often, not less. This happens even though
  the model has trade calm relations a little.
- **Democracies fight each other less:** 15% a century, against 71% for pairs without a democracy. Part of the
  difference was put in as an assumption, so it proves little.
- **War peaks in the early modern age** (71% a century) and falls to 35% in the modern age and 7% in the AI age. Armies cost more, land matters
  less, and nuclear weapons scare.

Researchers disagree about trade and peace in the real world. Sources are in
[research/model_checks.md](research/model_checks.md).

![Does attacking pay](img/worlds_conquest.png)

There were about 210,000 wars, counting each pair of enemies, and most were short (3 years). Attackers gained land in
25% of them and defenders in 3%.

| Why wars start | Share |
|---|---|
| An ally called | 48% |
| Land | 22% |
| Rivalry | 15% |
| Faith | 8% |
| Resources | 6% |
| Colonies | under 1% |

One real encyclopedia of wars lists 7% as religious.

### World wars, rebellions and faith

Counted in 24 worlds from the stone age:

| | Before 1000 | 1000 to 1800 | Steam age | Nuclear age |
|---|---|---|---|---|
| Wars per nation and century | 1.1 | 2.9 | 3.1 | 0.2 |
| World wars per century | 0 | 0.6 | 0.6 | 0.2 |
| Rebellions per nation and century | 2.5 | 5.2 | 4.4 | 1.6 |
| People without religion | 0% | 0% | 1% | 29% |

- **A world war** is one that draws in at least half of all nations and 60% of world output. The real steam age had two in 175 years, or more if you count the
  wars of Napoleon.
- **Rebels often lose.** Before the year 1000 75% of rebellions are crushed. In the steam age it is 43%, and 28% end in independence, because people who can read put
  up less with foreign rule. The real rate since 1945 is about 1.5 civil wars per country and century, and the nuclear age here has 1.6.
- **Faith fades where people are rich and schooled**, and hardly anywhere else.

## The gap between nations

![The great divergence](img/worlds_gap.png)

- The richest nation has about 1.7 times the income of the middle one, before steam and after. The leader does not run away from the middle.
- The spread as a whole does grow, from 0.27 at the time of steam to 0.78 after 300 years, because some nations are left far behind.
- **Inside nations** inequality rises for about 200 years (Gini from 0.42 to 0.55) and then falls to 0.46.
  Machine owners gain first. Wages, schools and taxes follow. Economists know this shape as the Kuznets curve. For the
  real world it is disputed, and since 1980 many rich countries have gone the other way.

## What comes with income

![What comes with income](img/worlds_development.png)

Taking all worlds together, three patterns stand out. People live longer, up to a ceiling near 87. Farm work falls from
86% of workers to about 10%. Inequality is highest at a middle income of $7,000 to $10,000. Real poor countries
(orange) live longer than simulated ones at the same income, because they got vaccines and clean water from
richer countries. The model now has that, and the difference is smaller than it was, but not gone.

## Government

![How people are governed](img/worlds_governments.png)

Chiefs give way to despots by 2000 BC, those to feudal lords and kings, and democracy comes with reading and income.
The right edge misleads: worlds that industrialize early drop out of the count, so by 2000 it mostly shows the
slow ones, where most people still live under a king.

## Does war or trade change the outcome?

![The same worlds without trade and without wars](img/worlds_controls.png)

Each dot compares a world with itself.

- **Without wars** 63 of 64 worlds industrialize by 2097, against 35 with them. Where both do, steam comes a middle 456 years earlier (likely
  between 305 and 682). By the year 500 there are already 12% more people and income is 12% higher. War in this model burns roads, workshops and
  people, breaks up trade, and cuts short the slow piling up of knowledge.
- **Rivalry does not turn this around.** Some historians argue that rivalry between states pushed Europe to invent. The model now lets a hostile rival of equal strength
  speed up research by up to 20%. In 64 tests with other strengths for every guess, peace brought steam sooner in 33, made no
  difference in 29 (mostly worlds that never got there) and delayed it in 2.
- **Without wars there are far fewer nations** (13 fewer in the year 500). New ones are mostly born when tired empires break up.
- **Without trade**, income in the year 500 is about 7% lower (likely between 3% and 11%) and there are 8% fewer people. The date of steam does not change
  reliably.
- A small change early on sends a world down a different path. That is why single stories about why one nation
  took off should be read with care, and it is probably true of real history as well.

## What to be careful with

- **One nation still gets too big after steam.** The largest holds about 48% of all people 150 years after and 57% after 200. It was 56% after 150 years in the version before. Before steam it
  is 13% to 25%, which fits history, where the largest empires held very roughly a quarter to a third.
- **At most 24 nations exist at a time.** The real world has about 200, so small states are missing. When all places are taken, rebels join a neighbor instead.
- **Colonies and slavery** are in the model now ([sources and sizes](research/slumps_empires.md)). At their peak about 13% of all people live in colonies and 7% are enslaved, in
  the middle world. Real colonies held about a third of the world around 1913 (from memory, not checked), so the model has too few.
- Runs are only as good as their rules. Where a result follows from an assumption, the text above says so.
- **A bug found this way:** in an earlier batch, one world of 64 ended with incomes in the quadrillions. A collapsing nation's
  mortgage write-offs fed on themselves. It is fixed and has a test. Extreme worlds are a good way to find such things.
