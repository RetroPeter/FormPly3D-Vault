//! Ein kleiner Software-Renderer: Dreiecke schräg von oben, weich schattiert, kantengeglättet,
//! auf transparentem Grund. Keine Grafikkarte nötig.

use crate::mesh::Mesh;
use std::collections::HashMap;

/// Ein RGBA-Bild (nicht vormultipliziert), Zeile für Zeile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Image {
    /// Anteil der Pixel, auf denen etwas zu sehen ist.
    pub fn coverage(&self) -> f32 {
        let n = self.rgba.chunks(4).filter(|p| p[3] > 0).count();
        n as f32 / (self.width * self.height) as f32
    }

    /// Als PNG kodieren.
    pub fn png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.width, self.height);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_compression(png::Compression::Balanced);
            let mut w = enc.write_header().expect("PNG header");
            w.write_image_data(&self.rgba).expect("PNG data");
        }
        out
    }
}

/// Aussehen der Vorschau.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// Kantenlänge des quadratischen Bildes in Pixeln.
    pub size: u32,
    /// Farbe unten und oben im Bild (linear verlaufend), RGB 0..1.
    pub color_bottom: [f32; 3],
    pub color_top: [f32; 3],
    /// Blickrichtung: Drehung um die Hochachse und Höhe über dem Boden, in Grad.
    pub azimuth: f32,
    pub elevation: f32,
    /// Freier Rand, Anteil der Bildgröße.
    pub margin: f32,
    /// Abtastungen je Pixel und Achse (Kantenglättung): 3 = scharf, 1 = schnell.
    pub supersample: u32,
    /// Wie viele Threads zeichnen (1 = nur der aufrufende).
    pub threads: usize,
}

impl Default for Style {
    /// Die FormPly-Farben: Orange unten, Pink oben.
    fn default() -> Style {
        Style {
            size: 512,
            color_bottom: srgb(0xFF, 0x7A, 0x3D),
            color_top: srgb(0xFF, 0x2E, 0x7E),
            azimuth: -55.0,
            elevation: 28.0,
            margin: 0.07,
            supersample: 3,
            threads: 1,
        }
    }
}

/// sRGB-Farbe in lineare Werte.
pub fn srgb(r: u8, g: u8, b: u8) -> [f32; 3] {
    let f = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    [f(r), f(g), f(b)]
}

fn to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5) as u8
}

type V = [f32; 3];
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V) -> V {
    let l = dot(a, a).sqrt();
    if l > 0.0 { mul(a, 1.0 / l) } else { a }
}

/// Ein Netz, fertig zum Zeichnen: Flächen- und Eckennormalen sind einmal berechnet, damit
/// ein Bild aus anderem Blickwinkel nur noch zeichnen muss (Drehen in der Vorschau).
#[derive(Debug, Clone, Default)]
pub struct Prepared {
    tris: Vec<[V; 3]>,
    /// Normale je Ecke (weich, an scharfen Kanten die Flächennormale).
    normals: Vec<[V; 3]>,
}

impl Prepared {
    pub fn new(mesh: &Mesh) -> Prepared {
        let tris: Vec<[V; 3]> = mesh
            .tris
            .iter()
            .filter(|t| t.iter().flatten().all(|c| c.is_finite()))
            .filter(|t| {
                let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                dot(n, n) > 0.0
            })
            .copied()
            .collect();
        if tris.is_empty() {
            return Prepared::default();
        }
        // smooth normals: welded vertices; a corner keeps the face normal across sharp edges
        let (bb_lo, bb_hi) = bounds(&tris);
        let q = dot(sub(bb_hi, bb_lo), sub(bb_hi, bb_lo)).sqrt().max(1e-9) * 1e-5;
        let key = |p: V| ((p[0] / q).round() as i64, (p[1] / q).round() as i64, (p[2] / q).round() as i64);
        let mut ids: HashMap<(i64, i64, i64), u32> = HashMap::with_capacity(tris.len());
        let mut corner: Vec<[u32; 3]> = Vec::with_capacity(tris.len());
        let mut face_n: Vec<V> = Vec::with_capacity(tris.len());
        for t in &tris {
            face_n.push(cross(sub(t[1], t[0]), sub(t[2], t[0]))); // length = 2 × area: area-weighted
            let mut c = [0u32; 3];
            for (k, &p) in t.iter().enumerate() {
                let next = ids.len() as u32;
                c[k] = *ids.entry(key(p)).or_insert(next);
            }
            corner.push(c);
        }
        let mut vn = vec![[0f32; 3]; ids.len()];
        for (c, n) in corner.iter().zip(&face_n) {
            for &v in c {
                vn[v as usize] = add(vn[v as usize], *n);
            }
        }
        let crease = 50f32.to_radians().cos();
        let normals = corner
            .iter()
            .zip(&face_n)
            .map(|(c, f)| {
                let f = norm(*f);
                std::array::from_fn(|k| {
                    let v = norm(vn[c[k] as usize]);
                    if dot(v, f) >= crease { v } else { f }
                })
            })
            .collect();
        Prepared { tris, normals }
    }

