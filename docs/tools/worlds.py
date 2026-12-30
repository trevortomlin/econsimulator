"""Draws the charts about random worlds: `worlds.py DIR`, with the files of the `worlds` example.

Prints the numbers quoted in docs/worlds.md.
"""
import csv
import sys
from pathlib import Path

import numpy as np

from style import *

SRC = Path(sys.argv[1])
DATA = Path(__file__).resolve().parents[2] / "data"
DICE = np.random.default_rng(1)
STEAM, FIRST = "Steam Power", ["Writing", "Iron Working", "Printing Press", "Steam Power",
                               "Electricity", "Computers", "Machine Learning"]


def table(name):
    """Columns of a CSV file as arrays, numbers where possible."""
    with open(SRC / name) as f:
        rd = csv.reader(f)
        head = next(rd)
        cols = list(zip(*rd))
    out = {}
    for h, c in zip(head, cols):
        try:
            out[h] = np.array([float(x) if x else np.nan for x in c])
        except ValueError:
            out[h] = np.array(c)
    return out


def pick(t, mask):
    return {k: v[mask] for k, v in t.items()}


def record(series, country):
    with open(DATA / "world_long_run.csv") as f:
        rows = [(float(r["year"]), float(r["value"])) for r in csv.DictReader(f)
                if r["series"] == series and r["country"] == country]
    return np.array(sorted(rows)).T


def rank(x):
    """Ranks from 0, where equal values share the average rank."""
    _, back, n = np.unique(x, return_inverse=True, return_counts=True)
    return (np.cumsum(n) - (n + 1) / 2)[back]


def link(x, y):
    """Rank correlation with a 95% interval from resampling."""
    ok = np.isfinite(x) & np.isfinite(y)
    x, y = x[ok], y[ok]
    r = np.corrcoef(rank(x), rank(y))[0, 1]
    b = [np.corrcoef(rank(x[i]), rank(y[i]))[0, 1]
         for i in DICE.integers(0, len(x), (400, len(x)))]
    return r, *np.percentile(b, [2.5, 97.5])


nations, world, pairs, wars, techs = (
    table(f"{n}.csv") for n in ("nations", "worlds", "pairs", "wars", "techs"))
SEEDS = np.unique(world["seed"])
END = world["year"].max()
print("worlds", len(SEEDS), "to", END)

# First year in which anybody in a world knew something.
first = {}
for s, v, y, t in zip(techs["seed"], techs["variant"], techs["year"], techs["tech"]):
    k = (s, v, t)
    first[k] = min(y, first.get(k, np.inf))


def takeoff(variant):
    return np.array([first.get((s, variant, STEAM), np.nan) for s in SEEDS])


OFF = {v: takeoff(v) for v in ("normal", "closed", "peace")}
W = {v: pick(world, world["variant"] == v) for v in OFF}
N = pick(nations, nations["variant"] == "normal")


def one(v, seed, stat):
    m = W[v]["seed"] == seed
    return W[v]["year"][m], W[v][stat][m]


def at(v, seed, stat, year):
    t, x = one(v, seed, stat)
    return np.interp(year, t, x) if t[-1] >= year - 5 else np.nan


def richest(mask):
    """Highest income among nations with at least 2% of the world's people."""
    pop, inc = N["Population"][mask], N["GdpPerHead"][mask]
    big = pop > 0.02 * pop.sum()
    return inc[big].max() if big.any() else np.nan


# --- Long run --------------------------------------------------------------------------------

