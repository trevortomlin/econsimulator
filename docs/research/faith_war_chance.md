# Faith, war, rebellion, chance and AI pay

Facts behind `turmoil.rs`, the scenarios and the change to AI pay. Unless a line says otherwise, the figure was read in a
search summary or an abstract, not checked in the full paper.

## Wars

| Fact | Used for | Source |
|---|---|---|
| Wars with more than two sides almost never happen without alliances | Allies are the only way a third nation joins | [Alliances as a necessary condition of multiparty wars](https://experts.illinois.edu/en/publications/alliances-as-a-necessary-condition-of-multiparty-wars/) |
| About 40% of large wars from 1823 to 2003 had more than two sides | Check on how often allies keep their word | [arXiv 1405.6400](https://arxiv.org/pdf/1405.6400.pdf) |
| 121 of 1,763 wars in one encyclopedia (7%) are listed as religious | Check on the share of wars over faith | [Holt's count](https://apholt.com/2018/12/26/counting-religious-wars-in-the-encyclopedia-of-wars/) |
| Killing an autocrat raises the chance of a move to democracy by 13 points | `TYRANT_SHOT` | [Jones and Olken, NBER 13102](https://www.nber.org/papers/w13102) |

Judgments without a source: how much misjudged odds matter, the chance that a nuclear power uses its weapons, and how
long a peace league is trusted.

## Rebellion

- About 2.3 civil wars a year have started worldwide since 1945. Poverty and weak states explain them better than
  ethnic or religious mix ([Fearon and Laitin 2003](https://cpi.stanford.edu/_media/pdf/Reference%20Media/Fearon%20and%20Laitin_2003_Conflict,%20War,%20and%20Instability.pdf)).
  With about 150 countries that is 1.5 per nation and century. The model uses weak rule and low development for the same reason.

## Coups and autocracy

Countries that turn democratic are about 20% richer after 25 years (Acemoglu, Naidu, Restrepo and Robinson 2019, *Democracy Does Cause
Growth*; quoted from memory, not checked). `AUTOCRAT` = 0.17 takes that away again over about 20 years. Before this was added, a coup made
a modern nation about 11% richer after 25 years, because its rulers held down pay and spending and nothing held back growth.

## Nature

- Cold spells in Europe from 1500 to 1800 went with poor harvests, unrest and war
  ([Zhang and others 2011](https://biotech.law.lsu.edu/climate/docs/PNAS-2011-Zhang-1104268108.pdf)).
- The eruptions around 540 began the coldest decades of the last two thousand years
  ([Harvard Gazette](https://news.harvard.edu/gazette/story/2016/02/long-ago-freeze-carries-into-the)).
- The rates of floods, storms, fires, pests and solar storms are judgments.

## What closing the borders costs

A nation that spends less at home gains from foreign parts, tools and rivals. With many sectors and traded parts, the average gain from
trade is 34.6% in one survey, against a few percent in the simplest model
([Costinot and Rodriguez-Clare](https://www.nber.org/system/files/working_papers/w18896/w18896.pdf)). `TRADE_GAIN` = 0.8 lies between.
Before this was added, closing all borders in a modern world raised income by about 10% in 25 years, which was wrong.

## Pay when machines do the work

- In task-based theory a task taken over by a machine earns its income for the owner of the machine. Displaced tasks explain 50% to 70% of the
  change in American wage gaps over four decades
  ([Acemoglu and Restrepo](https://economics.mit.edu/sites/default/files/2022-10/Tasks%20Automation%20and%20the%20Rise%20in%20US%20Wage%20Inequality.pdf)).
- Wages can rise or collapse, depending on whether automation outruns new capital
  ([Korinek and Suh](https://www.nber.org/papers/w32255)).
- The model used to hand 40% of what machines earned back to workers. Nothing in the research supports that share, so the default is now 0%.
  It can be set under "Gains kept by owners".
- We also tried making office AI a direct substitute for manual work (elasticity 1.4 to 2.5 in place of 0.5). Office pay then rose
  several times over, which makes no sense, so this was dropped.