    pub fn triangles(&self) -> usize {
        self.tris.len()
    }

    /// Ein grobes Abbild für das flüssige Drehen: Ecken werden auf ein Raster mit `cells`
    /// Zellen entlang der längsten Seite zusammengezogen, Dreiecke, die dabei zerfallen,
    /// fallen weg. Die Normalen bleiben die des feinen Netzes.
    pub fn simplified(&self, cells: u32) -> Prepared {
        if self.tris.is_empty() {
            return Prepared::default();
        }
        let (lo, hi) = bounds(&self.tris);
        let ext = sub(hi, lo);
        let cell = ext[0].max(ext[1]).max(ext[2]).max(1e-9) / cells.max(1) as f32;
        let snap = |p: V| -> (i32, i32, i32) { (((p[0] - lo[0]) / cell) as i32, ((p[1] - lo[1]) / cell) as i32, ((p[2] - lo[2]) / cell) as i32) };
        // each cell's vertex: the mean of the vertices that fell into it
        let mut sum: HashMap<(i32, i32, i32), (V, u32)> = HashMap::new();
        for t in &self.tris {
            for &p in t {
                let e = sum.entry(snap(p)).or_insert(([0.0; 3], 0));
                e.0 = add(e.0, p);
                e.1 += 1;
            }
        }
        let mut seen: std::collections::HashSet<[(i32, i32, i32); 3]> = std::collections::HashSet::new();
        let mut out = Prepared::default();
        for (t, n) in self.tris.iter().zip(&self.normals) {
            let k = [snap(t[0]), snap(t[1]), snap(t[2])];
            if k[0] == k[1] || k[1] == k[2] || k[0] == k[2] {
                continue;
            }
            let mut sorted = k;
            sorted.sort();
            if !seen.insert(sorted) {
                continue;
            }
            let p = k.map(|c| {
                let (s, n) = sum[&c];
                mul(s, 1.0 / n as f32)
            });
            if dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), cross(sub(p[1], p[0]), sub(p[2], p[0]))) == 0.0 {
                continue;
            }
            out.tris.push(p);
            out.normals.push(*n);
        }
        out
    }
}

fn bounds(tris: &[[V; 3]]) -> (V, V) {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for t in tris {
        for p in t {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
    }
    (lo, hi)
}

/// Zeichnet das Netz (Z zeigt nach oben, wie beim 3D-Druck).
pub fn render(mesh: &Mesh, style: &Style) -> Image {
    render_prepared(&Prepared::new(mesh), style)
}

/// Zeichnet ein vorbereitetes Netz; mehrmals aus verschiedenen Winkeln ist das billig.
pub fn render_prepared(p: &Prepared, style: &Style) -> Image {
    let ss = style.supersample.clamp(1, 4);
    let size = style.size.max(8);
    let w = size * ss;
    if p.tris.is_empty() {
        return Image { width: size, height: size, rgba: vec![0; (size * size * 4) as usize] };
    }

    // camera: orthographic, looking at the model from `azimuth`, `elevation`
    let (az, el) = (style.azimuth.to_radians(), style.elevation.to_radians());
    let eye = [el.cos() * az.cos(), el.cos() * az.sin(), el.sin()]; // towards the viewer
    let right = norm(cross([0., 0., 1.], eye));
    let up = cross(eye, right);
    let proj = |p: V| [dot(p, right), dot(p, up), dot(p, eye)];

    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for t in &p.tris {
        for &v in t.iter() {
            let q = proj(v);
            lo = [lo[0].min(q[0]), lo[1].min(q[1])];
            hi = [hi[0].max(q[0]), hi[1].max(q[1])];
        }
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-9);
    let scale = w as f32 * (1.0 - 2.0 * style.margin) / span;
    let center = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let to_screen = |q: V| [w as f32 / 2.0 + (q[0] - center[0]) * scale, w as f32 / 2.0 - (q[1] - center[1]) * scale, q[2]];
    // every triangle on screen once; the bands below only pick what touches them
    let screen: Vec<[V; 3]> = p.tris.iter().map(|t| [to_screen(proj(t[0])), to_screen(proj(t[1])), to_screen(proj(t[2]))]).collect();

    // lights (in camera space terms): key from upper left, fill from the right, soft sky
    let mut light = Light {
        eye,
        key: norm(add(add(mul(eye, 0.75), mul(up, 0.55)), mul(right, -0.45))),
        fill: norm(add(mul(eye, 0.4), mul(right, 0.8))),
        bottom: style.color_bottom,
        top: style.color_top,
        half: [0.0; 3],
        w,
    };
    light.half = norm(add(light.key, eye));

    let mut color = vec![[0f32; 3]; (w * w) as usize];
    let mut depth = vec![f32::NEG_INFINITY; (w * w) as usize];
    let threads = style.threads.clamp(1, 64).min(w as usize);
    let rows = (w as usize).div_ceil(threads);
    std::thread::scope(|scope| {
        for (b, (c, d)) in color.chunks_mut(rows * w as usize).zip(depth.chunks_mut(rows * w as usize)).enumerate() {
            let (screen, normals, light) = (&screen, &p.normals, &light);
            let y_lo = (b * rows) as u32;
            let mut job = move || draw_band(screen, normals, light, y_lo, c, d);
            if threads == 1 { job() } else { drop(scope.spawn(job)) }
        }
    });

    // downsample: average colour of covered samples, alpha = coverage
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let (mut c, mut n) = ([0f32; 3], 0u32);
            for sy in 0..ss {
                for sx in 0..ss {
                    let i = ((y * ss + sy) * w + x * ss + sx) as usize;
                    if depth[i] > f32::NEG_INFINITY {
                        c = add(c, color[i]);
                        n += 1;
                    }
                }
            }
            if n > 0 {
                let o = ((y * size + x) * 4) as usize;
                let c = mul(c, 1.0 / n as f32);
                rgba[o] = to_srgb(c[0]);
                rgba[o + 1] = to_srgb(c[1]);
                rgba[o + 2] = to_srgb(c[2]);
                rgba[o + 3] = ((n * 255 + ss * ss / 2) / (ss * ss)) as u8;
            }
        }
    }
    Image { width: size, height: size, rgba }
}

