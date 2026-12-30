//! Hex map drawing: cached meshes for the ground, live lines and labels on top.

use crate::theme::{blend, rgb, scale, NATIONS};
use econ_sim::map::{neighbors, Terrain, NONE, NO_REGION};
use econ_sim::types::{trade_ix, NG};
use econ_sim::World;
use egui_macroquad::egui;
use macroquad::prelude::*;

const SQ3: f32 = 1.732_050_8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Nations,
    Terrain,
    People,
    Income,
    Jobless,
    Unrest,
    Resources,
    Automation,
    Culture,
    Religion,
}

impl Layer {
    pub const ALL: [Layer; 10] = [
        Layer::Nations,
        Layer::Terrain,
        Layer::People,
        Layer::Income,
        Layer::Jobless,
        Layer::Unrest,
        Layer::Resources,
        Layer::Automation,
        Layer::Culture,
        Layer::Religion,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Layer::Nations => "Nations",
            Layer::Terrain => "Terrain",
            Layer::People => "Population",
            Layer::Income => "Living standard",
            Layer::Jobless => "Joblessness",
            Layer::Unrest => "Unrest",
            Layer::Resources => "Resources",
            Layer::Automation => "AI automation",
            Layer::Culture => "Culture",
            Layer::Religion => "Religion",
        }
    }
    /// Low and high ends of the color scale, for layers that show a magnitude.
    pub fn range(self) -> Option<(&'static str, &'static str)> {
        match self {
            Layer::People => Some(("empty", "crowded")),
            Layer::Income => Some(("subsistence", "300x")),
            Layer::Jobless => Some(("0%", "30%")),
            Layer::Unrest => Some(("calm", "revolt")),
            Layer::Automation => Some(("0%", "90% of tasks")),
            _ => None,
        }
    }
}

pub struct MapView {
    pub layer: Layer,
    pub fog: bool,
    pub trade: bool,
    pub pan: Vec2,
    pub zoom: f32,
    built: Option<(u32, usize, Layer, bool, usize)>,
    meshes: Vec<Mesh>,
    borders: Vec<(Vec2, Vec2, bool)>,
    /// Index, whether it is a nation, and position of each name to write.
    names: Vec<(usize, bool, Vec2)>,
}

fn center(i: usize, w: usize) -> Vec2 {
    let (x, y) = ((i % w) as f32, (i / w) as f32);
    vec2(SQ3 * (x + 0.5 * ((i / w) & 1) as f32), 1.5 * y)
}

fn corner(c: Vec2, k: usize) -> Vec2 {
    let a = std::f32::consts::FRAC_PI_3 * k as f32 - std::f32::consts::FRAC_PI_2;
    c + vec2(a.cos(), a.sin())
}

fn ground(t: Terrain) -> Color {
    rgb(match t {
        Terrain::Ocean => 0x10202e,
        Terrain::Coast => 0x18334a,
        Terrain::Ice => 0xc9d3d8,
        Terrain::Tundra => 0x8a9490,
        Terrain::Desert => 0xb8a06a,
        Terrain::Plains => 0x94924f,
        Terrain::Grassland => 0x6b8f45,
        Terrain::Forest => 0x3f6b3c,
        Terrain::Jungle => 0x2f6a4a,
        Terrain::Hills => 0x7d6f52,
        Terrain::Mountain => 0x5c5854,
    })
}

impl MapView {
    pub fn new(w: &World) -> Self {
        let mut v = Self {
            layer: Layer::Nations,
            fog: false,
            trade: true,
            pan: Vec2::ZERO,
            zoom: 1.0,
            built: None,
            meshes: vec![],
            borders: vec![],
            names: vec![],
        };
        v.reset(w);
        v
    }

    pub fn reset(&mut self, w: &World) {
        self.built = None;
        self.pan = vec2(SQ3 * w.width as f32 * 0.5, 0.75 * w.height as f32);
        self.zoom = 0.0;
    }

    /// Pixels per hex radius when the whole map fits the free area.
    fn fit(w: &World, area: Rect) -> f32 {
        (area.w / (SQ3 * (w.width as f32 + 1.0))).min(area.h / (1.5 * w.height as f32 + 1.0))
    }

