//! Vorschaubilder für FormPly3D Vault: STL, OBJ und 3MF lesen und ohne Grafikkarte zeichnen.
//! Mehrere Teile eines Modells (eine Figur aus fünf STLs) liegen dabei nebeneinander wie auf
//! der Druckplatte.

pub mod mesh;
pub mod raster;

pub use mesh::{Mesh, MeshError, load, load_all, load_zip};
pub use raster::{Image, Prepared, Style, render, render_prepared};

use std::path::Path;

/// Höchstens so viele Teile kommen auf ein Vorschaubild (die größten).
pub const MAX_PARTS: usize = 16;

/// Legt die Teile nebeneinander auf eine gedachte Druckplatte: jedes steht auf Z = 0, die
/// größten zuerst, in Reihen ungefähr so breit wie tief.
pub fn plate(parts: Vec<Mesh>) -> Mesh {
    let mut items: Vec<(Mesh, [f32; 3])> = parts
        .into_iter()
        .filter_map(|m| {
            let (lo, hi) = m.bounds()?;
            Some((m, [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]))
        })
        .collect();
    items.sort_by(|a, b| (b.1[0] * b.1[1]).total_cmp(&(a.1[0] * a.1[1])));
    items.truncate(MAX_PARTS);
    if items.len() == 1 {
        return items.pop().map(|(m, _)| m).unwrap_or_default();
    }
    let total: f32 = items.iter().map(|(_, s)| s[0] * s[1]).sum();
    let biggest = items.iter().map(|(_, s)| s[0].max(s[1])).fold(0.0, f32::max);
    let gap = biggest * 0.08;
    let row_width = (total.sqrt() * 1.25).max(biggest);
    // rows from the back to the front: the viewer looks from -Y, so the biggest parts go to
    // the back and nothing small hides behind them
    let mut out = Mesh::default();
    let (mut x, mut y, mut row_depth) = (0.0f32, 0.0f32, 0.0f32);
    for (mut m, s) in items {
        if x > 0.0 && x + s[0] > row_width {
            x = 0.0;
            y -= row_depth + gap;
            row_depth = 0.0;
        }
        let (lo, hi) = m.bounds().expect("filtered above");
        m.translate([x - lo[0], y - hi[1], -lo[2]]);
        out.append(&m);
        x += s[0] + gap;
        row_depth = row_depth.max(s[1]);
    }
    out
}

/// Blick für ein Modell aus `parts` Teilen: mehrere Teile etwas steiler von oben, damit
/// sie sich weniger verdecken.
pub fn style_for(parts: usize, base: &Style) -> Style {
    let mut s = base.clone();
    if parts > 1 {
        s.elevation = s.elevation.max(38.0);
    }
    s
}

/// Höhe über dem Boden, aus der ein Modell gut zu sehen ist: flache Teile (Schilder,
/// Wappen, Untersetzer) von weit oben, mehrere Teile etwas steiler, sonst schräg.
pub fn suggested_elevation(mesh: &Mesh, parts: usize) -> f32 {
    let base = if parts > 1 { 38.0 } else { 28.0 };
    let Some((lo, hi)) = mesh.bounds() else { return base };
    let h = hi[2] - lo[2];
    let foot = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    if foot > 0.0 && h < foot * 0.15 {
        62.0
    } else if foot > 0.0 && h < foot * 0.35 {
        base.max(45.0)
    } else {
        base
    }
}

/// Vorschau für die Dateien eines Modells. Dateien ohne Netz-Leser oder mit Fehlern werden
/// übersprungen; `None`, wenn keine einzige lesbar war.
pub fn render_files<P: AsRef<Path>>(files: &[P], style: &Style) -> Option<Image> {
    render_parts(load_parts(files), style)
}

/// Vorschau für schon geladene Teile (siehe [`load_parts`]); `None` ohne Teile.
pub fn render_parts(parts: Vec<Mesh>, style: &Style) -> Option<Image> {
    if parts.is_empty() {
        return None;
    }
    let n = parts.len();
    let plate = plate(parts);
    let mut s = style.clone();
    s.elevation = suggested_elevation(&plate, n);
    Some(render(&plate, &s))
}

/// Die Netze aller Dateien (ZIPs liefern mehrere); unlesbare werden übersprungen.
pub fn load_parts<P: AsRef<Path>>(files: &[P]) -> Vec<Mesh> {
    files.iter().filter_map(|f| load_all(f.as_ref()).ok()).flatten().filter(|m| !m.is_empty()).collect()
}

