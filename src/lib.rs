use rand::Rng;
use std::cmp::Ordering;
use std::fmt;

// ---------------------------------------------------------------- Pair / Pixel

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair<T> {
    x: T,
    y: T,
}

impl<T: Copy> Pair<T> {
    pub fn new(a: T, b: T) -> Self {
        Pair { x: a, y: b }
    }
    /// 1 -> x, 2 -> y (used by the Kd-tree to pick the axis)
    pub fn get_elem(&self, i: usize) -> T {
        match i {
            1 => self.x,
            2 => self.y,
            _ => panic!("index must be 1 or 2"),
        }
    }
    pub fn x(&self) -> T {
        self.x
    }
    pub fn y(&self) -> T {
        self.y
    }
}

impl<T: fmt::Display> fmt::Display for Pair<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

pub type Pixel = Pair<i32>;

impl Pixel {
    pub fn squared_distance(p1: Pixel, p2: Pixel) -> i64 {
        let dx = (p1.x - p2.x) as i64;
        let dy = (p1.y - p2.y) as i64;
        dx * dx + dy * dy
    }

    /// Integer (truncated) distance, like the Java version
    pub fn distance(p1: Pixel, p2: Pixel) -> i64 {
        (Pixel::squared_distance(p1, p2) as f64).sqrt() as i64
    }

    pub fn random_arr(width: i32, height: i32, nb: usize) -> Vec<Pixel> {
        let mut rng = rand::thread_rng();
        (0..nb)
            .map(|_| Pixel::new(rng.gen_range(0..width), rng.gen_range(0..height)))
            .collect()
    }

    /// Returns (nbVerticalBoxes, nbHorizontalBoxes).
    /// The Java `assert(v * h == nb)` is disabled by default in Java, so it is not enforced here either:
    /// for counts that aren't v*h the grid is simply slightly irregular.
    fn grid_dims(nb: usize) -> (i32, i32) {
        let v = ((nb as f64).sqrt().floor() as i32).max(1);
        let h = nb as i32 / v;
        (v, h)
    }

    /// (min_y, max_y, min_x, max_x) of the box of seed `k`
    fn cell_bounds(k: i32, w: i32, h: i32, v: i32, hz: i32) -> (i32, i32, i32, i32) {
        // `k / (hz + 1)` is kept exactly as in the Java code
        let j = k % hz;
        let i = k / (hz + 1);
        (i * h / v, (i + 1) * h / v, j * w / hz, (j + 1) * w / hz)
    }

    pub fn random_grid_arr(width: i32, height: i32, nb: usize) -> Vec<Pixel> {
        let (v, hz) = Pixel::grid_dims(nb);
        (0..nb as i32)
            .map(|k| {
                let (min_y, max_y, min_x, max_x) = Pixel::cell_bounds(k, width, height, v, hz);
                let y = tools::get_random(min_y, max_y);
                let x = tools::get_random(min_x, max_x);
                Pixel::new(if x == width { x - 1 } else { x }, if y == height { y - 1 } else { y })
            })
            .collect()
    }

    pub fn rigid_grid_arr(width: i32, height: i32, nb: usize) -> Vec<Pixel> {
        let (v, hz) = Pixel::grid_dims(nb);
        (0..nb as i32)
            .map(|k| {
                let (min_y, max_y, min_x, max_x) = Pixel::cell_bounds(k, width, height, v, hz);
                let y = (min_y + max_y) / 2;
                let x = (min_x + max_x) / 2;
                Pixel::new(if x == width { x - 1 } else { x }, if y == height { y - 1 } else { y })
            })
            .collect()
    }
}

// ---------------------------------------------------------------- Tools

pub mod tools {
    use super::*;

    /// Random integer in [min, max], both included
    pub fn get_random(min: i32, max: i32) -> i32 {
        rand::thread_rng().gen_range(min..=max)
    }

    /// Averages two ARGB colors in "squared" space (sqrt of the mean of squares), per channel.
    /// The result is opaque, like `Color.color(r, g, b)`.
    pub fn get_average_color(c1: u32, c2: u32) -> u32 {
        let avg = |shift: u32| -> u32 {
            let a = ((c1 >> shift) & 0xFF) as f64 / 255.0;
            let b = ((c2 >> shift) & 0xFF) as f64 / 255.0;
            (((a * a + b * b) / 2.0).sqrt() * 255.0).round() as u32
        };
        0xFF00_0000 | (avg(16) << 16) | (avg(8) << 8) | avg(0)
    }