fig, axes = plt.subplots(1, 2, figsize=(11.5, 5.2))
for ax, stat, title, series in (
        (axes[0], "GdpPerHead", "Income per person, 2011 dollars", "real_gdp_per_head"),
        (axes[1], "LifeExpectancy", "Life expectancy", "life_expectancy")):
    for i, s in enumerate(SEEDS):
        t, x = one("normal", s, stat)
        ax.plot(t[2:], x[2:], color=BLUE, alpha=0.22, lw=1, label="One simulated world" if i == 0 else None)
    ax.plot(*record(series, "WORLD"), color=ORANGE, lw=2.6, label="Real world")
    ax.set_title(title)
    ax.set_xlim(-4000, END)
    ax.set_xticks([-4000, -2000, 0, 1000, 2000], ["4000 BC", "2000 BC", "1 AD", "1000", "2000"])
axes[0].set_yscale("log")
axes[0].set_yticks([1000, 3000, 10000, 30000, 100000], ["$1,000", "$3,000", "$10,000", "$30,000", "$100,000"])
axes[0].legend(loc="upper left")
finish(fig, "worlds_long_run", f"{len(SEEDS)} invented worlds from the stone age to {END:.0f}",
       "World averages. Same rules everywhere. Only the map, the people and luck differ.")

ok = np.isfinite(OFF["normal"])
print("takeoff: share by end", ok.mean(), "quantiles", np.percentile(OFF["normal"][ok], [0, 10, 25, 50, 75, 90, 100]).round())
print("share with takeoff by 1760:", np.mean(OFF["normal"] <= 1760), "by 1900:", np.mean(OFF["normal"] <= 1900))

fig, ax = plt.subplots(figsize=(10, 4.4))
bins = np.arange(-1000, 2101, 100)
ax.hist(OFF["normal"][ok], bins, color=BLUE, rwidth=0.9)
ax.axvline(1770, color=ORANGE)
ax.set_ylim(0, 1.18 * ax.get_ylim()[1])
ax.annotate("Britain, about 1770", (1770, ax.get_ylim()[1]), (-6, -4), textcoords="offset points",
            ha="right", va="top")
ax.set_ylabel("Worlds")
ax.set_xlabel("Year steam power appears")
ax.set_xlim(min(-200, np.nanmin(OFF["normal"]) - 100), 2100)
finish(fig, "worlds_takeoff", "When does industry begin?",
       f"{int((~ok).sum())} of {len(SEEDS)} worlds never get there by {END:.0f}.")

# --- Against the real world, counted from steam power -------------------------------------------

since = np.arange(-250, 331, 5)
paths = {}
fig, axes = plt.subplots(1, 4, figsize=(13, 4.6))
for ax, (stat, title, series, countries) in zip(axes, (
        ("Population", "World population, steam = 1", "population", (("WORLD", ORANGE, "Real world"),)),
        ("GdpPerHead", "Income per person", "real_gdp_per_head", (("WORLD", ORANGE, "Real world"),)),
        ("Leader", "Income of the richest large nation", "real_gdp_per_head",
         (("GBR", ORANGE, "Britain"), ("USA", AQUA, "United States"))),
        ("LifeExpectancy", "Life expectancy", "life_expectancy", (("WORLD", ORANGE, "Real world"),)))):
    v = []
    for s, off in zip(SEEDS, OFF["normal"]):
        if not np.isfinite(off):
            continue
        if stat == "Leader":
            m = N["seed"] == s
            t = np.unique(N["year"][m])
            x = np.array([richest(m & (N["year"] == y)) for y in t])
        else:
            t, x = one("normal", s, stat)
        y = np.interp(off + since, t, x, left=np.nan, right=np.nan)
        v.append(y / np.interp(off, t, x) if stat == "Population" else y)
    v = np.array(v)
    keep = np.isfinite(v).sum(0) >= 10
    lo, mid, hi = np.nanpercentile(v[:, keep], [10, 50, 90], axis=0)
    ax.fill_between(since[keep], lo, hi, color=BLUE, alpha=0.18, lw=0)
    ax.plot(since[keep], mid, color=BLUE, label="Middle of invented worlds")
    for c, color, name in countries:
        t, x = record(series, c)
        if stat == "Population":
            x = x / np.interp(1770, t, x)
        ax.plot(t - 1770, x, color=color, label=name)
        for k in (0, 50, 100, 130, 180, 210, 250):
            print(f"   {stat} +{k}: simulated {np.interp(k, since[keep], mid):.2f} [{np.interp(k, since[keep], lo):.2f}, "
                  f"{np.interp(k, since[keep], hi):.2f}], {name} {np.interp(k, t - 1770, x):.2f}")
    if stat != "LifeExpectancy":
        ax.set_yscale("log")
        ax.yaxis.set_minor_locator(matplotlib.ticker.NullLocator())
        ax.set_yticks(*(([1, 2, 5, 10], ["1", "2", "5", "10"]) if stat == "Population" else
                        ([1000, 3000, 10000, 30000, 100000], ["$1k", "$3k", "$10k", "$30k", "$100k"])))
    ax.set_xlim(-250, 330)
    ax.set_title(title, fontsize=10.5)
    ax.legend(fontsize=8.5, loc="upper left")
    ax.set_xlabel("Years since steam power")
