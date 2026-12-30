# How the model works

Two crates. `crates/sim` is the model and has no graphics. `crates/app` draws it and lets you change
things. The model depends on three libraries: rayon (threads), serde and postcard (saves).

## The world

- A generated hex map, 100 by 50 for invented worlds, with terrain, rivers, climate and deposits of ore,
  coal, oil and precious metal. Hexes are grouped into regions, regions belong to nations.
- Each region has five groups of people: laborers, skilled, clerical, professional and owners. A group has
  a size, money, shares, income, food and a living standard. People move between groups and regions
  when it pays, and learn when there are schools.
- Up to about 10,000 individual firms in nine sectors: food, wood, metal, energy, manufactures,
  machinery, services, knowledge work and compute. Each has capital, workers, stock, cash and a loan.
- Banks lend to firms, homeowners and the state, and can fail.
- 51 technologies from pottery to fusion. Each needs earlier ones, ideas and people who can read.

## One step

A step is a year at first, a quarter after steam power and a month after mass production.

1. **Between nations.** Explorers find land, settlers claim it, relations drift, wars start, fronts move hex by
   hex, and peace hands over regions. Alliances form and are called upon, leaders come and go, faiths spread, and
   rebels fight their own states.
2. **Nature.** Harvests, droughts, disease, warming, and rarer things such as volcanoes and solar storms.
3. **Production.** Firms hire at the going wage and make goods. Wages rise where workers are scarce.
   The jobless need time to find work.
4. **Trade.** Goods flow to where they cost more, after freight, tariffs, distrust and war risk. Modern
   buyers also want some foreign makes of what is already made at home. In invented worlds, foreign parts, tools and rivals
   raise productivity, and a long autocracy lowers it.
5. **Markets.** People and firms buy, prices follow stocks and demand, wages are paid, banks lend, firms
   invest, grow or go bankrupt.
6. **The state.** Taxes come in, programs are paid, the rest is borrowed. The central bank sets a rate,
   buys bonds and steps in during a panic.
7. **People.** Births, deaths, schooling, moving, unrest, reform and revolution.

## Faith, war, revolt and chance

Invented worlds make their own trouble. Replays of real history take theirs from the record, so none of this touches them.

- **Faith.** Up to five organized religions, each with its own zeal, tolerance and love of schooling. They spread along
  borders and trade routes, split (more often after printing), and lose people where life is rich and schooled. A
  state can back one and forbid the others. Minorities then convert or rebel, and nations of rival faiths trust each other less.
- **Leaders** differ in age, skill, calm and taste for war. Hard times bring harder ones. They die, lose elections, get shot or
  are toppled, and their pet projects sometimes fail.
- **Alliances** grow from shared enemies, faith and type of rule. When a war starts each ally decides whether to come, and then *their*
  allies decide. A war that draws in at least half of all nations and 60% of world output counts as a world war. The survivors found a
  peace league, whose pull fades over decades.
- **What starts wars:** bad relations, a neighbor that looks weak, border clashes, assassinations blamed on a rival, faith, and leaders
  who misjudge the odds. Nuclear powers rarely fight each other, and every such war can end in nuclear strikes. Their soot cools the world.
- **Rebellions** are civil wars that last. Peasants, workers, separatists or believers rise where anger is high and the state is weak, foreign
  rivals arm them, and they end crushed, settled, independent or in power.
- **People are not calculators.** Crazes push up confidence until they crash, fear jumps borders, riots spread to the next region, and
  moods swing without a reason.

Five sliders under **Faith and war** scale all of it from 0 to 5, and 29 events can be set off by hand.
`cargo run --release -p econ-sim --example turmoil` counts how often things happen, to compare with real rates.

## Empires, slavery, rivals and borrowed cures

Also only in invented worlds. Sources and sizes are in [research/slumps_empires.md](research/slumps_empires.md).

- **Rivalry.** A hostile neighbor of equal strength speeds up research, so war has an upside next to its costs.
- **Colonies.** Land taken overseas by a more advanced seafaring nation becomes a colony. It pays tribute, gets fewer schools and is
  angrier. The policy "Rule over colonies" sets how hard it is squeezed. After radio colonies want out.