    /// Sorts the trees with the comparator and returns the two best.
    pub fn get_best_trees<'a>(
        trees: &mut [&'a KTree],
        cmp: impl FnMut(&&'a KTree, &&'a KTree) -> Ordering,
    ) -> (&'a KTree, &'a KTree) {
        trees.sort_by(cmp);
        (trees[0], trees[1])
    }

    pub(crate) fn sum_root(t: &KTree) -> i32 {
        t.label().get_elem(1) + t.label().get_elem(2)
    }

    pub(crate) fn sum_labels(t: Option<&KTree>) -> i32 {
        match t {
            None => 0,
            Some(n) => sum_root(n) + sum_labels(n.left()) + sum_labels(n.right()),
        }
    }
}

// ---------------------------------------------------------------- Triple

/// Three pixels that can be sorted by distance to a target.
pub struct Triple {
    p1: Pixel,
    p2: Pixel,
    p3: Pixel,
}

impl Triple {
    pub fn new(p1: Pixel, p2: Pixel, p3: Pixel) -> Self {
        Triple { p1, p2, p3 }
    }

    pub fn sort(&mut self, target: Pixel) {
        let d1 = Pixel::distance(target, self.p1);
        let d2 = Pixel::distance(target, self.p2);
        let d3 = Pixel::distance(target, self.p3);
        if d1 <= d2 {
            if d3 <= d1 {
                let temp = self.p2;
                self.p2 = self.p1;
                self.p1 = self.p3;
                self.p3 = temp;
            } else if d3 <= d2 {
                std::mem::swap(&mut self.p2, &mut self.p3);
            }
        } else if d3 <= d2 {
            std::mem::swap(&mut self.p1, &mut self.p3);
        } else if d3 <= d1 {
            let temp = self.p1;
            self.p1 = self.p2;
            self.p2 = self.p3;
            self.p3 = temp;
        } else {
            std::mem::swap(&mut self.p1, &mut self.p2);
        }
    }

    pub fn first(&self) -> Pixel {
        self.p1
    }
    pub fn second(&self) -> Pixel {
        self.p2
    }
    pub fn third(&self) -> Pixel {
        self.p3
    }
}

impl fmt::Display for Triple {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{},{}", self.p1, self.p2, self.p3)
    }
}

// ---------------------------------------------------------------- KTree

const K: usize = 2; // dimension of the tree

#[derive(Debug)]
pub struct KTree {
    label: Pixel,
    left: Option<Box<KTree>>,
    right: Option<Box<KTree>>,
}

impl KTree {
    pub fn new(p: Pixel) -> Self {
        KTree { label: p, left: None, right: None }
    }

    pub fn label(&self) -> Pixel {
        self.label
    }
    pub fn left(&self) -> Option<&KTree> {
        self.left.as_deref()
    }
    pub fn right(&self) -> Option<&KTree> {
        self.right.as_deref()
    }
    pub fn is_leaf(&self) -> bool {
        self.left.is_none() && self.right.is_none()
    }

    pub fn insert(&mut self, p: Pixel, depth: usize) {
        let axis = depth % K + 1;
        let child = if p.get_elem(axis) < self.label.get_elem(axis) {
            &mut self.left
        } else {
            &mut self.right
        };
        match child {
            Some(n) => n.insert(p, depth + 1),
            None => *child = Some(Box::new(KTree::new(p))),
        }
    }

    pub fn create(pixels: &[Pixel]) -> KTree {
        assert!(!pixels.is_empty());
        let mut res = KTree::new(pixels[0]);
        for &p in &pixels[1..] {
            res.insert(p, 0);
        }
        res
    }

    pub fn display(t: Option<&KTree>, depth: usize) {
        match t {
            None => print!("(XXX){} ", depth),
            Some(n) => {
                print!("{}{} ", n.label, depth);
                if !n.is_leaf() {
                    KTree::display(n.left(), depth + 1);
                    KTree::display(n.right(), depth + 1);
                }
            }
        }
    }

    /// Closest of p1 / p2 to target (p2 on ties, like the Java code)
    pub fn closest(target: Pixel, p1: Pixel, p2: Pixel) -> Pixel {
        if Pixel::distance(target, p1) < Pixel::distance(target, p2) {
            p1
        } else {
            p2
        }
    }

