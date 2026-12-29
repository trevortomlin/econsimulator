# 64 invented worlds

What happens when you drop about 14 tribes on a random map and let them farm, trade, fight and invent for
6,000 years? This page runs that 64 times. Each world has its own map, people and luck. The rules are the
same everywhere, and nobody steers.

![One world at four dates](img/world_maps.png)

*World 5 at four dates. Colors are nations, dots are towns, lines are trade routes.*

Each world was also run twice more from the same seed: once with trade closed, and once with wars switched
off. To repeat it (about 6 minutes on 8 cores):

    cargo run --release -p econ-sim --example worlds -- OUT_DIR 64 2100
    python3 docs/tools/worlds.py OUT_DIR

A world stops 330 years after its first steam engine, or in 2097.

## The short version

1. **For thousands of years nothing happens to income.** People get more numerous, not richer.
2. **Then it all happens at once.** Industry begins in 51 of 64 worlds, in a middle year of 1245, but the date
   ranges from about 120 to 2094. In the real world it was about 1770.
3. **Knowledge beats gold.** The best sign of a rich future is how much a nation knows and how many people it
   has when steam arrives. Being rich already says less.
4. **Ideas spread faster every age.** Iron took 560 years to reach the middle nation, steam 62, computers 12.
5. **Neighbors fight, whatever they trade.** Over half of all bordering pairs fight within a century. Trade
   makes no visible difference.
6. **Nations drift apart and stay apart.** The gap between them starts to open about 100 years after steam and is
   still growing 300 years after.
7. **War and trade do not decide when industry comes.** Shutting off either one gives a different world, but not
   reliably an earlier or a later one.

## A long wait, then a jump

![Income and life expectancy in every world](img/worlds_long_run.png)

Income sits near $1,000 a year (in 2011 dollars) for about 5,000 years. New crops and tools do raise output, but
more children survive and share it. Economists call this the Malthusian trap. Real historical estimates show
the same flat line, at about $1,300 to $1,500 for the world after 1500.

Steam breaks the pattern. Output starts to grow faster than population can, families get smaller as fewer
children die, and income keeps rising.

![When industry begins](img/worlds_takeoff.png)

The date is mostly luck and map. It needs coal, metal, enough people who can read, and a chain of earlier
ideas, all in the same nation. 13 worlds never get there by 2097. So the model says an industrial age is
likely in the end, and that there was nothing special about 1770. It cannot say whether that is true of our
own world, because we only have one.

## How close is this to real history?

![Invented worlds against the real one](img/worlds_vs_real.png)

Lining up year zero with the first steam engine, and with 1770 in the real world:

| Years after steam | Richest large nation, simulated | Britain | United States |
|---|---|---|---|
| 0 | $2,000 | $2,900 | $2,700 |
| 50 | $2,800 | $3,300 | $2,700 |
| 100 | $3,900 | $5,800 | $4,800 |
| 130 | $6,300 | $7,600 | $8,000 |
| 180 | $15,100 | $11,100 | $15,200 |
| 210 | $28,800 | $20,600 | $29,600 |
| 250 | $72,100 | $38,600 | $57,000 |

(The real numbers are read off the record between known years.)

- **Good match:** the leader's path is close to the United States for 210 years. Britain starts richer than
  nearly all simulated leaders, then falls inside their spread after about 100 years. Only the industrial start was tuned to a century of growth, not this path.
- **Too fast later on.** After about 210 years the leader pulls ahead of any real country.
- **The rest catch up too early.** World income after 180 years is $13,000 against a real $4,600. The real world
  had colonies, world wars and decades of closed economies.
- **Too few people.** Population grows 5 times in 250 years. The real world grew 9 times.
- **Health improves too soon.** The model reaches a life expectancy of 49 after 130 years, where the real world
  was at 32. It also starts lower, at 24.

## Who gets rich?

![What the winners had](img/worlds_winners.png)

This looks at 605 nations 50 years before steam, and asks what went with a high rank in income 150 years
after it.

- **Technologies known (0.58), population (0.55), farmland (0.49), literacy and land (0.47)** are the strongest
  signs. These come together: good soil feeds many people, and many people have more ideas.