    fn to_screen(&self, p: Vec2, area: Rect) -> Vec2 {
        area.center() + (p - self.pan) * self.zoom
    }

    pub fn input(&mut self, w: &World, area: Rect) -> Option<usize> {
        let fit = Self::fit(w, area);
        if self.zoom < fit {
            self.zoom = fit;
        }
        let m = Vec2::from(mouse_position());
        if !area.contains(m) {
            return None;
        }
        let at = self.pan + (m - area.center()) / self.zoom;
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.zoom = (self.zoom * if wheel > 0.0 { 1.15 } else { 1.0 / 1.15 }).clamp(fit, 60.0);
            self.pan = at - (m - area.center()) / self.zoom;
        }
        if is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right) {
            // The delta is in units of the whole window, which spans 2.
            let d = mouse_delta_position() * vec2(screen_width(), screen_height()) * 0.5;
            self.pan += d / self.zoom;
        }
        let row = (at.y / 1.5).round() as i32;
        let best = (row - 1..=row + 1)
            .filter(|y| (0..w.height as i32).contains(y))
            .flat_map(|y| {
                let x = (at.x / SQ3 - 0.5 * (y & 1) as f32).round() as i32;
                (x - 1..=x + 1)
                    .filter(|x| (0..w.width as i32).contains(x))
                    .map(move |x| y as usize * w.width + x as usize)
            })
            .min_by(|&a, &b| {
                center(a, w.width)
                    .distance_squared(at)
                    .total_cmp(&center(b, w.width).distance_squared(at))
            });
        best.filter(|&i| center(i, w.width).distance(at) < 1.05)
    }

    fn color(&self, w: &World, i: usize, viewer: usize) -> Color {
        let h = &w.hexes[i];
        let base = ground(h.terrain);
        if !h.terrain.is_land() {
            return self.shade(w, i, viewer, base);
        }
        let region = (h.region != NO_REGION).then(|| &w.regions[h.region as usize]);
        let dull = blend(base, rgb(0x202020), 0.72);
        let owned = region.filter(|r| r.owner != NONE);
        let heat = |x: f64| scale(x as f32);
        let c = match (self.layer, owned) {
            (Layer::Terrain, _) => base,
            (Layer::Resources, _) => {
                let mut c = dull;
                for (v, hue) in [
                    (h.ore, 0xe76624),
                    (h.coal, 0x9887ef),
                    (h.oil, 0xe24d8b),
                    (h.precious, 0xd28e05),
                ] {
                    if v > 0.05 {
                        c = blend(c, rgb(hue), 0.35 + (v * 0.35).min(0.6));
                    }
                }
                c
            }
            (_, None) => blend(base, rgb(0x202020), 0.45),
            (Layer::Nations, Some(_)) => {
                let o = h.owner.min(15) as usize;
                blend(base, rgb(NATIONS[o]), 0.72)
            }
            (Layer::People, Some(r)) => {
                let d = r.people() / r.hexes.len() as f64;
                heat(((d + 1.0).log10() - 2.5) / 4.0)
            }
            (Layer::Income, Some(r)) => {
                let y = r.pop.iter().map(|p| p.living * p.n).sum::<f64>() / r.people().max(1.0);
                heat(y.max(1.0).ln() / 300f64.ln())
            }
            (Layer::Jobless, Some(r)) => {
                let n = &w.nations[r.owner as usize];
                // Idle peasants with land are not jobless.
                let m = econ_sim::economy::modernity(n.tech);
                heat(r.unemployment() * m / 0.3)
            }
            (Layer::Unrest, Some(r)) => heat(r.unrest / 0.8),
            (Layer::Automation, Some(r)) => {
                let n = &w.nations[r.owner as usize];
                let total: f64 = r.sector_labor.iter().sum::<f64>().max(1.0);
                let x: f64 = (0..NG)
                    .map(|s| n.automation[s].iter().sum::<f64>() / 4.0 * r.sector_labor[s] / total)
                    .sum();
                heat(x / 0.9)
            }
            (Layer::Culture, Some(r)) => mixed(dull, &r.culture, 0),
            (Layer::Religion, Some(r)) => mixed(dull, &r.religion, 1),
        };
        self.shade(w, i, viewer, c)
    }

    fn shade(&self, w: &World, i: usize, viewer: usize, c: Color) -> Color {
        let hidden = self.fog && w.nations.get(viewer).is_some_and(|n| !n.knows_hex(i));
        if hidden {
            blend(c, rgb(0x080a0c), 0.85)
        } else {
            c
        }
    }

    fn rebuild(&mut self, w: &World, viewer: usize) {
        self.meshes.clear();
        self.borders.clear();
        let ids: Vec<usize> = (0..w.hexes.len()).collect();
        for part in ids.chunks(128) {
            let mut m = Mesh {
                vertices: Vec::with_capacity(part.len() * 6),
                indices: Vec::with_capacity(part.len() * 12),
                texture: None,
            };
            for &i in part {
                let c = center(i, w.width);
                let col = self.color(w, i, viewer);
                let k = m.vertices.len() as u16;
                for a in 0..6 {
                    // A hair larger than the cell, so no seams show between hexes.
                    let p = c + (corner(c, a) - c) * 1.01;
                    m.vertices.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col));
                }
                for t in 1..5u16 {
                    m.indices.extend([k, k + t, k + t + 1]);
                }
            }
            self.meshes.push(m);
        }
        for i in 0..w.hexes.len() {
            let a = w.hexes[i].owner;
            if a == NONE {
                continue;
            }
            let c = center(i, w.width);
            for j in neighbors(i, w.width, w.height) {
                let b = w.hexes[j].owner;
                let d = center(j, w.width) - c;
                if b == a || d.length() > 2.0 {
                    continue;
                }
                let front = b != NONE && w.at_war(a, b);
                if b != NONE && b < a {
                    continue;
                }
                let mid = c + d * 0.5;
                let side = vec2(-d.y, d.x).normalize() * 0.5;
                self.borders.push((mid + side, mid - side, front));
            }
        }
    }

    pub fn draw(
        &mut self,
        w: &World,
        key: (u32, usize),
        viewer: usize,
        area: Rect,
        hover: Option<usize>,
    ) {
        let want = (key.0, key.1, self.layer, self.fog, viewer);
        if self.built != Some(want) {
            self.rebuild(w, viewer);
            self.built = Some(want);
        }
        // World to window coordinates, with the map centered in the area not covered by panels.
        let s = vec2(screen_width(), screen_height());
        let target = self.pan + (s * 0.5 - area.center()) / self.zoom;
        set_camera(&Camera2D {
            target,
            zoom: vec2(2.0 * self.zoom / s.x, 2.0 * self.zoom / s.y),
            ..Default::default()
        });
        for m in &self.meshes {
            draw_mesh(m);
        }
        let px = 1.0 / self.zoom;
        for &(a, b, front) in &self.borders {
            if front {
                draw_line(a.x, a.y, b.x, b.y, 4.0 * px, rgb(0xff5a4a));
            } else {
                draw_line(
                    a.x,
                    a.y,
                    b.x,
                    b.y,
                    1.6 * px,
                    Color::new(0.04, 0.05, 0.06, 0.85),
                );
            }
        }
        if let Some(i) = hover {
            let c = center(i, w.width);
            for k in 0..6 {
                let (a, b) = (corner(c, k), corner(c, (k + 1) % 6));
                draw_line(a.x, a.y, b.x, b.y, 2.0 * px, WHITE);
            }
        }
        if self.trade {
            self.draw_trade(w, px);
        }
        set_default_camera();
        self.draw_cities(w, area);
    }

    fn draw_trade(&self, w: &World, px: f32) {
        let k = w.nations.len();
        for i in 0..k {
            for j in 0..i {
                let (a, b) = (&w.nations[i], &w.nations[j]);
                if !a.alive || !b.alive {
                    continue;
                }
                let flow: f64 = (0..NG)
                    .map(|g| {
                        w.trade[trade_ix(i, j, g)] * a.price[g]
                            + w.trade[trade_ix(j, i, g)] * b.price[g]
                    })
                    .sum();
                let share = flow / (a.flows.gdp + b.flows.gdp).max(1e-9);
                if share < 0.0015 {
                    continue;
                }
                let at = |n: &econ_sim::Nation| {
                    center(w.regions[n.capital as usize].city as usize, w.width)
                };
                let (p, q) = (at(a), at(b));
                let wide = SQ3 * w.width as f32;
                if (p.x - q.x).abs() > wide * 0.5 {
                    // The short way round crosses the map edge, so draw both halves.
                    let shift = if p.x > q.x { wide } else { -wide };
                    arc(p, q + vec2(shift, 0.0), share, px);
                    arc(p - vec2(shift, 0.0), q, share, px);
                } else {
                    arc(p, q, share, px);
                }
            }
        }
    }

    fn draw_cities(&mut self, w: &World, area: Rect) {
        self.names.clear();
        for n in w.nations.iter().filter(|n| n.alive) {
            let c = center(w.regions[n.capital as usize].city as usize, w.width);
            self.names
                .push((n.id as usize, true, self.to_screen(c, area)));
        }
        for (i, r) in w
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.owner != NONE)
        {
            let p = self.to_screen(center(r.city as usize, w.width), area);
            if !area.contains(p) {
                continue;
            }
            let farm = r.sector_labor[0] / r.sector_labor.iter().sum::<f64>().max(1.0);
            let urban = r.people() * (1.0 - farm);
            let size = (0.8 + ((urban + 1.0).log10() as f32 - 3.5).max(0.0) * 0.9).min(5.0);
            draw_circle(p.x, p.y, size + 1.0, BLACK);
            draw_circle(p.x, p.y, size, WHITE);
            if self.zoom > 16.0 {
                self.names.push((i, false, p));
            }
        }
    }

    /// Writes nation and city names, skipping any that would overlap one already placed.
    /// `k` converts interface points to pixels.
    pub fn labels(&self, w: &World, painter: &egui::Painter, k: f32) {
        let mut taken: Vec<egui::Rect> = Vec::new();
        for &(i, nation, at) in &self.names {
            let text = if nation {
                &w.nations[i].name
            } else {
                &w.regions[i].name
            };
            let font = egui::FontId::proportional(if nation { 15.0 } else { 12.0 });
            let ink = if nation {
                egui::Color32::WHITE
            } else {
                egui::Color32::LIGHT_GRAY
            };
            let text = painter.layout_no_wrap(text.clone(), font, ink);
            let gap = if nation { -18.0 } else { 13.0 };
            let mid = egui::pos2(at.x / k, at.y / k + gap);
            let r = egui::Rect::from_center_size(mid, text.size() + egui::vec2(8.0, 2.0));
            if !painter.clip_rect().contains_rect(r) || taken.iter().any(|t| t.intersects(r)) {
                continue;
            }
            taken.push(r);
            let back = if nation { 190 } else { 120 };
            painter.rect_filled(r, 3.0, egui::Color32::from_black_alpha(back));
            painter.galley(r.min + egui::vec2(4.0, 1.0), text, ink);
        }
    }
}

fn arc(p: Vec2, q: Vec2, share: f64, px: f32) {
    let d = q - p;
    let bend = vec2(-d.y, d.x) * 0.12;
    let color = Color::new(1.0, 0.95, 0.75, 0.55);
    let width = (1.0 + (share * 60.0) as f32).min(5.0) * px;
    let mut last = p;
    for k in 1..=14 {
        let t = k as f32 / 14.0;
        let at = p + d * t + bend * (4.0 * t * (1.0 - t));
        draw_line(last.x, last.y, at.x, at.y, width, color);
        last = at;
    }
}

/// Color of the largest share, fading when the population is mixed.
fn mixed(dull: Color, shares: &[f32], offset: usize) -> Color {
    let (i, s) = shares
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or((0, 0.0), |(i, s)| (i, *s));
    if offset == 1 && i == 0 {
        return blend(dull, rgb(0x707070), 0.6);
    }
    blend(
        dull,
        rgb(NATIONS[(i + NATIONS.len() - offset) % NATIONS.len()]),
        0.3 + 0.6 * s,
    )
}
