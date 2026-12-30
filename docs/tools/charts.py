"""Draws the replay, experiment and America charts: `charts.py RESULTS_DIR`.

RESULTS_DIR holds replay.csv, abroad.csv, sens_*.csv, the tables whatif.md, models.md and future.md, and the folder am/
with the files of the `america` example. docs/README.md lists the commands.
"""
import csv
import re
import sys
from pathlib import Path

import numpy as np

from style import *

SRC = Path(sys.argv[1])
DATA = Path(__file__).resolve().parents[2] / "data"
PERIODS = {"gilded": "1870 to 1913, before the Fed", "depression": "1925 to 1945, Depression and war",
           "postwar": "1948 to 1999, postwar", "recent": "2000 to 2024, 2008 and COVID"}


# --- Replays ---------------------------------------------------------------------------------

def replays(name):
    """Per period and series: years, real values and simulated values [seed, year]."""
    raw = {}
    with open(SRC / name) as f:
        for r in csv.DictReader(f):
            raw.setdefault((r["period"], r["series"]), {}).setdefault(int(r["seed"]), []).append(
                (int(r["year"]), float(r["real"]), float(r["simulated"])))
    out = {}
    for k, seeds in raw.items():
        t = np.array([seeds[s] for s in sorted(seeds)])
        out[k] = t[0, :, 0], t[0, :, 1], t[:, :, 2]
    return out


REPLAY = replays("replay.csv")
ABROAD = replays("abroad.csv")


def compare(name, series, title, note, share=True, label=None, log=False):
    have = [p for p in PERIODS if any((p, s) in REPLAY for s in series)]
    rows = (len(have) + 1) // 2
    fig, axes = plt.subplots(rows, 2, figsize=(10, 3.1 * rows + 0.8), squeeze=False)
    for ax in axes.flat[len(have):]:
        ax.axis("off")
    for ax, p in zip(axes.flat, have):
        years, real, sim = REPLAY[next((p, s) for s in series if (p, s) in REPLAY)]
        lo, mid, hi = np.percentile(sim, [10, 50, 90], axis=0)
        ax.fill_between(years, lo, hi, color=BLUE, alpha=0.18, lw=0)
        ax.plot(years, mid, color=BLUE, label="Simulated, middle of 20 worlds")
        ax.plot(years, real, color=ORANGE, label="Record")
        ax.set_title(PERIODS[p])
        ax.xaxis.set_major_locator(matplotlib.ticker.MaxNLocator(6, integer=True))
        if share:
            pct(ax)
        if log:
            ax.set_yscale("log")
            ax.yaxis.set_major_formatter(matplotlib.ticker.ScalarFormatter())
            ax.yaxis.set_minor_locator(matplotlib.ticker.NullLocator())
            ax.set_yticks([v for v in (50, 75, 100, 120, 140, 200, 300, 400, 600, 800)
                           if v < ax.get_ylim()[1] and v > ax.get_ylim()[0]])
        if label:
            ax.set_ylabel(label)
    axes.flat[0].legend(loc="best", fontsize=9)
    finish(fig, name, title, note)


BAND = "Shaded: 8 of 10 simulated worlds."
compare("replay_income", ["real_gdp_per_head"], "Income per person: simulated against the record",
        f"First year of each period = 100. {BAND}", False, log=True)
compare("replay_unemployment", ["unemployment"], "Unemployment: simulated against the record", BAND)
compare("replay_inflation", ["cpi_inflation"], "Inflation: simulated against the record", BAND)
compare("replay_debt", ["debt_held_by_public_to_gdp", "debt_to_gdp"],
        "Public debt to GDP: simulated against the record",
        f"Debt held by the public from 2000, gross debt before. {BAND}")

NAMES = {"real_gdp_per_head": "Income per person", "unemployment": "Unemployment",
         "price_level": "Price level", "cpi_inflation": "Inflation", "policy_rate": "Interest rate",
         "investment_to_gdp": "Investment", "debt": "Public debt",
         "household_debt_to_gdp": "Household debt", "gini": "Inequality (Gini)",
         "labor_share": "Labor share"}


