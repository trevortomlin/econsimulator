#!/usr/bin/env python3
"""Turns the CSV files of the `america` example into the numbers behind docs/america.html.

Usage: america.py DIR OUT.json, or OUT.html to fill the page template next to this script.
"""
import csv
import json
import sys
from pathlib import Path

import numpy as np

SRC, OUT = Path(sys.argv[1]), Path(sys.argv[2])
FORECASTS = Path(__file__).resolve().parents[2] / "data" / "us_forecasts.csv"
YEARS = np.arange(2025, 2060)
LATE = YEARS >= 2050
# These are compared as a percent change. The rest are shares, compared in points.
RATIO = {"Gdp", "GdpPerHead", "RealWage", "HomeCost", "Rent", "PowerPrice", "AirDeaths",
         "Population", "PowerDemand"}
DICE = np.random.default_rng(1)


def load(name):
    """Cases, seeds and a table [case, seed, year, stat]."""
    with open(SRC / name) as f:
        rd = csv.reader(f)
        head = next(rd)[3:]
        rows = list(rd)
    cases = list(dict.fromkeys(r[0] for r in rows))
    seeds = list(dict.fromkeys(r[1] for r in rows))
    ci, si = {c: i for i, c in enumerate(cases)}, {s: i for i, s in enumerate(seeds)}
    t = np.full((len(cases), len(seeds), len(YEARS), len(head)), np.nan)
    for r in rows:
        t[ci[r[0]], si[r[1]], int(r[2]) - 2025] = [float(x) for x in r[3:]]
    assert not np.isnan(t).any(), name
    return cases, {k: i for i, k in enumerate(head)}, t


def effect(a, b, stat):
    """Change against the same seeds without the reform: mean and its 95% interval."""
    d = (np.log(a / b) if stat in RATIO else a - b)
    boot = d[DICE.integers(0, len(d), (4000, len(d)))].mean(1)
    lo, hi = np.percentile(boot, [2.5, 97.5])
    out = np.array([d.mean(), lo, hi])
    out = (np.exp(out) - 1 if stat in RATIO else out) * 100
    return [round(float(x), 2) for x in out]


def crises(t, ix):
    """Share of runs where the state defaults, or cannot pay a tenth of its budget in some year."""
    debt, unpaid = t[..., ix["DebtRatio"]], t[..., ix["Unpaid"]]
    # In a default debt falls by far more than growth can explain. Small debts can shrink that fast
    # by being repaid.
    default = ((debt[:, :-2] > 0.6) & (debt[:, 2:] < 0.72 * debt[:, :-2])).any(1)
    return round(float((default | (unpaid > 0.1).any(1)).mean()), 3)


def band(x):
    return [[round(float(v), 4) for v in np.percentile(x, q, axis=0)] for q in (5, 25, 50, 75, 95)]


def forecast(series):
    with open(FORECASTS) as f:
        return [[int(r["year"]), float(r["value"])] for r in csv.DictReader(f)
                if r["series"] == series]


out = {"years": YEARS.tolist()}
cases, ix, runs = load("runs.csv")
late = runs[:, :, LATE].mean(2)
base = cases.index("Current law")
out["seeds"] = runs.shape[1]

STATS = ["Gdp", "GdpPerHead", "RealWage", "Unemployment", "Inflation", "DebtRatio", "Gini",
         "HomeCost", "Rent", "PowerPrice", "NuclearPower", "CleanPower", "AirDeaths",
         "Population", "Interest", "HomeOwner", "AiOffice", "AiAccident"]
STATS = [s for s in STATS if s in ix]
out["base"] = {s: round(float(late[base, :, ix[s]].mean()), 4) for s in STATS}
out["start"] = {s: round(float(runs[base, :, 0, ix[s]].mean()), 4) for s in STATS}
out["effects"] = {c: {s: effect(late[i, :, ix[s]], late[base, :, ix[s]], s) for s in STATS}
                  for i, c in enumerate(cases) if i != base}
with open(SRC / "reforms.csv") as f:
    out["levels"] = [[r["level"], r["name"]] for r in csv.DictReader(f)]
assert {n for _, n in out["levels"]} <= set(cases)
out["crisis"] = {c: crises(runs[i], ix) for i, c in enumerate(cases)}
PATHS = ["GdpPerHead", "Unemployment", "LaborShare", "AirDeaths"]
DRAWN = {"Current law", "States block clean power", "Carbon tax", "Nuclear build-out",
         "Fast nuclear licensing"}