- **Income before steam (0.40)** matters less than those.
- **Coal and ore (0.39)** help.
- **A long coast is a bad sign (-0.40).** Here it mostly marks small nations on islands with little land. That is an
  explanation we have not tested.
- **Survival is close to random.** About 79% of nations still exist 150 years later. Size helps a little and
  everything else is weak.

The nation that led before steam is still in front 150 years later in 57% of worlds, and in about half after 300.
An early lead is worth a lot, but it is far from safe.

These are links, not causes. The model does make literacy and population produce ideas, so part of the
result was put in by hand.

## How societies affect each other

### Ideas

![How fast ideas spread](img/worlds_ideas.png)

This is the strongest way that societies touch each other. Contact, trade and schooling all carry ideas, and each
gets better with time. In the real world, technologies took about 45 years on average to reach a country after they
were invented, and newer ones went faster ([Comin and Hobijn](https://www.nber.org/papers/w12314)).
The model gives 62 years for steam and 25 for electricity, so it is in the right range.

### Trade

Trade is tiny for most of history: 0.5% of output in ancient times and 3% in the early modern age. It jumps with
steamships and railways to 13%, then to 28% in the modern age.

### War

![Who fights whom](img/worlds_war.png)

- **Distance decides.** 53% to 58% of pairs with a shared border fight within a century. Overseas it is about 10%.
  Part of this is built in: neighbors trust each other less, and most armies cannot cross the sea.
- **Trade does not show.** Pairs that trade a lot fight about as often as pairs that do not trade. This happens even though
  the model has trade calm relations a little.
- **Democracies hardly ever fight each other:** 0.6% a century, against 20% for pairs without a democracy.
  This one was put in as an assumption, so it proves nothing.
- **War fades with each age**, from 54% a century in ancient times to 8% in the modern age and under 1% in the AI
  age. Armies cost more, land matters less, and nuclear weapons scare.

Researchers disagree about trade and peace in the real world. Sources are in
[research/model_checks.md](research/model_checks.md).

![Does attacking pay](img/worlds_conquest.png)

There were about 41,000 wars, most of them short (2 years) and most over territory (79%). Attackers gained land in
72% of them. That is because they pick weak victims: three quarters of the wars had an attacker over five times as strong.
Against an equal, attackers win land in only 5% of wars. Defenders almost never gain land, which is too rare.

## The gap between nations

![The great divergence](img/worlds_gap.png)

- Before steam the richest nation has about 1.7 times the income of the middle one. 150 years after, 2.6 times.
- That first gap then shrinks again, because the middle nation catches up. The spread as a whole keeps
  growing, because some nations are left behind.
- **Inside nations** inequality rises for about 150 years (Gini from 0.43 to 0.53) and then falls to 0.44.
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
slow ones, where three quarters of people still live under a king.

## Does war or trade change the outcome?

![The same worlds without trade and without wars](img/worlds_controls.png)

Each dot compares a world with itself.

- **Without trade**, income in the year 500 is about 11% lower (likely between 1% and 15%). This is the one clear effect.
  Steam comes a middle 72 years later, but that could as well be zero: the likely range is 75 years earlier to
  250 later.
- **Without wars** nothing changes reliably. Some worlds gain a thousand years and others lose one.
- A small change early on sends a world down a different path. That is why single stories about why one nation
  took off should be read with care, and it is probably true of real history as well.

## What to be careful with

- **One nation gets too big.** The largest holds about half of all people by 1000 BC and two thirds at steam. No real
  state came close to that. Empires here do not break up often enough.
- **At most 16 nations exist at a time.** The real world has about 200, so small states are missing.
- The model has no colonies, slavery or religion-driven wars, all of which shaped the real gap between nations.
- Runs are only as good as their rules. Where a result follows from an assumption, the text above says so.
- **A bug found this way:** in an earlier batch, one world of 64 ended with incomes in the quadrillions. A collapsing nation's
  mortgage write-offs fed on themselves. It is fixed and has a test. Extreme worlds are a good way to find such things.