struct Light {
    eye: V,
    key: V,
    fill: V,
    half: V,
    bottom: V,
    top: V,
    w: u32,
}

/// Zeichnet alle Dreiecke in einen Streifen von Zeilen ab `y_lo` (`color`/`depth` sind
/// genau dieser Streifen).
fn draw_band(screen: &[[V; 3]], normals: &[[V; 3]], l: &Light, y_lo: u32, color: &mut [V], depth: &mut [f32]) {
    let w = l.w;
    let y_hi = y_lo + (depth.len() / w as usize) as u32 - 1;
    for (s, ns) in screen.iter().zip(normals) {
        let area = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1]) - (s[2][0] - s[0][0]) * (s[1][1] - s[0][1]);
        if area.abs() < 1e-12 {
            continue;
        }
        let y0 = (s.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor() as i64).max(y_lo as i64);
        let y1 = (s.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil() as i64).min(y_hi as i64);
        if y0 > y1 {
            continue;
        }
        let x0 = s.iter().map(|p| p[0]).fold(f32::MAX, f32::min).floor().max(0.0) as u32;
        let x1 = (s.iter().map(|p| p[0]).fold(f32::MIN, f32::max).ceil() as i64).clamp(0, w as i64 - 1) as u32;
        if x0 > x1 {
            continue;
        }
        let inv = 1.0 / area;
        for y in y0 as u32..=y1 as u32 {
            let py = y as f32 + 0.5;
            let row = ((y - y_lo) * w) as usize;
            for x in x0..=x1 {
                let px = x as f32 + 0.5;
                let w0 = ((s[1][0] - px) * (s[2][1] - py) - (s[2][0] - px) * (s[1][1] - py)) * inv;
                let w1 = ((s[2][0] - px) * (s[0][1] - py) - (s[0][0] - px) * (s[2][1] - py)) * inv;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * s[0][2] + w1 * s[1][2] + w2 * s[2][2];
                let idx = row + x as usize;
                if z <= depth[idx] {
                    continue;
                }
                depth[idx] = z;
                let mut n = norm(add(add(mul(ns[0], w0), mul(ns[1], w1)), mul(ns[2], w2)));
                if dot(n, l.eye) < 0.0 {
                    n = mul(n, -1.0); // inside of open meshes and flipped normals
                }
                let diffuse = 0.62 * dot(n, l.key).max(0.0) + 0.18 * dot(n, l.fill).max(0.0);
                let sky = 0.16 + 0.06 * n[2]; // up-facing a bit brighter
                // never more than full light: bright faces keep their colour instead of
                // washing out to white
                let diffuse = (diffuse + sky).min(1.0) - sky;
                let spec = 0.18 * dot(n, l.half).max(0.0).powf(40.0);
                let t = 1.0 - (py / w as f32);
                let base = add(mul(l.bottom, 1.0 - t), mul(l.top, t));
                let rim = 0.10 * (1.0 - dot(n, l.eye).max(0.0)).powf(3.0);
                color[idx] = add(mul(base, diffuse + sky), [spec + rim; 3]);
            }
        }
    }
}