def scorecard():
    together = np.full((len(NAMES), 4), np.nan)
    gap = np.full((len(NAMES), 4), np.nan)
    for (p, s), (years, real, sim) in REPLAY.items():
        key = "debt" if s.startswith("debt") else s
        i, j = list(NAMES).index(key), list(PERIODS).index(p)
        gap[i, j] = np.median(np.sqrt(((sim - real) ** 2).mean(1)))
        if len(years) > 5 and (np.diff(years) == 1).all():
            together[i, j] = np.median([np.corrcoef(np.diff(real), np.diff(x))[0, 1] for x in sim])
    fig, axes = plt.subplots(1, 2, figsize=(10, 5.4), sharey=True)
    axes[0].imshow(together, cmap=DIVERGING, vmin=-1, vmax=1, aspect="auto")
    # Each row is colored by its own largest gap, because the units differ.
    axes[1].imshow(gap / np.nanmax(gap, axis=1, keepdims=True), cmap=SEQUENTIAL, vmin=0, vmax=1.7,
                   aspect="auto")
    index = {"real_gdp_per_head", "price_level"}
    for i, s in enumerate(NAMES):
        for j in range(4):
            if not np.isnan(together[i, j]):
                axes[0].text(j, i, f"{together[i, j]:+.2f}", ha="center", va="center")
            if not np.isnan(gap[i, j]):
                v = f"{gap[i, j]:.0f} index" if s in index else f"{gap[i, j] * 100:.1f} pts"
                axes[1].text(j, i, v, ha="center", va="center")
    axes[0].set_title("Do yearly changes move together? (+1 = always)")
    axes[1].set_title("Typical gap from the real value")
    for ax in axes:
        ax.set_xticks(range(4), ["1870-1913", "1925-45", "1948-99", "2000-24"])
        ax.set_yticks(range(len(NAMES)), NAMES.values())
        ax.grid(False)
        ax.spines[:].set_visible(False)
    finish(fig, "replay_scorecard", "Scorecard: how closely the replays match",
           "Middle of 20 worlds. Index gaps count from 100 in the first year. Empty: no yearly record.")
    for s, a, b in zip(NAMES, together, gap):
        print("  ", s, np.round(a, 2), np.round(b, 3))


scorecard()


def abroad():
    """Countries that were never used to adjust the model."""
    names = {"britain": "Britain 1920 to 1938", "germany": "Germany 1925 to 1938",
             "japan": "Japan 1985 to 2019", "russia": "Russia 1989 to 2008"}
    fig, axes = plt.subplots(2, 4, figsize=(12.5, 6.2))
    for col, (p, title) in enumerate(names.items()):
        for ax, s in zip(axes[:, col], ("real_gdp_per_head", "unemployment")):
            years, real, sim = ABROAD[p, s]
            lo, mid, hi = np.percentile(sim, [10, 50, 90], axis=0)
            ax.fill_between(years, lo, hi, color=BLUE, alpha=0.18, lw=0)
            ax.plot(years, mid, color=BLUE, label="Simulated, middle of 20 worlds")
            ax.plot(years, real, color=ORANGE, label="Record")
            ax.xaxis.set_major_locator(matplotlib.ticker.MaxNLocator(4, integer=True))
            if s == "unemployment":
                pct(ax)
                ax.set_ylim(0)
        axes[0, col].set_title(title, fontsize=10.5)
    axes[0, 0].set_ylabel("Income, first year = 100")
    axes[1, 0].set_ylabel("Unemployment")
    fig.legend(*axes[0, 0].get_legend_handles_labels(), loc="upper left", ncol=2, fontsize=9.5,
               bbox_to_anchor=(0.005, 1 - 0.68 / 6.2))
    finish(fig, "replay_abroad", "The fair test: countries the model was not adjusted on",
           "Their own policies and shocks, with strengths fitted to the United States. Shaded: 8 of 10 worlds.", 1.15)
    for (p, s), (years, real, sim) in ABROAD.items():
        if (np.diff(years) == 1).all():
            gap = np.median(np.sqrt(((sim - real) ** 2).mean(1)))
            both = np.median([np.corrcoef(np.diff(real), np.diff(x))[0, 1] for x in sim])
            print(f"   {p:8} {s:20} gap {gap:.3f} together {both:+.2f}")


abroad()


