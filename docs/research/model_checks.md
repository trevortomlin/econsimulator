# Notes behind the last round of model checks

Research date: 29 December 2026. Covers the changes made while closing the gaps in the replays, and what
the random worlds in [../worlds.md](../worlds.md) are compared with.

**[S]** read in a search result, not in the paper itself. **[M]** from memory, not checked.
**[J]** judgment.

## Jobs, rates and taxes

- After a recession, joblessness falls by about a tenth of its level a year, whatever caused the slump [S,
  [Hall and Kudlyak](https://nber.org/papers/w28111)]. The model used to rehire at once. Search now takes time.
- The central bank before 1979 raised rates by less than inflation rose, and by more after it [S,
  [Clarida, Galí and Gertler](https://www.nber.org/papers/w6442),
  [a later check](https://mpra.ub.uni-muenchen.de/95590/1/MPRA_paper_95590.pdf)]. The postwar replay
  follows that. How strongly is a judgment [J].
- People work a little less when they keep less of the last dollar earned. The model uses an elasticity of 0.24
  [S, Budget Office: [labor supply](https://www.cbo.gov/system/files/2026-06/62267-Labor-Supply.pdf),
  [earlier review](https://www.cbo.gov/publication/43675)].

## 2008 and the debt

- Subprime loans were a small part of all mortgages [S,
  [NYU Stern](https://w4.stern.nyu.edu/sternbusiness/spring_2008/subprime.html)]. The size of the shock (6% of
  loans over two years) is set by hand [J].
- The Budget Office treats debt held by the public as the number that matters for markets. Gross debt also counts
  what the government owes itself [S,
  [primer](https://webarchive.library.unt.edu/web/20201218004315/https://www.cbo.gov/system/files/2020-03/56165-CBO-debt-primer.pdf)].
  The model only has debt held by others, so the replay is now scored against that series. The change of
  target alone took the typical gap from about 34 to 21 points of GDP. Better behavior did the rest.

## How fast ideas spread

- Countries took up new technologies about 45 years after their invention on average, with wide
  differences, and newer ones faster (166 countries, 15 technologies) [S,
  [Comin and Hobijn](https://www.nber.org/papers/w12314),
  [slides](https://m.nber.org/conferences/2009/EGCs09/hobijn.pdf),
  [WIPO](https://www.wipo.int/edocs/pubdocs/en/wipo-pub-econstat-wp-91-en-how-do-new-technologies-diffuse.pdf)].

## War, trade and democracy

- Pairs of democracies, and pairs that trade a lot, had fewer military disputes from 1885 to 1992 [S,
  [Oneal and Russett](https://www.cambridge.org/core/journals/world-politics/article/abs/kantian-peace-the-pacific-benefits-of-democracy-interdependence-and-international-organizations-18851992/0BBD01FABBCAC18888792829960BEDD6)].
  A [1996 study](https://econpapers.repec.org/RePEc:sae:joupea:v:33:y:1996:i:1:p:11-28) of 1950 to 1985 found the
  same for trade, most of all between neighbors [S].
- This is disputed. Critics argued that the effect of trade fades once statistical problems are fixed, and
  [Gartzke](https://pages.ucsd.edu/~egartzke/publications/gartzke_isq_00.pdf) contests part of the effect of
  democracy [S].
- In the model both calm relations by assumption, so its worlds cannot settle this argument.

## Long-run income and population

- Real incomes per person are from the Maddison Project
  ([Our World in Data](https://ourworldindata.org/grapher/gdp-per-capita-maddison)). The series used are in
  `data/world_long_run.csv` with their sources.
- The start of the real industrial age is set at 1770 for the comparison [J].
