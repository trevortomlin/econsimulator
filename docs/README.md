# Documentation

## Results

| Page | Question |
|---|---|
| [America to 2060](america.md) | What is likely to happen if the law stays as it is, and what changes it? |
| [64 invented worlds](worlds.md) | How do random societies develop and affect each other? |
| [80 scenarios](scenarios.md) | What do AI, world wars, revolts, faith, empires, disasters and panics do? ([every number](scenario-table.md)) |
| [Match with history](replays.md) | How close are the replays of 1870 to 2024 to the record, and does it work for countries it was not adjusted on? |
| [Experiments](experiments.md) | What if there had been no New Deal, no Fed, no rescue? Which economic model does best? Which conclusions survive if the guesses are wrong? |
| [America, interactive page](america.html) | The same America results as one web page. Download it and open it in a browser. |

## Background

- [How the model works](how-it-works.md)
- [Research notes](research): 18 files of facts, sizes of effects and sources, each marked by how well it was checked
- `../data/`: the yearly series the replays are compared with, with the source and quality of each row

## Make everything again

The results are the same on every run, because the same seed gives the same history. Times are for an Intel i7-6700K (4 cores, 8 threads).

```sh
OUT=results
mkdir -p $OUT/am $OUT/worlds
run() { cargo run --release -q -p econ-sim --example "$@"; }

run worlds -- $OUT/worlds 64 2100         # 5 minutes
run replay -- csv 20 > $OUT/replay.csv    # 6 seconds
run replay -- csv 20 abroad > $OUT/abroad.csv  # 7 seconds, other countries
for m in replay whatif models future; do  # 80 seconds
    run experiments -- $m 20 > $OUT/$m.md
done
run facts > $OUT/facts.md                 # 3 seconds
run scenarios -- 24 $OUT/scenarios.csv > docs/scenario-table.md  # 2 to 3 minutes
for part in america money worlds steam; do  # 6 minutes, every guess moved at once
    run sensitivity -- 64 3 $OUT/sens_$part.csv $part > $OUT/sens_$part.md
done
run turmoil -- 24 stone                   # 40 seconds, how often wars and revolts happen
run america -- $OUT/am 48 300             # 5 minutes

python3 docs/tools/worlds.py $OUT/worlds
python3 docs/tools/charts.py $OUT
python3 docs/tools/scenarios.py $OUT
python3 docs/tools/america.py $OUT/am docs/america.html
```

The charts need Python 3 with numpy and matplotlib. They are written to `docs/img/`, and the scripts print the numbers
quoted in the text. The commentary was written by hand from those numbers, so check it if you change the model.