out["paths"] = {c: {s: [round(float(v), 4) for v in np.median(runs[i, :, :, ix[s]], axis=0)]
                    for s in PATHS} for i, c in enumerate(cases)
                if c in DRAWN or c.startswith("AI:")}
me = runs[base]
out["check"] = {
    "growth": round(float(np.log(me[:, 30, ix["Gdp"]] / me[:, 0, ix["Gdp"]]).mean() / 30), 4),
    **{f"{s}{y}": round(float(np.median(me[:, y - 2025, ix[s]])), 4)
       for s in ("DebtRatio", "Interest", "Deficit", "Population", "PowerDemand", "Elderly")
       for y in (2025, 2036, 2055)}}

fcases, fx, fut = load("futures.csv")
fut = fut.reshape(-1, len(YEARS), fut.shape[-1])
out["futures"] = {"n": len(fut)}
for s in ["DebtRatio", "Unemployment", "Inflation", "Rent", "Interest", "Population", "Gini"]:
    out["futures"][s] = band(fut[:, :, fx[s]])
# Everything that is not a share is shown against its own first year.
for s in ["GdpPerHead", "RealWage"]:
    x = fut[:, :, fx[s]]
    out["futures"][s] = band(x / x[:, :1])
out["futures"]["crisis"] = crises(fut, fx)
g = np.log(fut[:, -1, fx["Gdp"]] / fut[:, 0, fx["Gdp"]]) / (len(YEARS) - 1)
out["futures"]["growth"] = [round(float(v), 4) for v in np.percentile(g, [5, 50, 95])]
out["futures"]["debt200"] = round(float((fut[:, 31, fx["DebtRatio"]] > 2).mean()), 3)

out["cbo"] = {k: forecast(v) for k, v in {
    "DebtRatio": "cbo_debt_held_by_public_to_gdp",
    "Policy": "galeauerbach_current_policy_debt_held_by_public_to_gdp",
    "Interest": "cbo_net_interest_to_gdp"}.items()}

scases, sx, sw = load("swing.csv")
sl = sw[:, :, LATE].mean(2)
half = sl.shape[1]
out["swing"] = []
for name in dict.fromkeys(c.split("|")[0] for c in scases):
    row = {"name": name}
    for side in ("low", "high"):
        i = scases.index(f"{name}|{side}")
        for s in ("GdpPerHead", "DebtRatio", "RealWage", "Unemployment"):
            row.setdefault(s, []).append(effect(sl[i, :, sx[s]], late[base, :half, ix[s]], s))
    out["swing"].append(row)

ccases, cx, cr = load("cross.csv")
cl = cr[:, :, LATE].mean(2)
b0 = cl[ccases.index("Gradual helper|Do nothing")]
out["cross"] = {c: {s: effect(cl[i, :, cx[s]], b0[:, cx[s]], s)
                    for s in ("GdpPerHead", "RealWage", "Gini")}
                | {"crisis": crises(cr[i], cx),
                   "U": round(float(cl[i, :, cx["Unemployment"]].mean()), 4),
                   "G": round(float(cl[i, :, cx["Gini"]].mean()), 4),
                   "D": round(float(cl[i, :, cx["DebtRatio"]].mean()), 4)}
                for i, c in enumerate(ccases)}

ncases, nx, nu = load("nuclear.csv")
out["nuclear"] = {c: round(float(nu[i, :, LATE, nx["NuclearPower"]].mean()), 4)
                  for i, c in enumerate(ncases)}

areas = {}
with open(SRC / "areas.csv") as f:
    for r in csv.DictReader(f):
        areas.setdefault((r["case"], r["area"], int(r["year"])), []).append(
            [float(r[k]) for k in ("people", "income", "homes", "rent", "price", "building")])
KEEP = {"Current law", "Loosen zoning", "Stricter zoning", "Build more", "Block more",
        "States override zoning"}
out["areas"] = {}
for (c, a, y), v in areas.items():
    if c in KEEP and y in (2025, 2030, 2035, 2040, 2045, 2050, 2055, 2060):
        out["areas"].setdefault(c, {}).setdefault(a, {})[y] = [
            round(float(x), 4) for x in np.mean(v, axis=0)]
text = json.dumps(out, separators=(",", ":"))
if OUT.suffix == ".html":
    text = Path(__file__).with_name("america_page.html").read_text().replace("/*DATA*/", text)
OUT.write_text(text)
print("wrote", OUT, OUT.stat().st_size, "bytes")
