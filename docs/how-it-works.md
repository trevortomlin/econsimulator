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
   hex, and peace hands over regions.
2. **Nature.** Harvests, droughts, disease, warming.
3. **Production.** Firms hire at the going wage and make goods. Wages rise where workers are scarce.
   The jobless need time to find work.
4. **Trade.** Goods flow to where they cost more, after freight, tariffs, distrust and war risk. Modern
   buyers also want some foreign makes of what is already made at home.
5. **Markets.** People and firms buy, prices follow stocks and demand, wages are paid, banks lend, firms
   invest, grow or go bankrupt.
6. **The state.** Taxes come in, programs are paid, the rest is borrowed. The central bank sets a rate,
   buys bonds and steps in during a panic.
7. **People.** Births, deaths, schooling, moving, unrest, reform and revolution.

## Rules that never bend

- **Money is not lost.** All money that people, firms and states hold equals what central banks and banks
  have issued. The tests check this in every kind of world.
- **The same seed and decisions give the same history**, on any number of threads. So two runs that differ in one
  law differ only because of that law.
- **Nothing reads the future.** Governments, firms and people act on what they have seen.

## How a slump works

Nobody scripts a recession. A shock (a crash, bank losses, an oil price) lowers confidence. People hold on to
cash, stock piles up, firms cut jobs, and joblessness lowers confidence again. Prices fall, which makes debts
heavier. Loans go bad, banks fail, depositors run. It ends when rates fall, stocks run down, the state
spends, or debts are written off.

## Government

There are 276 policies, each one number, so any of them can be changed at any date and replayed. Governments set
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
tasks. All eight assumptions can be changed, because nobody knows them. Clean energy and rockets get cheaper
the more is built. Brain implants and slower aging are optional.

## Where things are

| File | What is in it |
|---|---|
| `world.rs` | Setup and the main step |
| `economy.rs` | Production, jobs, prices, firms, banks, money |
| `credit.rs` | Mortgages, house prices, bank runs, confidence, shocks |
| `society.rs` | State budgets, births, moving, unrest, reform, research |
| `relations.rs` | Exploration, settlement, trade, war, hazards |
| `policy.rs`, `rules.rs` | All policies, and what each law does |
| `history.rs` | Replays of real periods and their scores |
| `local.rs`, `america/` | America in detail |
| `future.rs` | Clean energy, space, implants, aging |
| `experiments.rs` | Economic models, what-ifs and 87 law changes |
| `timeline.rs` | Branching history, saving and loading |

All in `crates/sim/src`. `crates/sim/examples` has the programs behind the results, and
`crates/sim/tests` the tests.
