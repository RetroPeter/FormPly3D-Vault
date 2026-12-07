//! Zeitmessung: Drehen eines großen Netzes (cargo run --release --example drehen).
use std::time::Instant;
use vault_render::{Mesh, Prepared, Style, render, render_prepared};

fn main() {
    let n = 1000; // 2 Mio. Dreiecke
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
    let m = Mesh { tris };
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let t = Instant::now();
    render(&m, &Style { size: 400, supersample: 3, ..Style::default() });
    println!("bisher (jedes Bild):      {:>6} ms", t.elapsed().as_millis());
    let t = Instant::now();
    let fine = Prepared::new(&m);
    let coarse = fine.simplified(180);
    println!("einmal vorbereiten:       {:>6} ms ({} → {} Dreiecke)", t.elapsed().as_millis(), fine.triangles(), coarse.triangles());
    let t = Instant::now();
    render_prepared(&coarse, &Style { size: 400, supersample: 1, threads, ..Style::default() });
    println!("beim Ziehen (je Bild):    {:>6} ms", t.elapsed().as_millis());
    let t = Instant::now();
    render_prepared(&fine, &Style { size: 400, supersample: 2, threads, ..Style::default() });
    println!("nach dem Loslassen:       {:>6} ms ({threads} Threads)", t.elapsed().as_millis());
}