    pub fn closest_pixel(root: Option<&KTree>, pixel: Pixel, depth: usize, close: Pixel) -> Pixel {
        let Some(root) = root else { return close };
        let axis = depth % K + 1;

        let (next, other) = if pixel.get_elem(axis) < root.label.get_elem(axis) {
            (root.left(), root.right())
        } else {
            (root.right(), root.left())
        };

        let temp = KTree::closest_pixel(next, pixel, depth + 1, close);
        let mut best = KTree::closest(pixel, temp, root.label);

        let d_current = Pixel::squared_distance(best, pixel);
        let d_axis = (pixel.get_elem(axis) - root.label.get_elem(axis)) as i64;

        if d_current >= d_axis * d_axis {
            let temp = KTree::closest_pixel(other, pixel, depth + 1, best);
            best = KTree::closest(pixel, temp, best);
        }
        best
    }

    /// Returns the two closest pixels (closest first).
    pub fn double_closest_pixel(
        root: Option<&KTree>,
        target: Pixel,
        mut first: Pixel,
        mut second: Pixel,
        depth: usize,
        nb_pixels: usize,
    ) -> (Pixel, Pixel) {
        if depth > nb_pixels {
            panic!("The depth of the tree used shouldn't exceed the number of pixels asked");
        }
        let Some(root) = root else { return (first, second) };
        let axis = depth % K + 1;

        let (next, other) = if target.get_elem(axis) < root.label.get_elem(axis) {
            (root.left(), root.right())
        } else {
            (root.right(), root.left())
        };

        (first, second) = KTree::double_closest_pixel(next, target, first, second, depth + 1, nb_pixels);
        let mut triple = Triple::new(first, second, root.label);
        triple.sort(target);
        first = triple.first();
        second = triple.second();

        let d_current = Pixel::squared_distance(second, target); // the worst of the two
        let d_axis = (target.get_elem(axis) - root.label.get_elem(axis)) as i64;

        if d_current >= d_axis * d_axis {
            (first, second) = KTree::double_closest_pixel(other, target, first, second, depth + 1, nb_pixels);
        }
        (first, second)
    }

    pub fn compare_to(&self, t: Option<&KTree>) -> i32 {
        let Some(t) = t else { return tools::sum_labels(Some(self)) };
        let current = tools::sum_root(self) - tools::sum_root(t);
        match (self.left(), self.right()) {
            (Some(l), Some(r)) => current + r.compare_to(t.right()) + l.compare_to(t.left()),
            (Some(l), None) => current + l.compare_to(t.left()) + tools::sum_labels(t.right()),
            (None, Some(r)) => current + r.compare_to(t.right()) + tools::sum_labels(t.left()),
            (None, None) => current + tools::sum_labels(t.left()) + tools::sum_labels(t.right()),
        }
    }
}

// ---------------------------------------------------------------- Presets

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    UltraLow,
    Low,
    MediumLow,
    MediumHigh,
    High,
    UltraHigh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Config {
    Random,
    RandomGrid,
    Pixel,
}

#[derive(Clone, Copy, Debug)]
pub struct Preset {
    /// `None` when the node count was chosen by hand
    pub resolution: Option<Resolution>,
    pub config: Config,
    pub nb_pixels: usize,
    pub has_edges: bool,
}

impl Preset {
    /// Fully custom preset (any node count)
    pub fn new(resolution: Option<Resolution>, nb_pixels: usize, config: Config, has_edges: bool) -> Self {
        Preset { resolution, config, nb_pixels, has_edges }
    }

    pub fn pixelisation(resolution: Resolution, has_edges: bool) -> Self {
        let nb = match resolution {
            Resolution::UltraLow => 254,
            Resolution::Low => 727,
            Resolution::MediumLow => 1440,
            Resolution::MediumHigh => 2160,
            Resolution::High => 5034,
            Resolution::UltraHigh => 10091,
        };
        Preset::new(Some(resolution), nb, Config::Pixel, has_edges)
    }

    pub fn random(resolution: Resolution, has_edges: bool) -> Self {
        let nb = match resolution {
            Resolution::UltraLow => 14,
            Resolution::Low => 240,
            Resolution::MediumLow => 1000,
            Resolution::MediumHigh => 2000,
            Resolution::High => 4000,
            Resolution::UltraHigh => 8000,
        };
        Preset::new(Some(resolution), nb, Config::Random, has_edges)
    }

