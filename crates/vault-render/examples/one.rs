fn main() {
    let files: Vec<String> = std::env::args().skip(2).collect();
    let out = std::env::args().nth(1).unwrap();
    let parts: Vec<_> = files.iter().map(|f| vault_render::load(std::path::Path::new(f)).unwrap()).collect();
    for (f, m) in files.iter().zip(&parts) { println!("{f}: {} Dreiecke {:?}", m.tris.len(), m.bounds()); }
    let n = parts.len();
    let p = vault_render::plate(parts);
    println!("Platte: {:?}", p.bounds());
    std::fs::write(out, vault_render::render(&p, &vault_render::style_for(n, &Default::default())).png()).unwrap();
}
