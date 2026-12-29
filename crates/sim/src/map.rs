//! Procedural hex world: terrain, climate, resource deposits and economic regions.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

pub const NONE: u8 = 255;
pub const NO_REGION: u16 = u16::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    Ocean,
    Coast,
    Ice,
    Tundra,
    Desert,
    Plains,
    Grassland,
    Forest,
    Jungle,
    Hills,
    Mountain,
}

impl Terrain {
    pub fn is_land(self) -> bool {
        !matches!(self, Terrain::Ocean | Terrain::Coast)
    }
    pub fn name(self) -> &'static str {
        match self {
            Terrain::Ocean => "Ocean",
            Terrain::Coast => "Coast",
            Terrain::Ice => "Ice",
            Terrain::Tundra => "Tundra",
            Terrain::Desert => "Desert",
            Terrain::Plains => "Plains",
            Terrain::Grassland => "Grassland",
            Terrain::Forest => "Forest",
            Terrain::Jungle => "Jungle",
            Terrain::Hills => "Hills",
            Terrain::Mountain => "Mountain",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hex {
    pub terrain: Terrain,
    pub river: bool,
    pub fertility: f32,
    pub region: u16,
    /// Nation in control right now. Differs from the region owner during occupation.
    pub owner: u8,
    pub ore: f32,
    pub coal: f32,
    pub oil: f32,
    pub precious: f32,
}

/// Static description of a region produced by the generator.
pub struct RegionSeed {
    pub hexes: Vec<u32>,
    pub neighbors: Vec<u16>,
    pub city: u32,
    pub coastal: bool,
}

pub struct Generated {
    pub hexes: Vec<Hex>,
    pub regions: Vec<RegionSeed>,
}

/// Neighbors in an odd-row offset grid, wrapping east to west.
pub fn neighbors(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = ((i % w) as i32, (i / w) as i32);
    let o = y & 1;
    let d = [(1, 0), (-1, 0), (o - 1, -1), (o, -1), (o - 1, 1), (o, 1)];
    d.into_iter().filter_map(move |(dx, dy)| {
        let ny = y + dy;
        (ny >= 0 && ny < h as i32).then(|| ny as usize * w + (x + dx).rem_euclid(w as i32) as usize)
    })
}

/// Distance in hexes, accounting for the east-west wrap.
pub fn distance(a: usize, b: usize, w: usize) -> f64 {
    let (ax, ay) = ((a % w) as f64, (a / w) as f64);
    let (bx, by) = ((b % w) as f64, (b / w) as f64);
    let dx = (ax - bx).abs();
    let dx = dx.min(w as f64 - dx);
    (dx * dx + (ay - by).powi(2) * 0.75).sqrt()
}

fn hash(x: i32, y: i32, seed: u64) -> f64 {
    let mut r = Rng::new(
        seed ^ (x as u64).wrapping_mul(0x517C_C1B7_2722_0A95)
            ^ (y as u64).wrapping_mul(0x2545_F491_4F6C_DD1D),
    );
    r.f()
}

/// Value noise that tiles horizontally with `period` cells.
fn noise(x: f64, y: f64, period: i32, seed: u64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (s(x - x0), s(y - y0));
    let g = |dx: i32, dy: i32| hash((x0 as i32 + dx).rem_euclid(period), y0 as i32 + dy, seed);
    let a = g(0, 0) * (1.0 - fx) + g(1, 0) * fx;
    let b = g(0, 1) * (1.0 - fx) + g(1, 1) * fx;
    a * (1.0 - fy) + b * fy
}

fn fbm(u: f64, v: f64, base: i32, octaves: u32, seed: u64) -> f64 {
    let (mut sum, mut amp, mut norm, mut p) = (0.0, 1.0, 0.0, base);
    for o in 0..octaves {
        sum += amp
            * noise(
                u * p as f64,
                v * p as f64,
                p,
                seed.wrapping_add(o as u64 * 7919),
            );
        norm += amp;
        amp *= 0.55;
        p *= 2;
    }
    sum / norm
}

pub fn generate(w: usize, h: usize, seed: u64, rng: &mut Rng) -> Generated {
    let n = w * h;
    let aspect = h as f64 / w as f64;
    let elev: Vec<f64> = (0..n)
        .map(|i| {
            let (u, v) = ((i % w) as f64 / w as f64, (i / w) as f64 / h as f64);
            let edge = (v - 0.5).abs() * 2.0;
            fbm(u, v * aspect, 5, 5, seed) - 0.35 * edge.powi(6)
        })
        .collect();
    let mut sorted = elev.clone();
    sorted.sort_by(f64::total_cmp);
    let sea = sorted[(n as f64 * 0.60) as usize];
    let top = sorted[n - 1];

    let mut hexes: Vec<Hex> = (0..n)
        .map(|i| {
            let (u, v) = ((i % w) as f64 / w as f64, (i / w) as f64 / h as f64);
            let lat = (v - 0.5).abs() * 2.0;
            let e = (elev[i] - sea) / (top - sea);
            let temp = 1.0 - lat.powf(1.4) * 1.15 - e.max(0.0) * 0.35
                + (fbm(u, v * aspect, 9, 2, seed ^ 11) - 0.5) * 0.2;
            // Wet tropics, dry subtropics, wet mid latitudes.
            let band = 0.5 + 0.35 * (lat * std::f64::consts::PI * 3.0).cos() * (1.0 - lat);
            let rain =
                (0.45 * band + 0.75 * fbm(u, v * aspect, 7, 4, seed ^ 23) - 0.1).clamp(0.0, 1.0);
            let terrain = if e <= 0.0 {
                Terrain::Ocean
            } else if temp < 0.08 {
                Terrain::Ice
            } else if e > 0.72 {
                Terrain::Mountain
            } else if temp < 0.24 {
                Terrain::Tundra
            } else if e > 0.5 {
                Terrain::Hills
            } else if rain < 0.36 && temp > 0.45 {
                Terrain::Desert
            } else if rain > 0.56 && temp > 0.78 {
                Terrain::Jungle
            } else if rain > 0.54 {
                Terrain::Forest
            } else if rain > 0.44 {
                Terrain::Grassland
            } else {
                Terrain::Plains
            };
            let base: f64 = match terrain {
                Terrain::Ocean | Terrain::Coast | Terrain::Ice => 0.0,
                Terrain::Tundra => 0.08,
                Terrain::Desert => 0.05,
                Terrain::Plains => 0.75,
                Terrain::Grassland => 0.9,
                Terrain::Forest => 0.5,
                Terrain::Jungle => 0.4,
                Terrain::Hills => 0.35,
                Terrain::Mountain => 0.05,
            };
            Hex {
                terrain,
                river: false,
                fertility: base as f32,
                region: NO_REGION,
                owner: NONE,
                ore: 0.0,
                coal: 0.0,
                oil: 0.0,
                precious: 0.0,
            }
        })
        .collect();

    for i in 0..n {
        if hexes[i].terrain == Terrain::Ocean
            && neighbors(i, w, h).any(|j| hexes[j].terrain.is_land())
        {
            hexes[i].terrain = Terrain::Coast;
        }
    }

    // Rivers run downhill from high ground to the sea.
    for _ in 0..n / 60 {
        let mut at = rng.below(n);
        if !hexes[at].terrain.is_land() || (elev[at] - sea) / (top - sea) < 0.35 {
            continue;
        }
        for _ in 0..60 {
            hexes[at].river = true;
            let next = neighbors(at, w, h).min_by(|&a, &b| elev[a].total_cmp(&elev[b]));
            match next {
                Some(j) if elev[j] < elev[at] && hexes[j].terrain.is_land() => at = j,
                _ => break,
            }
        }
    }

    for i in 0..n {
        let (u, v) = ((i % w) as f64 / w as f64, (i / w) as f64 / h as f64);
        let hx = &mut hexes[i];
        if hx.river && hx.terrain.is_land() {
            hx.fertility = (hx.fertility + 0.35).min(1.2);
        }
        let near_land = hx.terrain.is_land();
        let dep = |s: u64, cut: f64| {
            ((fbm(u, v * aspect, 13, 3, seed ^ s) - cut).max(0.0) * 6.0).powf(1.3) as f32
        };
        if near_land {
            let rough = match hx.terrain {
                Terrain::Mountain => 2.5,
                Terrain::Hills => 1.8,
                _ => 0.7,
            };
            hx.ore = dep(101, 0.56) * rough;
            hx.coal = dep(202, 0.57) * 1.4;
            hx.oil = dep(303, 0.60)
                * if matches!(hx.terrain, Terrain::Desert | Terrain::Tundra) {
                    3.0
                } else {
                    1.0
                };
            hx.precious = dep(404, 0.62) * rough;
        }
    }

    let regions = make_regions(w, h, &mut hexes, rng);
    Generated { hexes, regions }
}

fn make_regions(w: usize, h: usize, hexes: &mut [Hex], rng: &mut Rng) -> Vec<RegionSeed> {
    let land: Vec<usize> = (0..hexes.len())
        .filter(|&i| hexes[i].terrain.is_land() && hexes[i].terrain != Terrain::Ice)
        .collect();
    let target = (land.len() / 13).max(1);
    let mut queue = std::collections::VecDeque::new();
    let mut count = 0u16;
    let mut seeds: Vec<usize> = Vec::new();
    let mut tries = 0;
    while seeds.len() < target && tries < target * 40 {
        tries += 1;
        let i = land[rng.below(land.len())];
        if seeds.iter().all(|&s| distance(s, i, w) > 2.7) {
            hexes[i].region = count;
            queue.push_back(i);
            seeds.push(i);
            count += 1;
        }
    }
    loop {
        while let Some(i) = queue.pop_front() {
            let r = hexes[i].region;
            for j in neighbors(i, w, h) {
                let t = hexes[j].terrain;
                if t.is_land() && t != Terrain::Ice && hexes[j].region == NO_REGION {
                    hexes[j].region = r;
                    queue.push_back(j);
                }
            }
        }
        // Islands without a seed get their own region.
        match land.iter().find(|&&i| hexes[i].region == NO_REGION) {
            Some(&i) => {
                hexes[i].region = count;
                queue.push_back(i);
                count += 1;
            }
            None => break,
        }
    }

    let mut out: Vec<RegionSeed> = (0..count)
        .map(|_| RegionSeed {
            hexes: vec![],
            neighbors: vec![],
            city: 0,
            coastal: false,
        })
        .collect();
    for i in 0..hexes.len() {
        let r = hexes[i].region;
        if r == NO_REGION {
            continue;
        }
        let reg = &mut out[r as usize];
        reg.hexes.push(i as u32);
        for j in neighbors(i, w, h) {
            let q = hexes[j].region;
            if q == NO_REGION {
                reg.coastal |= !hexes[j].terrain.is_land();
            } else if q != r && !reg.neighbors.contains(&q) {
                reg.neighbors.push(q);
            }
        }
    }
    for reg in &mut out {
        let score = |i: usize| {
            let sea = neighbors(i, w, h).any(|j| !hexes[j].terrain.is_land());
            hexes[i].fertility + hexes[i].river as u8 as f32 * 0.4 + sea as u8 as f32 * 0.4
        };
        reg.city = *reg
            .hexes
            .iter()
            .max_by(|&&a, &&b| score(a as usize).total_cmp(&score(b as usize)))
            .expect("every region has at least one hex");
    }
    out
}
