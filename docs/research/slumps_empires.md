# Slumps that last, the 1970s, empires, slavery, borrowed medicine and lobbying

What was read before these parts were built, and what is only a judgment. "Read" means the paper or its
abstract was looked at. "Memory" means nobody checked the number for this project.

## Slumps

| Fact | Source | Checked |
|---|---|---|
| US unemployment stayed at 14% or more from 1931 to 1938 (counting relief workers as unemployed) | `data/us_1929.csv` | Data |
| People out of work for long become hard to hire again | General finding on long-term unemployment | Memory |
| A borrowed public dollar adds about 0.8 in ordinary times and about 1.4 in a slump | [policy_effects.md](policy_effects.md) | See there |

In the model:

- **Hard to hire.** When more than about 7% stay out of work beyond the usual, part of the workforce drops out of reach of
  employers. They come back slowly, and faster in a boom.
- **Wary households.** After a banking crisis, when credit is dear or when jobs look unsafe, households put part of
  their income aside. The memory of a banking crisis fades by about 13% a year.
- **Wary firms.** The same memory holds back investment.
- **Room for new money.** In a slump the central bank no longer takes back the money that banks create.
- **A lender of last resort for the state.** When lenders leave a state with its own money in a slump, the central bank pays.

The strengths were found by a computer search over the four US periods. No study gives them.

## The 1970s

| Fact | Source | Checked |
|---|---|---|
| The Fed's unstated inflation target rose from about 1.25% in 1959 to over 8% in the mid to late 1970s, then fell below 2.5% by 2004 | [Ireland 2007](https://nber.org/papers/w12492) | Abstract read |

Ireland's numbers are estimates from a model, not a stated policy. The replay raises the target to 4.5% in 1966, 7% in 1972 and 8.5% in 1974, and brings it
down from late 1979. Energy costs also pass into other prices at once, and unions win raises that chase prices.

## Rivalry between states

| Fact | Source | Checked |
|---|---|---|
| Costly wars pushed some European states to build strong administrations, and pushed weaker ones out | [Gennaioli and Voth](https://cepr.org/publications/dp8699) | Abstract read |

In the model a hostile rival of equal strength speeds up research by up to 20%. The size is a judgment, and it matters a lot: see the
sensitivity table in [experiments.md](../experiments.md).

## Colonies

| Fact | Source | Checked |
|---|---|---|
| One estimate puts the yearly drain from India at 0.9% to 1.3% of its income. The size is disputed | [Overview](https://mises.org/power-market/economics-british-colonialism-india), [Nogues-Marco](https://cepr.org/publications/DP15431) | Summary read |

Land becomes a colony when a more advanced seafaring nation takes it and it does not touch the homeland, or when settlers there are
fewer than the natives. The usual tribute is 8% of colonial incomes before radio and 4% after. That is far above the India estimate, because it
also stands for land taken, forced work and monopoly prices. Colonies get less schooling. After radio they want out, sooner where people can
read.

## Slavery

| Fact | Source | Checked |
|---|---|---|
| British places with more slavery wealth industrialized faster | [Heblich, Redding and Voth](https://cep.lse.ac.uk/pubs/download/cp655.pdf) | Summary read |
| Sugar added about 1% to 4% of British income | [Journal article](https://www.cambridge.org/core/product/DBB1225FF928C09689B3EEFCA8F66C55/core-reader) | Search summary |
| African regions that lost more people to the slave trades are poorer today | Nunn | Memory |
| About 15% of the people shipped died at sea | Slave voyage records | Memory |

Captives of war are enslaved where the law allows it. Seafaring nations also take people from weaker coasts. Owners get half of what
enslaved workers earn. Those regions have less schooling and more unrest, and raided regions lose people, roads and calm. By default
the law ends slavery between steam and electricity.

## Medicine that travels

| Fact | Source | Checked |
|---|---|---|
| Life expectancy in poor countries rose from about 40 to over 60 in the decades after 1940, mostly through medicine from outside | [Acemoglu and Johnson](https://www.nber.org/system/files/working_papers/w12269/w12269.pdf) | Search summary |

In the model up to 70% of the best known medicine reaches other nations, by about 4% of the gap a year. It is faster
where ships, wires and open borders connect them.

## Owners and AI politics

| Fact | Source | Checked |
|---|---|---|
| A wealth tax point drove about 2% of wealthy Scandinavian taxpayers away, and lowered investment by 0.07% | [Jakobsen and others](https://www.nber.org/papers/w32153) | Abstract read |
| High company taxes move profits abroad on paper | General finding on tax havens | Memory |

Because the first number is so small, wealth does not flee in the model. Three other things happen once AI exists: owners weaken taxes on
wealth, compute and automation the larger their share of income is, limits on campaign money and angry voters push back, and strong
unions slow automation while many are out of work. All three sizes are judgments.