finish(fig, "worlds_vs_real", "Invented worlds against the real one",
       "Real years are counted from 1770. Band: 8 of 10 worlds.")

# --- Spread of ideas -------------------------------------------------------------------------

alive = {}
for s, y, n in zip(N["seed"], N["year"], N["nation"]):
    alive.setdefault((s, n), [y, y])[1] = y
lags = {t: [] for t in FIRST}
tn = pick(techs, techs["variant"] == "normal")
for s, y, n, t in zip(tn["seed"], tn["year"], tn["nation"], tn["tech"]):
    if t in lags:
        lags[t].append(y - first[s, "normal", t])
fig, ax = plt.subplots(figsize=(10, 4.2))
for i, t in enumerate(FIRST):
    v = np.array(lags[t])
    v = v[v > 0]
    lo, a, m, b, hi = np.percentile(v, [10, 25, 50, 75, 90])
    ax.plot([lo, hi], [i, i], color=BLUE, alpha=0.3, lw=4)
    ax.plot([a, b], [i, i], color=BLUE, alpha=0.6, lw=8)
    ax.plot(m, i, "o", color=BLUE, ms=9, mec=PAPER)
    ax.annotate(f"{m:.0f} years", (hi, i), (8, 0), textcoords="offset points", va="center")
    print(f"   lag {t}: median {m:.0f}, 90% {hi:.0f}, n {len(v)}")
ax.set_yticks(range(len(FIRST)), FIRST, color=INK)
ax.invert_yaxis()
ax.grid(axis="y", visible=False)
ax.set_xlabel("Years after the first nation")
finish(fig, "worlds_ideas", "Ideas spread faster and faster",
       "Time until other nations know what the first one found. Dot: middle, thick bar: half, thin bar: 8 of 10.")

# --- What the winners had --------------------------------------------------------------------

# One row per nation shortly before the first takeoff in its world, and its income 150 years later.
rows = []
for s, off in zip(SEEDS, OFF["normal"]):
    if not np.isfinite(off) or off + 150 > END:
        continue
    m = N["seed"] == s
    years = np.unique(N["year"][m])
    a, b = (years[np.argmin(abs(years - x))] for x in (off - 50, off + 150))
    now, then = (pick(N, m & (N["year"] == y)) for y in (a, b))
    for i, n in enumerate(now["nation"]):
        j = np.flatnonzero(then["nation"] == n)
        rows.append([s, n, *[now[k][i] for k in ("Population", "coast", "land", "minerals", "contacts",
                    "TradeShare", "Literacy", "Techs", "GdpPerHead", "Regions", "Gini", "Unrest")],
                    then["GdpPerHead"][j[0]] if len(j) else np.nan, len(j) > 0,
                    then["Regions"][j[0]] if len(j) else 0])
rows = np.array(rows, float)
LABEL = ["Population", "Coast", "Good farmland", "Ore and coal", "Nations known", "Trade share", "Literacy",
         "Technologies", "Income before", "Land held", "Inequality", "Unrest"]