def sensitivity():
    """In how many random settings of the guesses each conclusion holds."""
    rows = []
    for part in ("america", "money", "worlds", "steam"):
        for line in (SRC / f"sens_{part}.md").read_text().splitlines()[2:]:
            c = [x.strip() for x in line.strip("| ").split("|")]
            rows.append((c[0], float(c[2].strip("%"))))
    rows.sort(key=lambda r: r[1])
    fig, ax = plt.subplots(figsize=(10, 0.36 * len(rows) + 1.5))
    for y, (_, share) in enumerate(rows):
        ax.barh(y, share, color=BLUE if share >= 90 else "#b5b5b5", height=0.62)
        ax.text(share + 1, y, f"{share:.0f}%", va="center", fontsize=9.5)
    ax.axvline(50, color=SOFT, lw=1, ls=(0, (4, 3)))
    ax.set_yticks(range(len(rows)), [r[0] for r in rows], color=INK)
    ax.set_xlim(0, 108)
    ax.set_xticks([0, 25, 50, 75, 100], ["0%", "25%", "50%", "75%", "100%"])
    ax.grid(axis="y", visible=False)
    finish(fig, "sensitivity", "Which conclusions survive when every guess is wrong at once",
           "Share of 64 random settings where it holds. Blue: 90% or more. Dashed: a coin toss.")


sensitivity()


# --- Experiments -----------------------------------------------------------------------------

def tables(name):
    """All markdown tables in a file: list of (head, rows)."""
    out, rows = [], []
    for line in [*(SRC / name).read_text().splitlines(), ""]:
        if line.startswith("|"):
            rows.append([c.strip() for c in line.strip("|\n ").split("|")])
        elif rows:
            out.append((rows[0], rows[2:]))
            rows = []
    return out


def spread(cell):
    """Median, lowest and highest of a cell such as `+1.0% (-2.0% to +3.0%)`."""
    v = [float(x) for x in re.findall(r"[-+]?\d+\.?\d*", cell)]
    return v[0], v[1], v[2]


def ranges(ax, rows, col, color=BLUE, zero=True):
    for y, r in enumerate(rows):
        mid, lo, hi = spread(r[col])
        ax.plot([lo, hi], [y, y], color=color, alpha=0.35, lw=4)
        ax.plot(mid, y, "o", color=color, ms=8, mec=PAPER, mew=1.2)
    if zero:
        ax.axvline(0, color=SOFT, lw=1)
    ax.set_ylim(len(rows) - 0.5, -0.5)
    ax.grid(axis="y", visible=False)


def experiments():
    head, rows = tables("whatif.md")[0]
    fig, axes = plt.subplots(1, 3, figsize=(10, 5.8), sharey=True)
    for ax, col, title in zip(axes, (3, 4, 5), ("Income 5 years on, %", "Income at the end, %",
                                               "Peak unemployment, points")):
        ranges(ax, rows, col)
        ax.set_title(title)
    axes[0].set_yticks(range(len(rows)), [f"{r[1]} ({r[0]})" for r in rows], color=INK)
    finish(fig, "whatif", "What if history had gone differently?",
           "Change against the same world without the change. Dot: middle of 20 worlds, bar: full range.")

    head, rows = tables("models.md")[0]
    fig, axes = plt.subplots(1, 5, figsize=(11, 4.6), sharey=True)
    for ax, col, title in zip(axes, (1, 3, 4, 5, 6), ("Income in 2050, %", "Unemployment, %",
                                                     "Inflation, %", "Gini", "Life expectancy")):
        ranges(ax, rows, col, zero=col in (1, 4))
        ax.set_title(title, fontsize=10.5)
    axes[0].set_yticks(range(len(rows)), [r[0] for r in rows], color=INK)
    finish(fig, "models", "The same modern world under nine economic models",
           "1970 to 2050, the model applied to every nation. Income against normal policy. Dot: middle of 20, bar: range.")

    head, rows = tables("future.md")[0]
    fig, axes = plt.subplots(1, 3, figsize=(10, 4.6), sharey=True)
    for ax, col, title in zip(axes, (1, 2, 7), ("Income in 2100, %", "Warming in 2100, C",
                                              "Life expectancy, years")):
        ranges(ax, rows, col, zero=col == 1)
        ax.set_title(title)
    axes[0].set_yticks(range(len(rows)), [r[0] for r in rows], color=INK)
    finish(fig, "future", "Energy, space, implants and longevity to 2100",
           "Invented world from 2025. Income against the expected case. Dot: middle of 20, bar: range.")