    pub fn random_grid(resolution: Resolution, has_edges: bool) -> Self {
        let nb = match resolution {
            Resolution::UltraLow => 200,
            Resolution::Low => 1000,
            Resolution::MediumLow => 2000,
            Resolution::MediumHigh => 4000,
            Resolution::High => 8000,
            Resolution::UltraHigh => 16000,
        };
        Preset::new(Some(resolution), nb, Config::RandomGrid, has_edges)
    }
}

/// DefinedPresets.getPreset
pub fn get_preset(config: Config, resolution: Resolution, has_edges: bool) -> Preset {
    match config {
        Config::Random => Preset::random(resolution, has_edges),
        Config::RandomGrid => Preset::random_grid(resolution, has_edges),
        Config::Pixel => Preset::pixelisation(resolution, has_edges),
    }
}

// ---------------------------------------------------------------- Image

/// Minimal replacement for JavaFX WritableImage: ARGB pixels, row-major.
#[derive(Clone)]
pub struct Image {
    pub width: i32,
    pub height: i32,
    pub data: Vec<u32>,
}

impl Image {
    pub fn get_argb(&self, x: i32, y: i32) -> u32 {
        assert!(x >= 0 && y >= 0 && x < self.width && y < self.height);
        self.data[(y * self.width + x) as usize]
    }
    pub fn set_argb(&mut self, x: i32, y: i32, c: u32) {
        self.data[(y * self.width + x) as usize] = c;
    }
}

// ---------------------------------------------------------------- Mosaic

/// Brute force O(w*h*n); for study only.
pub fn perform_candid_mosaic(image: &mut Image, nb_pixels: usize) {
    let src = image.clone();
    let seeds = Pixel::random_arr(src.width, src.height, nb_pixels);
    for i in 0..src.width {
        for j in 0..src.height {
            let cur = Pixel::new(i, j);
            let mut closest = seeds[0];
            for &s in &seeds[1..] {
                if Pixel::distance(cur, closest) > Pixel::distance(cur, s) {
                    closest = s;
                }
            }
            image.set_argb(i, j, src.get_argb(closest.x(), closest.y()));
        }
    }
}

pub fn perform_mosaic(image: &mut Image, preset: &Preset) {
    let (w, h) = (image.width, image.height);
    let pixels = match preset.config {
        Config::Random => Pixel::random_arr(w, h, preset.nb_pixels),
        Config::RandomGrid => Pixel::random_grid_arr(w, h, preset.nb_pixels),
        Config::Pixel => Pixel::rigid_grid_arr(w, h, preset.nb_pixels),
    };
    let tree = KTree::create(&pixels);
    if preset.has_edges {
        perform_mosaic_with_cell_edges(image, &tree, preset.nb_pixels);
    } else {
        perform_standard_mosaic(image, &tree);
    }
}

const FAR_AWAY: Pixel = Pair { x: 10_000_000, y: 10_000_000 };

pub fn perform_standard_mosaic(image: &mut Image, tree: &KTree) {
    let src = image.clone(); // read from an untouched copy
    for i in 0..src.width {
        for j in 0..src.height {
            let c = KTree::closest_pixel(Some(tree), Pixel::new(i, j), 0, FAR_AWAY);
            image.set_argb(i, j, src.get_argb(c.x(), c.y())); // panics if the seed is out of bounds
        }
    }
}

pub fn perform_mosaic_with_cell_edges(image: &mut Image, tree: &KTree, nb_pixels: usize) {
    let src = image.clone();
    for i in 0..src.width {
        for j in 0..src.height {
            let cur = Pixel::new(i, j);
            let (p1, p2) = KTree::double_closest_pixel(Some(tree), cur, FAR_AWAY, FAR_AWAY, 0, nb_pixels);
            let cell_width = Pixel::distance(p1, p2) / 4;

            let color = if (Pixel::distance(cur, p1) - Pixel::distance(cur, p2)).abs() < cell_width {
                tools::get_average_color(src.get_argb(p1.x(), p1.y()), src.get_argb(p2.x(), p2.y()))
            } else {
                src.get_argb(p1.x(), p1.y()) // p1 is the closest
            };
            image.set_argb(i, j, color);
        }
    }
}