within = rows.copy()
for s in np.unique(rows[:, 0]):
    m = rows[:, 0] == s
    for c in [*range(2, 14), 14]:
        x = rows[m, c]
        good = np.isfinite(x)
        r = np.full(len(x), np.nan)
        r[good] = rank(x[good]) / max(good.sum() - 1, 1)
        within[m, c] = r
print("nations before takeoff", len(rows), "alive 150 years on", rows[:, 15].mean())
fig, axes = plt.subplots(1, 2, figsize=(11, 5), sharey=True)
res = []
for c, name in enumerate(LABEL):
    if np.nanstd(within[:, c + 2]) == 0:
        continue
    res.append((name, link(within[:, c + 2], within[:, 14]), link(within[:, c + 2], rows[:, 15])))
res.sort(key=lambda r: r[1][0])
for k, (ax, title) in enumerate(zip(axes, ("Rank in income 150 years later", "Still exists 150 years later"))):
    for y, r in enumerate(res):
        v, lo, hi = r[k + 1]
        sure = lo > 0 or hi < 0
        ax.barh(y, v, height=0.6, color=(BLUE if v > 0 else RED) if sure else "#b5b5b5")
        ax.plot([lo, hi], [y, y], color=INK, lw=1)
    ax.axvline(0, color=SOFT, lw=1)
    ax.set_title(title)
    ax.grid(axis="y", visible=False)
    ax.set_xlabel("Rank correlation within a world")
axes[0].set_yticks(range(len(res)), [r[0] for r in res], color=INK)
finish(fig, "worlds_winners", "What did the winners have before industry began?",
       f"{len(rows)} nations, 50 years before steam. Line: 95% interval. Gray: not told apart from luck.")
for r in res:
    print("  ", r[0], np.round(r[1], 2), np.round(r[2], 2))

# --- Rich and poor ---------------------------------------------------------------------------

since = np.arange(-300, 301, 10)
gapq, gini, share, count, top = [], [], [], [], []
for s, off in zip(SEEDS, OFF["normal"]):
    if not np.isfinite(off):
        continue
    m = N["seed"] == s
    yy = np.unique(N["year"][m])
    g = {k: [] for k in "gscut"}
    for y in yy:
        q = m & (N["year"] == y) & (N["GdpPerHead"] > 0)
        inc, pop = N["GdpPerHead"][q], N["Population"][q]
        if len(inc) == 0:
            inc, pop = np.array([np.nan]), np.array([1.0])
        g["g"].append(np.std(np.log(inc)) if len(inc) > 2 else np.nan)
        g["s"].append(np.average(N["Gini"][q], weights=pop) if q.any() else np.nan)
        g["c"].append(len(inc))
        g["t"].append(inc.max() / np.median(inc))
    f = lambda v: np.interp(off + since, yy, v, left=np.nan, right=np.nan)
    gapq.append(f(g["g"]))
    gini.append(f(g["s"]))
    count.append(f(g["c"]))
    top.append(f(g["t"]))
fig, axes = plt.subplots(1, 3, figsize=(12, 4.4))
for ax, v, title in zip(axes, (top, gapq, gini), ("Richest nation against the middle one",
                                               "Spread of income between nations", "Inequality inside nations (Gini)")):
    v = np.array(v)
    keep = np.isfinite(v).sum(0) >= 10
    lo, mid, hi = np.nanpercentile(v[:, keep], [25, 50, 75], axis=0)
    ax.fill_between(since[keep], lo, hi, color=BLUE, alpha=0.2, lw=0)
    ax.plot(since[keep], mid, color=BLUE)
    ax.axvline(0, color=ORANGE, lw=1.5)
    ax.set_title(title, fontsize=10.5)
    ax.set_xlabel("Years since steam power first appears")
    print("  ", title, {int(a): round(float(b), 2) for a, b in zip(since[keep], mid) if a % 50 == 0})