/// Ob es für diese Datei einen Netz-Leser gibt.
pub fn can_render(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".stl") || n.ends_with(".obj") || n.ends_with(".3mf") || n.ends_with(".zip")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(s: f32, at: [f32; 3]) -> Mesh {
        let v = |x: f32, y: f32, z: f32| [at[0] + x * s, at[1] + y * s, at[2] + z * s];
        let q = |a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]| [[a, b, c], [a, c, d]];
        let mut tris = Vec::new();
        for f in [
            q(v(0., 0., 0.), v(0., 1., 0.), v(1., 1., 0.), v(1., 0., 0.)),
            q(v(0., 0., 1.), v(1., 0., 1.), v(1., 1., 1.), v(0., 1., 1.)),
            q(v(0., 0., 0.), v(1., 0., 0.), v(1., 0., 1.), v(0., 0., 1.)),
            q(v(1., 1., 0.), v(0., 1., 0.), v(0., 1., 1.), v(1., 1., 1.)),
            q(v(0., 1., 0.), v(0., 0., 0.), v(0., 0., 1.), v(0., 1., 1.)),
            q(v(1., 0., 0.), v(1., 1., 0.), v(1., 1., 1.), v(1., 0., 1.)),
        ] {
            tris.extend(f);
        }
        Mesh { tris }
    }

    #[test]
    fn plate_puts_parts_side_by_side_on_the_floor() {
        let m = plate(vec![cube(10., [0., 0., 5.]), cube(10., [0., 0., -3.]), cube(20., [100., 100., 100.])]);
        let (lo, hi) = m.bounds().unwrap();
        assert_eq!(lo[2], 0.0);
        assert!((hi[0] - lo[0]) * (hi[1] - lo[1]) >= 600.0, "nebeneinander, nicht übereinander");
        assert_eq!(hi[2], 20.0);
    }

    #[test]
    fn renders_something_centered_and_transparent_around() {
        let img = render(&cube(10., [0., 0., 0.]), &Style { size: 64, ..Style::default() });
        assert_eq!((img.width, img.height, img.rgba.len()), (64, 64, 64 * 64 * 4));
        let cov = img.coverage();
        assert!(cov > 0.2 && cov < 0.9, "coverage {cov}");
        assert_eq!(img.rgba[3], 0, "Ecke bleibt transparent");
        let mid = ((32 * 64 + 32) * 4) as usize;
        assert_eq!(img.rgba[mid + 3], 255);
        assert!(img.png().starts_with(&[0x89, b'P', b'N', b'G']));
    }

    #[test]
    fn empty_and_broken_input() {
        assert_eq!(render(&Mesh::default(), &Style { size: 16, ..Style::default() }).coverage(), 0.0);
        let nan = Mesh { tris: vec![[[f32::NAN, 0., 0.], [1., 0., 0.], [0., 1., 0.]]] };
        assert_eq!(render(&nan, &Style { size: 16, ..Style::default() }).coverage(), 0.0);
        assert!(render_files(&["/gibt/es/nicht.stl"], &Style::default()).is_none());
    }
}

#[cfg(test)]
mod prepared_tests {
    use super::*;

    fn ball(n: usize) -> Mesh {
        // a finely split sphere: many triangles
        let p = |i: usize, j: usize| {
            let (t, f) = (std::f32::consts::PI * i as f32 / n as f32, 2.0 * std::f32::consts::PI * j as f32 / n as f32);
            [10.0 * t.sin() * f.cos(), 10.0 * t.sin() * f.sin(), 10.0 * t.cos()]
        };
        let mut tris = Vec::new();
        for i in 0..n {
            for j in 0..n {
                tris.push([p(i, j), p(i + 1, j), p(i + 1, j + 1)]);
                tris.push([p(i, j), p(i + 1, j + 1), p(i, j + 1)]);
            }
        }
        Mesh { tris }
    }

    #[test]
    fn prepared_and_threads_draw_the_same_picture() {
        let m = ball(40);
        let style = Style { size: 96, ..Style::default() };
        let one = render(&m, &style);
        let many = render_prepared(&Prepared::new(&m), &Style { threads: 5, ..style.clone() });
        assert_eq!(one, many);
    }

    #[test]
    fn coarse_mesh_is_smaller_and_looks_alike() {
        let p = Prepared::new(&ball(120));
        let c = p.simplified(30);
        assert!(c.triangles() < p.triangles() / 4, "{} → {}", p.triangles(), c.triangles());
        let s = Style { size: 64, supersample: 1, ..Style::default() };
        let (a, b) = (render_prepared(&p, &s).coverage(), render_prepared(&c, &s).coverage());
        assert!((a - b).abs() < 0.03, "{a} vs {b}");
    }
}

#[cfg(test)]
mod zip_tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn renders_the_parts_inside_a_zip_and_looks_down_on_flat_ones() {
        let dir = std::env::temp_dir().join(format!("vault-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("wappen.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
        let flat = b"solid w\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 50 0 0\nvertex 0 50 0\nendloop\nendfacet\nfacet normal 0 0 1\nouter loop\nvertex 0 0 2\nvertex 50 0 2\nvertex 0 50 2\nendloop\nendfacet\nendsolid w\n";
        for name in ["files/wappen.stl", "files/wappen_klein.stl"] {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(flat).unwrap();
        }
        z.start_file("README.txt", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b"x").unwrap();
        z.finish().unwrap();
        assert!(can_render("Wappen.ZIP"));
        let parts = load_parts(&[&p]);
        assert_eq!(parts.len(), 2);
        assert_eq!(suggested_elevation(&plate(parts), 2), 62.0);
        assert!(render_files(&[&p], &Style { size: 32, ..Style::default() }).is_some_and(|i| i.coverage() > 0.05));
        std::fs::remove_dir_all(dir).ok();
    }
}
