//! Liest einen Ordner ein und zeigt, was der Vault daraus macht:
//! `cargo run --example scan -- <ordner> [pro-datei]`
use vault_core::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let root = std::path::PathBuf::from(args.next().expect("Ordner angeben"));
    let mode = if args.next().as_deref() == Some("pro-datei") { GroupMode::PerFile } else { GroupMode::PerFolder };
    let mut lib = Library::in_memory(&root).unwrap();
    let rep = lib.refresh(mode).unwrap();
    println!("{rep:?}\n");
    for m in lib.models(&Query { sort: Sort::Category, ..Default::default() }).unwrap() {
        let cat = if m.category.is_empty() { "–".to_string() } else { m.category.join(" › ") };
        println!(
            "{cat:<28} {:<26} {:>2} Teile  {:<12} {}",
            m.name,
            m.parts,
            m.formats.join(","),
            if m.thumb_file.is_some() { "eingebettete Vorschau" } else { m.cover.as_deref().map_or("", |_| "Titelbild") }
        );
    }
    lib.verify_duplicates(&vault_core::Progress::default()).unwrap();
    let d = lib.duplicates().unwrap().groups;
    println!("\nDuplikate: {}", d.iter().map(|g| g.iter().map(|f| f.rel.as_str()).collect::<Vec<_>>().join(" = ")).collect::<Vec<_>>().join("; "));
}