finish(fig, "worlds_gap", "The great divergence, and what follows",
       "Line: middle of the worlds. Band: half of them. Orange: steam power.")

# --- War -------------------------------------------------------------------------------------

p = pick(pairs, pairs["years"] > 0)
rate = lambda m: 1 - (1 - p["war"][m].mean()) ** (100 / p["years"][m].mean()) if m.sum() > 30 else np.nan
old = p["techs"] < 22
fig, axes = plt.subplots(1, 3, figsize=(12, 4.3))
trade = [(-1, 1e-6), (1e-6, 0.002), (0.002, 0.01), (0.01, 0.03), (0.03, 9)]
x = np.arange(len(trade))
for off, near, c, name in ((-0.2, 1, BLUE, "Share a border"), (0.2, 0, ORANGE, "Overseas")):
    v = [rate((p["trade"] > a) & (p["trade"] <= b) & (p["border"] == near)) for a, b in trade]
    axes[0].bar(x + off, v, 0.36, color=c, label=name)
    print("   war per century by trade,", name, np.round(v, 2))
axes[0].set_xticks(x, ["None", "Under\n0.2%", "0.2 to\n1%", "1 to\n3%", "Over\n3%"])
axes[0].set_title("Trade, share of the smaller economy", fontsize=10.5)
axes[0].set_ylim(0, 1.3 * axes[0].get_ylim()[1])
axes[0].legend(fontsize=9, ncol=2, loc="upper left")
kinds = [("Neither is a\ndemocracy", p["democracies"] == 0), ("One is", p["democracies"] == 1),
         ("Both are", p["democracies"] == 2)]
late = p["techs"] >= 22
v = [rate(m & late & (p["both_nuclear"] == 0)) for _, m in kinds]
axes[1].bar(range(3), v, 0.55, color=BLUE)
axes[1].set_xticks(range(3), [k for k, _ in kinds])
axes[1].set_title("Government, industrial age, no nuclear pair", fontsize=10.5)
print("   war by democracy", np.round(v, 3), [int((m & late).sum()) for _, m in kinds])
ages = [("Ancient", 0, 8), ("Classical", 8, 13), ("Medieval", 13, 18), ("Early\nmodern", 18, 23),
        ("Industrial", 23, 31), ("Modern", 31, 43), ("AI era", 43, 99)]
v = [rate((p["techs"] >= a) & (p["techs"] < b)) for _, a, b in ages]
axes[2].bar(range(len(ages)), v, 0.6, color=BLUE)
axes[2].set_xticks(range(len(ages)), [a for a, *_ in ages], fontsize=8)
axes[2].set_title("Age", fontsize=10.5)
print("   war by age", np.round(v, 3))
for ax in axes:
    pct(ax)
    ax.grid(axis="x", visible=False)
axes[0].set_ylabel("Chance of a war within a century")
finish(fig, "worlds_war", "Who fights whom?",
       "Every two nations that can reach each other. Trade and shared democracy calm relations by assumption, see the text.")

w = pick(wars, wars["variant"] == "normal")
known = np.isfinite(w["taken_by_attacker"])
won = w["taken_by_attacker"] > w["taken_by_defender"]
lost = w["taken_by_attacker"] < w["taken_by_defender"]
print("wars", len(w["start"]), "ended in peace", known.sum(), "attacker gains", won[known].mean(),
      "defender gains", lost[known].mean(), "median years", np.median(w["years"]))
for c in ("resources", "territory", "rivalry", "faith", "alliance"):
    print("   cause", c, round(float((w["cause"] == c).mean()), 2))
ratio = [1, 1.25, 1.5, 2, 3, 5, 1e9]
res = []
for a, b in zip(ratio, ratio[1:]):
    m = known & (w["strength"] >= a) & (w["strength"] < b)
    res.append((won[m].mean(), 1 - won[m].mean() - lost[m].mean(), lost[m].mean(), m.sum()))