experiments()


# --- America ---------------------------------------------------------------------------------

YEARS = np.arange(2025, 2060)
LATE = YEARS >= 2050


def load(name):
    """Cases, columns and a table [case, seed, year, stat]."""
    with open(SRC / "am" / name) as f:
        rd = csv.reader(f)
        head = next(rd)[3:]
        rows = list(rd)
    cases = list(dict.fromkeys(r[0] for r in rows))
    seeds = list(dict.fromkeys(r[1] for r in rows))
    ci, si = {c: i for i, c in enumerate(cases)}, {s: i for i, s in enumerate(seeds)}
    t = np.full((len(cases), len(seeds), len(YEARS), len(head)), np.nan)
    for r in rows:
        t[ci[r[0]], si[r[1]], int(r[2]) - 2025] = [float(x) for x in r[3:]]
    return cases, {k: i for i, k in enumerate(head)}, t


def forecast(series):
    with open(DATA / "us_forecasts.csv") as f:
        rows = [(int(r["year"]), float(r["value"])) for r in csv.DictReader(f)
                if r["series"] == series]
    return np.array([r for r in rows if r[0] < 2060]).T


def crises(t, ix):
    """Runs where the state defaults, or cannot pay a tenth of its budget in some year."""
    debt, unpaid = t[..., ix["DebtRatio"]], t[..., ix["Unpaid"]]
    default = ((debt[:, :-2] > 0.6) & (debt[:, 2:] < 0.72 * debt[:, :-2])).any(1)
    return default | (unpaid > 0.1).any(1)