- **Slavery.** Where the law allows it, captives of war are enslaved and seafaring nations ship people from weaker coasts. Owners take half
  their pay. Slavery fades between steam and electricity, or sooner if the law ends it.
- **Medicine travels** ahead of wealth, along ships, wires and open borders.
- **Nations.** People of another culture put up with foreign rule until most of them can read. That is what breaks up empires after steam.

Once AI exists, in America too, owners use part of their gains to weaken taxes on wealth, compute and automation. Limits on campaign money and
angry voters hold them back. Strong unions strike against machines while many are out of work.

## Rules that never bend

- **Money is not lost.** All money that people, firms and states hold equals what central banks and banks
  have issued. The tests check this in every kind of world.
- **The same seed and decisions give the same history**, on any number of threads. So two runs that differ in one
  law differ only because of that law.
- **Nothing reads the future.** Governments, firms and people act on what they have seen.

## How a slump works

Nobody scripts a recession. A shock (a crash, bank losses, an oil price) lowers confidence. People hold on to
cash, stock piles up, firms cut jobs, and joblessness lowers confidence again. Prices fall, which makes debts
heavier. Loans go bad, banks fail, depositors run. After a banking crisis households and firms stay careful for years, and people who are out
of work for long become hard to hire. It ends when rates fall, stocks run down, the state
spends, or debts are written off.

## Government

There are 282 policies, each one number, so any of them can be changed at any date and replayed. Governments set
them on their own by type and situation until you take one over. 209 of them are laws and programs
in one table, `crates/sim/src/rules.rs`: what the rule touches, how strongly, how many years it takes, and
whether the size comes from a study or is a judgment. 33 have a study behind the size.

## America

The start in 2025 adds what a generated nation does not have: eight groups of states with their own housing
markets and budgets, a power system with real plants and queues, Congress and elections, people by single year
of age, health insurance, student debt, Social Security and six trading partners. See
`crates/sim/src/local.rs` and `crates/sim/src/america/`.

## AI and other future technology

AI is a share of tasks that machines can do, by occupation and sector. It rises over time towards a ceiling.
Firms use it when compute costs less than wages. It needs energy and capital, and creates some new human
tasks. What a machine earns goes to its owner, unless you let competition pass some of it on. All nine assumptions can be changed, because nobody knows them. Clean energy and rockets get cheaper
the more is built. Brain implants and slower aging are optional.

## Where things are

| File | What is in it |
|---|---|
| `world.rs` | Setup and the main step |
| `economy.rs` | Production, jobs, prices, firms, banks, money |
| `credit.rs` | Mortgages, house prices, bank runs, confidence, shocks |
| `society.rs` | State budgets, births, moving, unrest, reform, research |
| `relations.rs` | Exploration, settlement, trade, war, hazards |
| `turmoil.rs` | Faith, leaders, alliances, world wars, rebellions, crazes, rare disasters |
| `empire.rs` | Colonies, slavery, rivalry, medicine that travels |
| `guess.rs` | Every strength that no source pins down, in one table |
| `scenarios.rs` | 80 ready-made stories, and the program behind stories of your own |
| `fast.rs` | Quick powers for whole lists of numbers |
| `policy.rs`, `rules.rs` | All policies, and what each law does |
| `history.rs` | Replays of real periods and their scores |
| `local.rs`, `america/` | America in detail |
| `future.rs` | Clean energy, space, implants, aging |
| `experiments.rs` | Economic models, what-ifs and 87 law changes |
| `timeline.rs` | Branching history, saving and loading |

All in `crates/sim/src`. `crates/sim/examples` has the programs behind the results, and
`crates/sim/tests` the tests.

## How much rests on guesses

29 strengths have no source. They sit in one table, `guess.rs`, so that a program can shake all of them at once and count which conclusions
survive. The result is in [experiments.md](experiments.md#which-conclusions-survive).