res = np.array(res)
fig, ax = plt.subplots(figsize=(10, 4.4))
left = np.zeros(len(res))
for k, c, name in ((0, BLUE, "Attacker gains land"), (1, "#c9c9c9", "Nobody gains"),
                   (2, ORANGE, "Defender gains land")):
    ax.barh(range(len(res)), res[:, k], left=left, color=c, height=0.66, label=name, ec=PAPER, lw=1.5)
    for y, v in enumerate(res[:, k]):
        if v > 0.06:
            ax.text(left[y] + v / 2, y, f"{v:.0%}", ha="center", va="center",
                    color=PAPER if k == 0 else INK)
    left += res[:, k]
ax.set_yticks(range(len(res)), [f"{t} ({int(n)} wars)" for t, n in zip(
    ["1 to 1.25 times", "1.25 to 1.5", "1.5 to 2", "2 to 3", "3 to 5", "Over 5"], res[:, 3])], color=INK)
ax.invert_yaxis()
pct(ax, "x")
ax.set_ylabel("Attacker's strength")
ax.grid(axis="y", visible=False)
ax.legend(loc="lower center", bbox_to_anchor=(0.5, 1), ncol=3, fontsize=9)
finish(fig, "worlds_conquest", "Does attacking pay?", "Land taken when peace is made.", 0.9)

# --- Governments -----------------------------------------------------------------------------

GOVS = ["Tribal council", "Despotism", "Feudal realm", "Monarchy", "Merchant republic", "Democracy",
        "Authoritarian state", "Command economy"]
grid = np.arange(-3900, END + 1, 100)
mix = np.zeros((len(GOVS), len(grid)))
for j, y in enumerate(grid):
    m = abs(N["year"] - y) < 10.1
    pop = N["Population"][m]
    for i, g in enumerate(GOVS):
        mix[i, j] = pop[N["gov"][m] == g].sum() / pop.sum()
fig, ax = plt.subplots(figsize=(10, 5))
ax.stackplot(grid, mix, colors=SERIES, labels=GOVS, ec=PAPER, lw=0.8)
pct(ax)
ax.set_xlim(grid[0], grid[-1])
ax.set_ylim(0, 1)
ax.set_xticks([-3000, -2000, -1000, 0, 1000, 2000], ["3000 BC", "2000 BC", "1000 BC", "1 AD", "1000", "2000"])
ax.legend(loc="lower center", bbox_to_anchor=(0.5, 1), ncol=4, fontsize=9)
finish(fig, "worlds_governments", "How people are governed",
       "Share of people under each kind of government. A world leaves the count 330 years after its first steam power.", 1.35)
print("   gov at end", dict(zip(GOVS, mix[:, -1].round(2))))

# --- With and without trade and war ----------------------------------------------------------

fig, axes = plt.subplots(1, 4, figsize=(12.5, 4.6))
MEASURES = [("Steam power, years later", None, None), ("Population in the year 500, %", "Population", 500),
            ("Income in the year 500, %", "GdpPerHead", 500), ("Nations in the year 500", "nations", 500)]
