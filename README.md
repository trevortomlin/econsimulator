# Economy simulator

A simulated world economy on a hex map, from stone age farming to AI, written in Rust. Nations explore,
trade, fight, invent, tax, borrow and collapse. You can rewind to any year, change a law, and compare the new
history with the old one.

![The app: America in 2045](docs/img/app_america.png)

Every person belongs to a group with money, work and needs. Every firm hires, sets prices, borrows and can go
bankrupt. Booms, bank runs, revolutions and industrial ages come out of the rules, not out of a script.

It was built to answer four kinds of questions:

| Question | Results |
|---|---|
| Can it repeat the past? Real US policies and shocks, 1870 to 2024, and four other countries | [How closely it matches](docs/replays.md) |
| Where is America heading? 87 law changes and 300 futures to 2060 | [America to 2060](docs/america.md) |
| What do AI, world wars, revolts, faith, empires and disasters do? 80 stories, 24 worlds each | [Scenarios](docs/scenarios.md) |
| What do societies have in common? 64 random worlds over 6,000 years | [Invented worlds](docs/worlds.md) |

There is also a page of [what-if experiments](docs/experiments.md) (no New Deal, no Fed, laissez-faire, state
planning, climate, space), with a test of which conclusions survive when the guesses are wrong, and one on [how the model works](docs/how-it-works.md).

## What came out

### America to 2060

![Public debt in 300 futures](docs/img/us_debt.png)

- People very likely get richer: income per person is about 41% higher in 2055, between 4% and 89% in nine of ten futures.
- Debt very likely keeps climbing, to about 144% of GDP in 2055 (Budget Office: 172%). A debt crisis comes in 10% of futures.
- Building more of everything (homes, power, fewer permits) adds 16% to income. No other single change does as much.
- If AI takes over office work, income rises 47% but average pay only 2%, because the owners of the machines keep the gains. A basic income works only if taxes pay for it.

![Which law changes matter](docs/img/us_laws.png)

More in [docs/america.md](docs/america.md).

### Wars, revolts, faith and machines: 80 scenarios

![The app: a world war against the same world at peace](docs/img/app_war.png)

- If AI takes office work, displaced people hold manual pay flat for 15 years. Pay falls hard (manual -42%) only when robots take that work too.
- Whether owners or competition get the gains decides more than the technology: average pay ends 3% or 39% higher.
- A nuclear world war costs 13% of income and one person in ten. A coup costs workers 30% of their pay within 25 years.
- Colonies add people and unrest, but no clear gain in income per person.
- Most shocks fade within a generation. Climate damage, closed borders and repeated coups do not.

More in [docs/scenarios.md](docs/scenarios.md).

### 64 random worlds

![Income and life expectancy in 64 worlds](docs/img/worlds_long_run.png)

- For about 5,000 years people get more numerous but not richer. Then industry starts, and income multiplies within
  two centuries. 35 of 64 worlds get there by 2097, in a middle year of 1752.
- Run the same worlds without wars, and 63 of 64 get there, about 450 years earlier. That holds even though rivals now
  push each other to invent.
- Ideas spread faster every age: iron took 550 years to reach the middle nation, computers 4.
- World wars come about once in 160 years once ships and alliances exist, and get rarer with nuclear weapons.
- The gap between nations opens about 150 years after steam and is still growing 300 years after.

![Invented worlds against the real one](docs/img/worlds_vs_real.png)

The richest nation starts slower than Britain or the United States and has caught up with Britain after 250 years. The rest of the simulated
world catches up earlier than the real one did. More in [docs/worlds.md](docs/worlds.md).

### The past, replayed

![Unemployment, simulated and real](docs/img/replay_unemployment.png)

The replays get the start of 1929, 1982, 2008 and 2020 about right, and war debt and long-run growth too. The Depression now lasts
for years but still ends too early, and 1982 is over within one. The recession of 1975 is missing, and the 1970s have only about two thirds of
their inflation.

![Four countries the model was not adjusted on](docs/img/replay_abroad.png)

The model was adjusted on the United States only, so other countries are the fair test. Britain and Germany between the wars come out
roughly right. Japan after 1985 and Russia after 1989 do not. All scores are in [docs/replays.md](docs/replays.md).

## Run it