def america():
    cases, ix, runs = load("runs.csv")
    base = cases.index("Current law")
    with open(SRC / "am" / "reforms.csv") as f:
        level = {r["name"]: r["level"] for r in csv.DictReader(f)}
    _, fx, fut = load("futures.csv")
    fut = fut.reshape(-1, len(YEARS), fut.shape[-1])
    law = runs[base]
    print("   crisis: law", crises(law, ix).mean(), "futures", crises(fut, fx).mean())

    def fan(ax, stat, index=False, percent=True):
        x, y = fut[:, :, fx[stat]], law[:, :, ix[stat]]
        if index:
            x, y = x / x[:, :1] * 100, y / y[:, :1] * 100
        q = np.percentile(x, [5, 25, 75, 95], axis=0)
        ax.fill_between(YEARS, q[0], q[3], color=BLUE, alpha=0.13, lw=0,
                        label="9 of 10 futures")
        ax.fill_between(YEARS, q[1], q[2], color=BLUE, alpha=0.25, lw=0,
                        label="Half of futures")
        ax.plot(YEARS, np.median(y, axis=0), color=BLUE, label="Current law, simulated")
        if percent and not index:
            pct(ax)
        ax.set_xlim(2025, 2059)

    fig, ax = plt.subplots(figsize=(10, 5.2))
    fan(ax, "DebtRatio")
    ax.plot(*forecast("cbo_debt_held_by_public_to_gdp"), color=ORANGE, label="Budget Office (CBO)")
    ax.plot(*forecast("galeauerbach_current_policy_debt_held_by_public_to_gdp"), color=ORANGE,
            ls=(0, (4, 3)), label="Gale and Auerbach, current policy")
    ax.legend(loc="upper left")
    ax.set_ylim(0)
    finish(fig, "us_debt", "American public debt, share of GDP",
           "48 runs of current law, and 300 futures with random growth, AI, migration, climate damage and luck.")

    fig, axes = plt.subplots(2, 4, figsize=(12.5, 6.2))
    for ax, (s, title, index) in zip(axes.flat, [
            ("GdpPerHead", "Income per person, 2025 = 100", True),
            ("RealWage", "Real pay, 2025 = 100", True), ("Unemployment", "Unemployment", False),
            ("Inflation", "Inflation", False), ("LaborShare", "Labor share of income", False),
            ("Gini", "Inequality (Gini)", False), ("Rent", "Real rent, 2025 = 100", True),
            ("Interest", "Interest on debt, share of GDP", False)]):
        fan(ax, s, index, s != "Gini")
        ax.set_title(title, fontsize=10.5)
        ax.set_xticks([2030, 2040, 2050])
    axes[1, 3].plot(*forecast("cbo_net_interest_to_gdp"), color=ORANGE, label="Budget Office (CBO)")
    h, l = axes[1, 3].get_legend_handles_labels()
    finish(fig, "us_fans", "America to 2060: what is likely, and how unsure it is",
           "Line: middle of 48 runs of current law. Bands: 300 futures with random assumptions.", 1.2)
    late = runs[:, :, LATE].mean(2)

    def effect(i, s, ratio):
        a, b = late[i, :, ix[s]], late[base, :, ix[s]]
        d = np.log(a / b) if ratio else a - b
        mid, half = d.mean(), 1.96 * d.std(ddof=1) / np.sqrt(len(d))
        if ratio:
            mid, half = np.expm1(mid), np.exp(mid) * half
        return mid * 100, half * 100

    laws = [i for i, c in enumerate(cases) if c in level]
    inc = np.array([effect(i, "GdpPerHead", True) for i in laws])
    debt = np.array([effect(i, "DebtRatio", False) for i in laws])
    broke = np.array([crises(runs[i], ix).mean() for i in laws])
    names = [cases[i] for i in laws]
    order = np.argsort(inc[:, 0])
    pick = [*order[:12], *order[-14:]]
    fig, axes = plt.subplots(1, 3, figsize=(11, 8.2), sharey=True, width_ratios=[5, 5, 3])
    for ax, v, title in zip(axes, (inc, debt), ("Income per person in the 2050s, %",
                                              "Public debt in the 2050s, points of GDP")):
        good = v[:, 0] > 0 if ax is axes[0] else v[:, 0] < 0
        for y, k in enumerate(pick):
            sure = abs(v[k, 0]) > v[k, 1]
            c = (BLUE if good[k] else RED) if sure else "#b5b5b5"
            ax.barh(y, v[k, 0], color=c, height=0.62)
            ax.plot([v[k, 0] - v[k, 1], v[k, 0] + v[k, 1]], [y, y], color=INK, lw=1)
        ax.axvline(0, color=SOFT, lw=1)
        ax.set_title(title, fontsize=10.5)
        ax.grid(axis="y", visible=False)
    axes[2].barh(range(len(pick)), broke[pick], color=ORANGE, height=0.62)
    pct(axes[2], "x")
    axes[2].set_xlim(0, 1)
    axes[2].grid(axis="y", visible=False)
    axes[2].set_title("Runs with a debt crisis", fontsize=10.5)
    axes[0].set_yticks(range(len(pick)), [f"{names[k]} ({level[names[k]].lower()})" for k in pick],
                       color=INK)
    axes[0].axhline(11.5, color="#bdbdbd", lw=1)
    axes[1].axhline(11.5, color="#bdbdbd", lw=1)
    finish(fig, "us_laws", "The law changes that move income most",
           f"12 worst and 14 best of {len(laws)}, passed in 2027. Line: 95% interval. "
           "Gray: not told apart from luck.")
    print("   clear effects on income:", int((abs(inc[:, 0]) > inc[:, 1]).sum()), "of", len(laws))
    for k in [*order[:12], *order[-14:]]:
        print(f"   {names[k]:44} inc {inc[k, 0]:+.1f}±{inc[k, 1]:.1f} debt {debt[k, 0]:+.0f} crisis {broke[k]:.2f}")

    fig, ax = plt.subplots(figsize=(10, 6.4))
    ax.axhline(0, color=SOFT, lw=1)
    ax.axvline(0, color=SOFT, lw=1)
    risky = broke > 0.2
    ax.scatter(inc[~risky, 0], debt[~risky, 0], s=48, color=BLUE, ec=PAPER, label="Law change")
    ax.scatter(inc[risky, 0], debt[risky, 0], s=60, marker="D", color=ORANGE, ec=PAPER,
               label="Law change with a debt crisis in over 20% of runs")
    far = np.hypot(inc[:, 0] / inc[:, 0].std(), debt[:, 0] / debt[:, 0].std())
    placed = []
    for k in np.argsort(-far):
        x, y = inc[k, 0], debt[k, 0]
        dx, dy = np.ptp(inc[:, 0]) * 0.2, np.ptp(debt[:, 0]) * 0.03
        if len(placed) < 20 and all(abs(x - a) > dx or abs(y - b) > dy for a, b in placed):
            right = x < inc[:, 0].min() + 0.72 * np.ptp(inc[:, 0])
            ax.annotate(names[k], (x, y), (7 if right else -7, 0), textcoords="offset points",
                        ha="left" if right else "right", va="center", fontsize=9)
            placed.append((x, y))
    ax.legend(loc="upper right")
    ax.set_xlabel("Income per person in the 2050s, % against current law")
    ax.set_ylabel("Public debt in the 2050s, points of GDP")
    finish(fig, "us_law_map", "Growth against debt for every law change",
           "Bottom right is best: more income and less debt. A default wipes out debt, so read debt with the crisis color.")

    ai = [i for i, c in enumerate(cases) if c.startswith("AI:")]
    fig, axes = plt.subplots(2, 3, figsize=(11.5, 6.6))
    for ax, (s, title, index) in zip(axes.flat, [
            ("GdpPerHead", "Income per person, 2025 = 100", True),
            ("RealWage", "Real pay, 2025 = 100", True), ("LaborShare", "Labor share", False),
            ("Unemployment", "Unemployment", False), ("Gini", "Inequality (Gini)", False),
            ("DebtRatio", "Public debt to GDP", False)]):
        for c, i in zip(SERIES, ai):
            x = runs[i, :, :, ix[s]]
            x = x / x[:, :1] * 100 if index else x
            ax.plot(YEARS, np.median(x, axis=0), color=c, label=cases[i][4:])
        if not index and s != "Gini":
            pct(ax)
        ax.set_title(title, fontsize=10.5)
        ax.set_xticks([2030, 2040, 2050])
    fig.legend(*axes[0, 0].get_legend_handles_labels(), loc="upper left", ncol=5, fontsize=9,
               bbox_to_anchor=(0.005, 1 - 0.68 / 6.6), columnspacing=1.2, handlelength=1.4)
    finish(fig, "us_ai", "Five AI futures for America", "Middle of 48 runs, current law.", 1.15)
    for i in ai:
        print(f"   {cases[i]:36}", {s: round(float(effect(i, s, s in ('GdpPerHead', 'RealWage'))[0]), 1)
                                   for s in ("GdpPerHead", "RealWage", "LaborShare", "Gini", "Unemployment")})

    cc, cx, cr = load("cross.csv")
    cl = cr[:, :, LATE].mean(2)
    b0 = cl[cc.index("Gradual helper|Do nothing")]
    speeds, acts = (list(dict.fromkeys(c.split("|")[k] for c in cc)) for k in (0, 1))
    fig, axes = plt.subplots(1, 3, figsize=(12.5, 4.3), sharey=True)
    for ax, (s, title) in zip(axes, [("GdpPerHead", "Income per person, %"),
                                    ("Gini", "Inequality (Gini), points"),
                                    ("crisis", "Runs with a debt crisis, %")]):
        t = np.zeros((len(speeds), len(acts)))
        for i, a in enumerate(speeds):
            for j, b in enumerate(acts):
                k = cc.index(f"{a}|{b}")
                x = cl[k, :, cx[s]] if s != "crisis" else None
                t[i, j] = (100 * crises(cr[k], cx).mean() if s == "crisis" else
                           100 * np.expm1(np.log(x / b0[:, cx[s]]).mean()) if s == "GdpPerHead" else
                           100 * (x - b0[:, cx[s]]).mean())
        top = np.abs(t).max()
        if s == "crisis":
            ax.imshow(t, cmap=SEQUENTIAL, vmin=0, vmax=160, aspect="auto")
        else:
            ax.imshow(t if s == "GdpPerHead" else -t, cmap=DIVERGING, vmin=-top * 1.3,
                      vmax=top * 1.3, aspect="auto")
        for i in range(len(speeds)):
            for j in range(len(acts)):
                ax.text(j, i, f"{t[i, j]:.0f}" if s == "crisis" else f"{t[i, j]:+.0f}",
                        ha="center", va="center")
        ax.set_xticks(range(len(acts)), [a.replace(" ", "\n", 2) for a in acts], fontsize=8.5)
        ax.set_yticks(range(len(speeds)), speeds, color=INK)
        ax.set_title(title, fontsize=10.5)
        ax.grid(False)
        ax.spines[:].set_visible(False)
    finish(fig, "us_ai_policy", "What the state can do about AI",
           "In the 2050s, against a gradual AI with no response. Blue is better, red is worse. 24 runs per cell.")

    sc, sx, sw = load("swing.csv")
    sl = sw[:, :, LATE].mean(2)
    half = sl.shape[1]
    keys = list(dict.fromkeys(c.split("|")[0] for c in sc))
    fig, axes = plt.subplots(1, 2, figsize=(11, 0.42 * len(keys) + 1.6), sharey=True)
    val = {}
    for s, ratio in (("GdpPerHead", True), ("DebtRatio", False)):
        b = late[base, :half, ix[s]]
        for k in keys:
            val[s, k] = []
            for side in ("low", "high"):
                x = sl[sc.index(f"{k}|{side}"), :, sx[s]]
                val[s, k].append(100 * (np.expm1(np.log(x / b).mean()) if ratio else (x - b).mean()))
    keys.sort(key=lambda k: np.ptp([*val["GdpPerHead", k], 0]))
    for ax, s, title in zip(axes, ("GdpPerHead", "DebtRatio"),
                            ("Income per person in the 2050s, %", "Public debt, points of GDP")):
        for y, k in enumerate(keys):
            for v, c, off in zip(val[s, k], (ORANGE, BLUE), (0.19, -0.19)):
                ax.barh(y + off, v, color=c, height=0.34,
                        label=("First value" if c == ORANGE else "Second value") if y == 0 else None)
        ax.axvline(0, color=SOFT, lw=1)
        ax.set_title(title, fontsize=10.5)
        ax.grid(axis="y", visible=False)
    axes[0].set_yticks(range(len(keys)), keys, color=INK, fontsize=9.5)
    axes[0].legend(loc="lower right", fontsize=9)
    finish(fig, "us_assumptions", "Which unknowns matter most",
           "One assumption moved at a time, against current law. 24 runs each.")

    areas = {}
    with open(SRC / "am" / "areas.csv") as f:
        for r in csv.DictReader(f):
            if r["case"] in ("Current law", "Loosen zoning"):
                areas.setdefault((r["case"], r["area"]), {}).setdefault(int(r["year"]), []).append(
                    float(r["rent"]))
    places = list(dict.fromkeys(a for _, a in areas))
    fig, axes = plt.subplots(2, 4, figsize=(12, 5.6), sharey=True)
    for ax, a in zip(axes.flat, places):
        for c, case in ((ORANGE, "Current law"), (BLUE, "Loosen zoning")):
            v = areas[case, a]
            ax.plot(sorted(v), [100 * np.mean(v[y]) for y in sorted(v)], color=c, label=case)
        ax.set_title(a, fontsize=10.5)
        ax.set_xticks([2030, 2040, 2050])
    axes[0, 0].legend(loc="best", fontsize=9)
    finish(fig, "us_rent", "Real rent by group of states", "2025 = 100. Mean of 48 runs.")
    print("   law", {f"{s}{y}": round(float(np.median(law[:, y - 2025, ix[s]])), 3) for s in
                     ("DebtRatio", "Interest", "Unemployment", "Inflation", "LaborShare", "Gini", "Rent")
                     for y in (2025, 2036, 2055)})
    for s in ("GdpPerHead", "RealWage", "Rent"):
        x = fut[:, 30, fx[s]] / fut[:, 0, fx[s]]
        print("   futures", s, np.round(np.percentile(x, [5, 25, 50, 75, 95]), 2),
              "law", round(float(np.median(law[:, 30, ix[s]] / law[:, 0, ix[s]])), 2))
    for s in ("DebtRatio", "Unemployment", "Inflation", "Interest", "LaborShare", "Gini"):
        print("   futures 2055", s, np.round(np.percentile(fut[:, 30, fx[s]], [5, 25, 50, 75, 95]), 3))


america()