for ax, (title, stat, year) in zip(axes, MEASURES):
    for i, (v, c, name) in enumerate((("closed", ORANGE, "No trade"), ("peace", BLUE, "No wars"))):
        if stat is None:
            d = OFF[v] - OFF["normal"]
        else:
            a, b = (np.array([at(k, s, stat, year) for s in SEEDS]) for k in (v, "normal"))
            d = a - b if stat == "nations" else 100 * (a / b - 1)
        d = d[np.isfinite(d)]
        ax.scatter(i + DICE.uniform(-0.16, 0.16, len(d)), d, s=22, color=c, alpha=0.45, lw=0)
        m = np.median(d)
        boot = np.percentile(np.median(d[DICE.integers(0, len(d), (4000, len(d)))], axis=1), [2.5, 97.5])
        ax.plot([i - 0.27, i + 0.27], [m, m], color=INK, lw=2.4)
        ax.annotate(f"{m:+.0f}", (i + 0.3, m), va="center", fontweight="bold")
        print(f"   {title} | {name}: median {m:+.1f} [{boot[0]:+.1f}, {boot[1]:+.1f}] n {len(d)}, share above 0 {np.mean(d > 0):.2f}")
    ax.axhline(0, color=SOFT, lw=1)
    ax.set_xticks([0, 1], ["No trade", "No wars"], color=INK)
    ax.set_xlim(-0.5, 1.65)
    if year:
        ax.set_ylim(max(ax.get_ylim()[0], -100), min(ax.get_ylim()[1], 100))
    ax.set_title(title, fontsize=10.5)
    ax.grid(axis="x", visible=False)
finish(fig, "worlds_controls", "The same worlds without trade, and without wars",
       "Each dot is one world against its normal self. Line: middle. Changes above 100% are cut off.")
for v in OFF:
    print("   takeoff reached", v, np.isfinite(OFF[v]).mean(), "median", np.nanmedian(OFF[v]))

# --- Income, health, inequality and size -----------------------------------------------------

q = (np.arange(len(N["year"])) % 7 == 0) & (N["GdpPerHead"] > 0) & (N["year"] > -3500)
fig, axes = plt.subplots(1, 3, figsize=(12.5, 4.5))
edges = np.geomspace(1200, 90000, 14)
for ax, stat, title in zip(axes, ("LifeExpectancy", "Gini", "FarmShare"),
                           ("Life expectancy", "Inequality (Gini)", "Share of workers on farms")):
    x, y = N["GdpPerHead"][q], N[stat][q]
    ax.scatter(x, y, s=5, color=BLUE, alpha=0.1, lw=0, rasterized=True)
    mid = [(np.sqrt(a * b), np.median(y[(x >= a) & (x < b)])) for a, b in zip(edges, edges[1:])
           if ((x >= a) & (x < b)).sum() > 20]
    ax.plot(*zip(*mid), color=INK, label="Middle")
    ax.set_xscale("log")
    ax.set_xlim(900, 110000)
    ax.set_xticks([1000, 3000, 10000, 30000, 100000], ["$1k", "$3k", "$10k", "$30k", "$100k"])
    ax.xaxis.set_minor_locator(matplotlib.ticker.NullLocator())
    ax.set_title(title, fontsize=10.5)
    ax.set_xlabel("Income per person")
    print("  ", stat, [(int(a), round(float(b), 2)) for a, b in mid])
pct(axes[2])
real = {}
with open(DATA / "world_long_run.csv") as f:
    for r in csv.DictReader(f):
        if r["series"] in ("real_gdp_per_head", "life_expectancy") and r["country"] != "WORLD":
            real.setdefault((r["country"], r["year"]), {})[r["series"]] = float(r["value"])
real = np.array([(v["real_gdp_per_head"], v["life_expectancy"]) for v in real.values() if len(v) == 2])
axes[0].scatter(*real.T, s=26, color=ORANGE, ec=PAPER, lw=0.6, label="Real countries, 1850 to 2019", zorder=3)
axes[0].legend(loc="lower right", fontsize=9)
print("real life points", len(real))
finish(fig, "worlds_development", "What comes with income",
       "Each dot: one nation in one year. Black: middle of all nations at that income.")

print("contacts/trade share by age:")
for name, a, b in ages:
    m = (N["Techs"] >= a) & (N["Techs"] < b)
    print("  ", name.replace("\n", " "), "trade", round(float(np.median(N["TradeShare"][m])), 3), "gdp", round(float(np.median(N["GdpPerHead"][m]))),
          "unrest", round(float(np.median(N["Unrest"][m])), 2), "at war", round(float(N["at_war"][m].mean()), 2))