You need [Rust](https://rustup.rs). It was built with version 1.99, older ones are not tested.

    git clone https://github.com/trevortomlin/econsimulator
    cd econsimulator
    cargo run --release

Always use `--release`. A debug build is far too slow. It has only been tried on Linux.

| Option | Meaning |
|---|---|
| `--start stone\|industrial\|modern\|ai` | Which age to begin in |
| `--history gilded\|depression\|postwar\|recent\|today` | Replay a period of US history, or start in America in 2025 |
| `--seed N` | Another world |
| `--preset 0..4` | How AI develops |
| `--run-to YEAR` | Run ahead before showing the window |
| `--story NAME` | Play a scenario, such as `--story "World war"` |
| `--build` | Open the scenario builder and run it |
| `--demo` | One AI future three times with different policies |

Without a window (seed, start, end year, AI preset, rows):

    cargo run --release -p econ-sim --bin headless -- 1 ai 2070 2

[docs/README.md](docs/README.md) has the commands behind every table and chart.

## Using the app

![Policies](docs/img/app_policies.png)

- Space plays and pauses. Drag the bar under the buttons to rewind. Click the map to pick a nation, drag to pan,
  scroll to zoom.
- **Policies** has 282 sliders with a search box. Governments decide for themselves until you move one, and "auto"
  gives it back. Hover over a slider to see who decides on it, what it does here, and whether its strength comes from a
  study or is a guess. There are ready-made sets such as laissez-faire, gold standard, Nordic and state planning.
- Changing anything in the past starts a new branch and keeps the old one. **Compare** and the charts show them together.
- **History** sets off shocks: a market crash, bank losses, an energy crisis, a pandemic. In a replay it shows how well the
  run matches the record. In America it offers 87 law changes.
- **Future** sets how fast AI improves, what it costs and who owns it, and also climate damage, clean energy, space, brain
  implants and long life.
- **Faith and war** shows religions, alliances, wars and rebels, sets how much chance matters, and sets off any of 29 events.
- **Scenarios** plays one of 80 stories in its own world, next to the same world where it does not happen.
- **Your own** builds a scenario from laws, events and shocks, runs it in several worlds at once with and without your changes, and draws the difference.
- **America** (only with `--history today`) shows Congress, state budgets, people, health insurance and tariffs. With
  "Congress must pass laws" your changes wait for votes.
- Save writes `saves/world.sav`.

![The scenario builder](docs/img/app_builder.png)

![A replay next to the record](docs/img/app_replay.png)

## What is in it

- About 5,000 hexes, up to 24 nations, five groups of people in each region, and up to about 10,000 firms in nine sectors
- 51 technologies from pottery to fusion
- 282 policies, of which 209 are laws and programs. 33 of those have a size that rests on a study or official figure
- Banks, mortgages, bank runs, central banks, gold and paper money. Money is never lost: the tests check it at every step
- Wars, alliances, world wars, nuclear weapons, peace deals and a peace league
- Colonies, tribute, slavery and rivalry between states. Medicine that reaches poor nations before wealth does
- Religions that spread, split and quarrel. Leaders who differ, misjudge, die and get shot
- Rebellions by peasants, workers, separatists and believers, coups and revolutions
- Crazes, crashes, fear and riots that spread. Volcanoes, plagues, cold centuries, floods, solar storms
- Trade routes, migration, culture
- Owners who lobby against taxes on machines, and unions that strike against them
- For America: 8 groups of states, housing and power markets, Congress, ages, health insurance, Social Security, tariffs
- The same seed and the same decisions always give the same history

## How far to trust it

Use it to compare choices, not to forecast numbers. The main limits:

- **Most law effects are guesses about size.** 33 of 209 rest on a source. No study measures what AI rules do.
- **Slumps still end too early**, and a borrowed dollar does too little in a slump (0.56 of output, studies find about 1.4).
  So cutting spending looks too cheap.
- **Tax rises look too good.** The harm from high taxes is weak and the gain from low debt is strong.
- **The inflation of the 1970s is too low** (about 6% a year from 1973 to 1980, real 8.9%).
- **It fails for Japan after 1985 and Russia after 1989.** It has no firms that keep people on in bad times, and no way to show a whole economic order falling apart.
- **Household debt is off by 12 points** of income and labor share by 6. Public debt in 2024 ends at 72% of GDP, really 96%.
- **In invented worlds one nation often holds half of all people** from about 150 years after steam.
- **Wars, faith, empires and disasters are sized by judgment.** Colonies and slavery have little effect on income here, and historians disagree about how much they had.
- Some conclusions hang on guesses. [This table](docs/experiments.md#which-conclusions-survive) shows which.
- Small laws move income by less than the luck between runs, so many of the 87 changes cannot be told from zero.
- The American replays are not a clean test, because the model was adjusted while looking at them.

## Tests

    cargo test --release

55 tests check that the books balance, that history repeats exactly, that saves reload, and that the results stay near the
record and official forecasts.

## License

The code is under the [MIT license](LICENSE). The figures in `data/` come from public sources named in each row and
belong to those sources.
