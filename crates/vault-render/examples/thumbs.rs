//! Preview pictures for all models of a folder: `cargo run --release --example thumbs -- <folder> <target>`
use std::time::Instant;
use vault_core::{GroupMode, Library, Query};

fn main() {
    let mut a = std::env::args().skip(1);
    let root = std::path::PathBuf::from(a.next().expect("Ordner"));
    let out = std::path::PathBuf::from(a.next().expect("Zielordner"));
    std::fs::create_dir_all(&out).unwrap();
    let mut lib = Library::in_memory(&root).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    for m in lib.models(&Query::default()).unwrap() {
        let d = lib.model(m.id).unwrap();
        let files: Vec<_> = d.files.iter().filter(|f| vault_render::can_render(&f.rel)).map(|f| lib.path_of(&f.rel)).collect();
        let t = Instant::now();
        match vault_render::render_files(&files, &vault_render::Style::default()) {
            Some(img) => {
                std::fs::write(out.join(format!("{}.png", m.name)), img.png()).unwrap();
                println!("{:<28} {:>2} Teile  {:>5} ms", m.name, files.len(), t.elapsed().as_millis());
            }
            None => println!("{:<28} keine Vorschau (eingebettet: {})", m.name, m.thumb_file.is_some()),
        }
    }
}
