"""Draws the scenario charts: `scenarios.py RESULTS_DIR`.

RESULTS_DIR holds scenarios.csv from the `scenarios` example and the folder am/ from the `america` example.
"""
import csv
import sys
from pathlib import Path

import numpy as np

from style import *

SRC = Path(sys.argv[1])
ROWS = list(csv.DictReader(open(SRC / "scenarios.csv")))


def rows(groups, late=True):
    """Rows of the late or the early horizon, for America or for the whole world."""
    out = []
    for r in ROWS:
        years = [float(x["years"]) for x in ROWS if x["scenario"] == r["scenario"]]
        who = "First nation" if r["world"] == "America today" else "World"
        if r["group"] in groups and r["who"] == who:
            if float(r["years"]) == (max(years) if late else min(years)):
                out.append(r)
    return out


def dots(ax, data, cols, colors):
    y = np.arange(len(data))[::-1]
    for c, color in zip(cols, colors):
        ax.scatter([100 * float(r[c]) for r in data], y, s=62, color=color, label=c, zorder=3,
                   edgecolor="white", linewidth=1.5)
    ax.axvline(0, color="#888", lw=1)
    ax.set_yticks(y, [r["scenario"] for r in data])
    ax.set_ylim(-0.7, len(data) - 0.3)
    ax.grid(axis="y", visible=False)


def work():
    groups = ["AI and work", "Answers to AI"]
    fig, axes = plt.subplots(1, 2, figsize=(12, 9), sharey=True)
    for ax, late in zip(axes, [False, True]):
        data = rows(groups, late)
        cols = ["Average pay", "Manual pay", "Office pay", "Poorest"]
        dots(ax, data, cols, [BLUE, ORANGE, GREEN, VIOLET])
        ax.set_title(f"After {float(data[0]['years']):.0f} years")
        ax.set_xlabel("Change against gradual AI, %")
    h, l = axes[0].get_legend_handles_labels()
    fig.legend(h, l, loc="upper left", ncol=4, bbox_to_anchor=(0.005, 1 - 0.7 / 9), fontsize=9.5)
    finish(fig, "scenario_ai", "Who gains and who loses when AI does the work",
           "America, middle of 24 runs. Poorest: income of the poorest group, with transfers.", 1.15)


def world():
    groups = ["War and peace", "Empire and slavery", "Faith", "Rebellion and rulers", "Nature", "Crowds and money", "Everything at once"]
    data = rows(groups, late=False)
    data = [r for r in data if r["world"] != "World of 2025"]
    data.sort(key=lambda r: float(r["Income"]))
    fig, axes = plt.subplots(1, 3, figsize=(12, 13), sharey=True)
    for ax, c, color, unit in zip(axes, ["Income", "People", "Unrest"], [BLUE, ORANGE, GREEN], ["%", "%", "points"]):
        dots(ax, data[::-1], [c], [color])
        ax.set_title({"Income": "Income per person", "People": "Population", "Unrest": "Unrest"}[c])
        ax.set_xlabel(f"Change, {unit}")
    finish(fig, "scenario_world", "What wars, revolts, disasters and panics do in the first years",
           "World totals 3 years on (1970 worlds), 5 years on (1850) or 20 years on (stone age). Middle of 24 runs.")


work()
world()
