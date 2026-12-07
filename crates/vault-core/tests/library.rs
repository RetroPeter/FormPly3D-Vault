//! Tests gegen eine kleine Bibliothek, aufgebaut wie die Testbibliothek in Dokumente.

use std::fs;
use std::io::Write;
use std::path::Path;
use vault_core::*;

const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];

fn put(root: &Path, rel: &str, data: &[u8]) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

fn put_zip(root: &Path, rel: &str, entries: &[(&str, &[u8])]) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    let mut z = zip::ZipWriter::new(fs::File::create(p).unwrap());
    for (name, data) in entries {
        z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(data).unwrap();
    }
    z.finish().unwrap();
}

const MODEL_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?><model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"><metadata name="Title">Ritter &amp; Schwert</metadata><metadata name="Designer">Peter</metadata><metadata name="Printer">Anycubic Kobra S1</metadata><metadata name="Material">PLA</metadata><metadata name="Nozzle">0.4</metadata><resources><object id="1"><mesh/></object></resources><build/></model>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/><Relationship Target="/Metadata/thumbnail.png" Id="rel1" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail"/></Relationships>"#;

fn library() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    for part in ["Kopf", "Koerper", "Fluegel_links", "Fluegel_rechts", "Sockel"] {
        put(r, &format!("Figuren/Drache/Drache_{part}.stl"), format!("solid {part}").as_bytes());
    }
    put(r, "Figuren/Drache/Foto_fertig_gedruckt.jpg", b"jpg");
    put(r, "Figuren/Drache/Anleitung.pdf", b"%PDF");
    put(r, "Figuren/Drache/Lizenz.txt", b"frei");
    put_zip(
        r,
        "Figuren/Ritter/Ritter_komplett.3mf",
        &[("_rels/.rels", RELS.as_bytes()), ("3D/3dmodel.model", MODEL_XML.as_bytes()), ("Metadata/thumbnail.png", PNG)],
    );
    put(r, "Figuren/Ritter/Ersatz_Schwert.stl", b"solid schwert");
    put(r, "Figuren/Tiere/Katze/Katze.stl", b"solid katze");
    put(r, "Werkstatt/Kabelhalter.stl", b"solid kabelhalter");
    put(r, "Werkstatt/Kabelhalter (Kopie).stl", b"solid kabelhalter");
    for w in [10, 15, 20] {
        put(r, &format!("Werkstatt/Regal-Clips/Clip_{w}mm.stl"), format!("solid clip{w}").as_bytes());
    }
    put_zip(r, "Werkstatt/Schraubendose.3mf", &[("3D/3dmodel.model", b"<model><resources/></model>")]);
    let b64 = "iVBORw0KGgoBAgME"; // the PNG signature + 1 2 3 4
    put(
        r,
        "Werkstatt/Druckdateien/Kabelhalter_PLA_0.2mm.gcode",
        format!(
            "; HEADER_BLOCK_START\n; printer_model: Anycubic Kobra S1\n; filament_type: PLA\n; estimated printing time: 38m 12s\n; filament used [g]: 6.4\n\n; thumbnail begin 16x16 {}\n; {b64}\n; thumbnail end\nG28\nG1 X10\n",
            b64.len()
        )
        .as_bytes(),
    );
    put(r, "Haushalt/Seifenschale.obj", b"v 0 0 0");
    put(r, "Downloads/Vase/files/vase_spiral.stl", b"solid vase");
    put(r, "Downloads/Vase/images/vase.png", PNG);
    put(r, "Downloads/Vase/README.txt", b"vase");
    put_zip(r, "Downloads/lose/Boot.zip", &[("files/boot.stl", b"solid boot"), ("README.txt", b"x")]);
    put_zip(r, "Downloads/lose/nur_bilder.zip", &[("bild.png", PNG)]);
    put(r, "Einzelteil_im_Hauptordner.stl", b"solid kegel");
    put(r, "Notizen.txt", b"lose");
    put(r, ".formply-sync/state.json", b"{}");
    put(r, "Figuren/Drache/Thumbs.db", b"x");
    t
}

fn by_name<'a>(models: &'a [ScannedModel], name: &str) -> &'a ScannedModel {
    models.iter().find(|m| m.name == name).unwrap_or_else(|| panic!("kein Modell {name}: {:#?}", models.iter().map(|m| &m.name).collect::<Vec<_>>()))
}

#[test]
fn folder_mode_groups_like_a_maker_would() {
    let t = library();
    let models = scan(t.path(), GroupMode::PerFolder).unwrap();
    let names: Vec<&str> = models.iter().map(|m| m.name.as_str()).collect();

    let drache = by_name(&models, "Drache");
    assert_eq!(drache.category, ["Figuren"]);
    assert_eq!(drache.parts().count(), 5);
    assert_eq!(drache.files.len(), 8, "Teile, Foto, PDF, Lizenz – ohne Thumbs.db");
    assert_eq!(drache.cover.as_deref(), Some("Figuren/Drache/Foto_fertig_gedruckt.jpg"));
    assert!(drache.files[0].kind.is_printable(), "Teile zuerst");

    assert_eq!(by_name(&models, "Katze").category, ["Figuren", "Tiere"]);
    assert_eq!(by_name(&models, "Ritter").parts().count(), 2);

    // Werkstatt has model subfolders: its loose files are models of their own, and the
    // G-code in "Druckdateien" (a part folder) is one of them
    assert_eq!(by_name(&models, "Kabelhalter").category, ["Werkstatt"]);
    assert_eq!(by_name(&models, "Kabelhalter (Kopie)").key, "f:Werkstatt/Kabelhalter (Kopie).stl");
    assert_eq!(by_name(&models, "Kabelhalter PLA 0.2mm").category, ["Werkstatt"]);
    assert_eq!(by_name(&models, "Regal-Clips").parts().count(), 3);
    assert!(!names.contains(&"Werkstatt"));

    // "files" and "images" belong to the model above them
    let vase = by_name(&models, "Vase");
    assert_eq!(vase.category, ["Downloads"]);
    assert_eq!(vase.parts().count(), 1);
    assert_eq!(vase.cover.as_deref(), Some("Downloads/Vase/images/vase.png"));

    // a ZIP with models counts, one with only pictures is an attachment
    let lose = by_name(&models, "lose");
    assert!(lose.files.iter().any(|f| f.rel.ends_with("Boot.zip")));

    // loose files in the library folder; text files there and hidden folders are ignored
    assert_eq!(by_name(&models, "Einzelteil im Hauptordner").category, Vec::<String>::new());
    assert!(models.iter().all(|m| { m.files.iter().all(|f| !f.rel.contains(".formply-sync") && f.rel != "Notizen.txt") }));
    assert_eq!(models.len(), 12, "{names:?}");
}

#[test]
fn file_mode_makes_every_file_a_model() {
    let t = library();
    let models = scan(t.path(), GroupMode::PerFile).unwrap();
    assert_eq!(models.iter().filter(|m| m.category == ["Figuren"]).count(), 0);
    let kopf = by_name(&models, "Drache Kopf");
    assert_eq!(kopf.category, ["Figuren", "Drache"]);
    assert_eq!(kopf.files.len(), 1);
    // part folders are no category of their own
    assert_eq!(by_name(&models, "vase spiral").category, ["Downloads", "Vase"]);
    assert_eq!(by_name(&models, "Kabelhalter PLA 0.2mm").category, ["Werkstatt"]);
    // 5 Drache + 2 Ritter + Katze + 2 Kabelhalter + 3 Clips + Dose + G-Code + Seifenschale
    // + Vase + Boot.zip + Einzelteil = 19 (das ZIP nur mit Bildern zählt nicht)
    assert_eq!(models.len(), 19);
}

#[test]
fn same_name_picture_is_the_cover_in_file_mode() {
    let t = tempfile::tempdir().unwrap();
    put(t.path(), "Teile/kopf.stl", b"solid");
    put(t.path(), "Teile/Kopf.png", PNG);
    let models = scan(t.path(), GroupMode::PerFile).unwrap();
    assert_eq!(models[0].cover.as_deref(), Some("Teile/Kopf.png"));
}

#[test]
fn index_metadata_search_and_duplicates() {
    let t = library();
    let mut lib = Library::in_memory(t.path()).unwrap();
    let rep = lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!((rep.models, rep.added, rep.removed), (12, 12, 0));
    assert_eq!(rep.hashed, 25, "alle Dateien der Modelle, ohne lose Texte und Systemdateien");

    // nothing changed: nothing is read again
    let rep = lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!((rep.added, rep.removed, rep.hashed), (0, 0, 0));

    // 3MF: thumbnail and metadata
    let all = lib.models(&Query::default()).unwrap();
    let ritter = all.iter().find(|m| m.name == "Ritter").unwrap();
    assert_eq!(ritter.formats, ["3MF", "STL"]);
    let d = lib.model(ritter.id).unwrap();
    let f3mf = d.files.iter().find(|f| f.rel.ends_with(".3mf")).unwrap();
    let info = f3mf.info.as_ref().unwrap();
    assert_eq!(info.printer.as_deref(), Some("Anycubic Kobra S1"));
    assert_eq!(info.material.as_deref(), Some("PLA"));
    assert_eq!(info.nozzle_mm, Some(0.4));
    assert_eq!(info.title.as_deref(), Some("Ritter & Schwert"));
    assert_eq!(ritter.thumb_file, Some(f3mf.id));
    let th = lib.embedded_thumbnail(f3mf.id).unwrap().unwrap();
    assert_eq!((th.data.as_slice(), th.format), (PNG, ImageFormat::Png));
    // a 3MF without a thumbnail
    let dose = all.iter().find(|m| m.name == "Schraubendose").unwrap();
    assert_eq!(dose.thumb_file, None);

    // G-code: thumbnail and print data
    let g = all.iter().find(|m| m.name == "Kabelhalter PLA 0.2mm").unwrap();
    let gf = &lib.model(g.id).unwrap().files[0];
    let gi = gf.info.as_ref().unwrap();
    assert_eq!((gi.time_s, gi.filament_g, gi.material.as_deref()), (Some(38 * 60 + 12), Some(6.4), Some("PLA")));
    assert_eq!(lib.embedded_thumbnail(gf.id).unwrap().unwrap().data, PNG);

    // duplicates by content; the same picture in two models does not count
    fs::write(t.path().join("Figuren/Ritter/Foto.jpg"), b"jpg").unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    // found by fingerprint, shown once the whole content is read
    let d = lib.duplicates().unwrap();
    assert!(d.groups.is_empty() && d.pending == 2 && d.scanned_at.is_none());
    lib.verify_duplicates(&vault_core::Progress::default()).unwrap();
    let d = lib.duplicates().unwrap();
    assert_eq!(d.pending, 0);
    assert!(d.scanned_at.is_some(), "the search is remembered with its time");
    let dups = d.groups;
    assert_eq!(dups.len(), 1);
    assert_eq!(dups[0].len(), 2);
    assert!(dups[0].iter().any(|f| f.rel == "Werkstatt/Kabelhalter (Kopie).stl"));
    // read once: nothing left to read
    assert!(lib.unverified_duplicates().unwrap().is_empty());
    // "intentionally twice" hides the group
    lib.set_dup_ignored(&dups[0][0].sha256, true).unwrap();
    let d = lib.duplicates().unwrap();
    assert!(d.groups.is_empty() && d.ignored == 1);
    lib.set_dup_ignored(&dups[0][0].sha256, false).unwrap();
    assert_eq!(lib.duplicates().unwrap().groups.len(), 1);

    // categories with counts (sub-categories included)
    let cats = lib.categories().unwrap();
    let figuren = cats.iter().find(|c| c.path == ["Figuren"]).unwrap();
    assert_eq!(figuren.models, 3);
    assert!(cats.iter().any(|c| c.path == ["Figuren", "Tiere"] && c.models == 1));

    // tags, favorites, notes and search
    let drache = all.iter().find(|m| m.name == "Drache").unwrap().id;
    let katze = all.iter().find(|m| m.name == "Katze").unwrap().id;
    lib.set_tags(drache, &["Fantasy".into(), " ".into(), "Bemalen".into(), "fantasy".into()]).unwrap();
    lib.add_tag(&[katze], "Tiere").unwrap();
    lib.add_tag(&[drache, katze], "Geschenk").unwrap();
    lib.set_favorite(katze, true).unwrap();
    lib.set_note(drache, "Flügel mit Stützen drucken").unwrap();
    assert_eq!(lib.model(drache).unwrap().row.tags, ["Bemalen", "Fantasy", "Geschenk"]);
    assert_eq!(lib.tags().unwrap(), [("Bemalen".into(), 1), ("Fantasy".into(), 1), ("Geschenk".into(), 2), ("Tiere".into(), 1)]);

    let q = |text: &str| -> Vec<String> {
        let mut v: Vec<String> = lib.models(&Query { text: text.into(), ..Default::default() }).unwrap().into_iter().map(|m| m.name).collect();
        v.sort();
        v
    };
    assert_eq!(q("drache"), ["Drache"]);
    assert_eq!(q("stützen"), ["Drache"], "Notiz wird durchsucht");
    assert_eq!(q("fluegel_links"), ["Drache"], "Dateinamen werden durchsucht");
    assert_eq!(q("geschenk"), ["Drache", "Katze"]);
    assert_eq!(q("figuren tiere"), ["Katze"]);
    let tagged = lib.models(&Query { tags: vec!["geschenk".into(), "TIERE".into()], ..Default::default() }).unwrap();
    assert_eq!(tagged.len(), 1);
    assert_eq!(lib.models(&Query { favorites: true, ..Default::default() }).unwrap()[0].name, "Katze");
    let figs = lib.models(&Query { category: vec!["Figuren".into()], ..Default::default() }).unwrap();
    assert_eq!(figs.len(), 3);
    let gcode = lib.models(&Query { formats: vec!["g-code".into()], ..Default::default() }).unwrap();
    assert_eq!(gcode.len(), 1);
    let by_size = lib.models(&Query { sort: Sort::Size, ..Default::default() }).unwrap();
    assert!(by_size.windows(2).all(|w| w[0].bytes >= w[1].bytes));

    lib.rename_tag("Geschenk", "Fantasy").unwrap();
    assert_eq!(lib.model(katze).unwrap().row.tags, ["Fantasy", "Tiere"]);
    assert!(matches!(lib.set_note(99_999, "x"), Err(Error::NotFound)));
}

#[test]
fn tags_follow_renames_moves_and_mode_changes() {
    let t = library();
    let root = t.path();
    let db = root.join("../vault-test-index.sqlite");
    let _ = fs::remove_file(&db);
    let mut lib = Library::open(&db, root).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    let id = |lib: &Library, name: &str| lib.models(&Query::default()).unwrap().into_iter().find(|m| m.name == name).unwrap().id;
    let drache = id(&lib, "Drache");
    lib.set_tags(drache, &["Fantasy".into()]).unwrap();
    lib.set_note(drache, "Notiz").unwrap();
    lib.set_favorite(drache, true).unwrap();

    // rename and move the folder: same model, same id, tags kept
    fs::create_dir_all(root.join("Archiv")).unwrap();
    fs::rename(root.join("Figuren/Drache"), root.join("Archiv/Drache groß")).unwrap();
    let rep = lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!((rep.moved, rep.added, rep.removed), (1, 0, 0), "{rep:?}");
    let d = lib.model(drache).unwrap();
    assert_eq!((d.row.name.as_str(), d.row.category.clone()), ("Drache groß", vec!["Archiv".to_string()]));
    assert_eq!((d.row.tags.clone(), d.note.as_str(), d.row.favorite), (vec!["Fantasy".to_string()], "Notiz", true));

    // the index survives a restart
    drop(lib);
    let mut lib = Library::open(&db, root).unwrap();
    assert_eq!(lib.model(drache).unwrap().row.tags, ["Fantasy"]);

    // switching to "per file": every part inherits the tags
    lib.refresh(GroupMode::PerFile).unwrap();
    let kopf = id(&lib, "Drache Kopf");
    let k = lib.model(kopf).unwrap();
    assert_eq!((k.row.tags.clone(), k.note.as_str(), k.row.favorite), (vec!["Fantasy".to_string()], "Notiz", true));
    assert!(lib.models(&Query { tags: vec!["Fantasy".into()], ..Default::default() }).unwrap().len() == 5);
    // ... and back: the folder model gets them again
    lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!(lib.model(id(&lib, "Drache groß")).unwrap().row.tags, ["Fantasy"]);

    // a changed file is read again, a deleted model disappears
    fs::write(root.join("Werkstatt/Kabelhalter.stl"), b"solid kabelhalter v2").unwrap();
    fs::remove_dir_all(root.join("Figuren/Tiere")).unwrap();
    let rep = lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!((rep.hashed, rep.removed), (1, 1));
    assert!(lib.duplicates().unwrap().groups.is_empty());
    drop(lib);
    let _ = fs::remove_file(&db);
}

#[test]
fn cover_can_be_chosen_and_reset() {
    let t = library();
    let mut lib = Library::in_memory(t.path()).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    let d = lib.models(&Query::default()).unwrap().into_iter().find(|m| m.name == "Drache").unwrap();
    lib.set_cover(d.id, Some("Figuren/Drache/Anleitung.pdf")).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!(lib.model(d.id).unwrap().row.cover.as_deref(), Some("Figuren/Drache/Anleitung.pdf"));
    lib.set_cover(d.id, None).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!(lib.model(d.id).unwrap().row.cover.as_deref(), Some("Figuren/Drache/Foto_fertig_gedruckt.jpg"));
}

#[test]
fn split_a_folder_into_single_models_and_back() {
    let t = library();
    put(t.path(), "Haushalt/Untersetzer_rund.stl", b"solid untersetzer");
    let mut lib = Library::in_memory(t.path()).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    let find = |lib: &Library, name: &str| lib.models(&Query::default()).unwrap().into_iter().find(|m| m.name == name);
    let haushalt = find(&lib, "Haushalt").unwrap();
    assert_eq!(haushalt.parts, 2);
    lib.set_tags(haushalt.id, &["Küche".into()]).unwrap();

    assert!(lib.split_model(haushalt.id).unwrap());
    let rep = lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!((rep.added, rep.removed), (2, 1), "{rep:?}");
    let schale = find(&lib, "Seifenschale").unwrap();
    assert_eq!(schale.category, ["Haushalt"]);
    assert_eq!(schale.tags, ["Küche"], "die Teile erben die Tags des Ordners");
    assert!(find(&lib, "Haushalt").is_none());
    assert_eq!(lib.split_folders().unwrap().into_iter().collect::<Vec<_>>(), ["Haushalt"]);

    // a single-file model cannot be split
    assert!(!lib.split_model(schale.id).unwrap());

    lib.join_folder("Haushalt").unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    let back = find(&lib, "Haushalt").unwrap();
    assert_eq!((back.parts, back.tags.clone()), (2, vec!["Küche".to_string()]));
}

/// Zwei PCs auf derselben Bibliothek (wie auf einer NAS): Was einer setzt, sieht der andere.
#[test]
fn shared_metadata_between_two_devices() {
    let t = library();
    let db = tempfile::tempdir().unwrap();
    let mut a = Library::open(&db.path().join("a.db"), t.path()).unwrap();
    let mut b = Library::open(&db.path().join("b.db"), t.path()).unwrap();
    a.refresh(GroupMode::PerFolder).unwrap();
    b.refresh(GroupMode::PerFolder).unwrap();
    let id = |l: &Library, name: &str| l.models(&Query::default()).unwrap().into_iter().find(|m| m.name == name).unwrap().id;

    // A had tags before the shared metadata was switched on: they go along once
    let drache_a = id(&a, "Drache");
    a.add_tag(&[drache_a], "Bemalen").unwrap();
    a.set_journal(Some(MetaLog::new(t.path(), "PC-A")));
    b.set_journal(Some(MetaLog::new(t.path(), "PC-B")));
    a.export_snapshot().unwrap();
    b.export_snapshot().unwrap();

    a.set_note(drache_a, "0,16 mm, Stützen nur am Kopf").unwrap();
    a.set_favorite(drache_a, true).unwrap();
    let katze_a = id(&a, "Katze");
    a.split_model(id(&a, "Drache")).unwrap_or(false);
    a.join_folder("Figuren/Drache").unwrap();
    a.set_tags(katze_a, &["Geschenk".into()]).unwrap();

    assert_eq!(b.apply_journal().unwrap(), (true, false));
    let d = b.model(id(&b, "Drache")).unwrap();
    assert_eq!(d.note, "0,16 mm, Stützen nur am Kopf");
    assert!(d.row.favorite);
    assert_eq!(d.row.tags, vec!["Bemalen".to_string()]);
    assert_eq!(b.model(id(&b, "Katze")).unwrap().row.tags, vec!["Geschenk".to_string()]);

    // B removes a tag later; A follows
    b.remove_tag(&[id(&b, "Drache")], "Bemalen").unwrap();
    assert!(a.apply_journal().unwrap().0);
    assert!(a.model(drache_a).unwrap().row.tags.is_empty());
    // nothing new: nothing changes
    assert_eq!(a.apply_journal().unwrap(), (false, false));

    // splitting on one PC splits on the other
    a.split_model(drache_a).unwrap();
    assert_eq!(b.apply_journal().unwrap(), (true, true));
    assert!(b.split_folders().unwrap().contains("Figuren/Drache"));

    // the shared folder itself is never a model
    b.refresh(GroupMode::PerFolder).unwrap();
    assert!(b.models(&Query::default()).unwrap().iter().all(|m| !m.key.contains(".formply-vault")));
}

#[test]
fn a_duplicate_search_is_shared_with_the_other_devices() {
    let t = tempfile::tempdir().unwrap();
    put(t.path(), "Halter/halter.stl", b"solid halter");
    put(t.path(), "Halter Kopie/halter.stl", b"solid halter");
    let db = tempfile::tempdir().unwrap();
    let mut a = Library::open(&db.path().join("a.db"), t.path()).unwrap();
    let mut b = Library::open(&db.path().join("b.db"), t.path()).unwrap();
    for lib in [&mut a, &mut b] {
        lib.refresh(GroupMode::PerFolder).unwrap();
    }
    a.set_journal(Some(MetaLog::new(t.path(), "PC-A")));
    b.set_journal(Some(MetaLog::new(t.path(), "PC-B")));
    a.verify_duplicates(&vault_core::Progress::default()).unwrap();
    assert_eq!(a.duplicates().unwrap().groups.len(), 1);
    // B reads no file: the hashes and the time come with the shared metadata
    assert!(b.duplicates().unwrap().scanned_at.is_none());
    assert!(b.apply_journal().unwrap().0);
    let d = b.duplicates().unwrap();
    assert_eq!((d.groups.len(), d.pending), (1, 0));
    assert_eq!(d.scanned_at, a.duplicates().unwrap().scanned_at);
    assert_eq!(b.apply_journal().unwrap(), (false, false), "nothing new: nothing changes");
}

/// NAS-Ordner wie @eaDir zählen nicht; ein unlesbarer Ordner löscht nichts aus dem Index.
#[test]
fn nas_folders_and_unreadable_folders() {
    let t = library();
    put(t.path(), "Figuren/Drache/@eaDir/Drache_Kopf.stl/SYNOFILE_THUMB_M.jpg", b"jpg");
    put(t.path(), "#recycle/alt.stl", b"solid alt");
    let mut lib = Library::in_memory(t.path()).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    let names: Vec<String> = lib.models(&Query::default()).unwrap().into_iter().map(|m| m.name).collect();
    assert!(!names.iter().any(|n| n == "alt" || n.contains("eaDir")));
    let drache = lib.models(&Query::default()).unwrap().into_iter().find(|m| m.name == "Drache").unwrap();
    lib.set_note(drache.id, "bleibt").unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = t.path().join("Figuren");
        if fs::read_dir(&dir).is_ok() {
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o000)).unwrap();
            let unreadable = fs::read_dir(&dir).is_err(); // root ignores permissions
            let rep = lib.refresh(GroupMode::PerFolder).unwrap();
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
            if unreadable {
                assert_eq!(rep.removed, 0);
                assert_eq!(lib.model(drache.id).unwrap().note, "bleibt");
            }
        }
    }
}

#[test]
fn same_fingerprint_but_different_content_is_no_duplicate() {
    let t = tempfile::tempdir().unwrap();
    let a: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
    let mut b = a.clone();
    b[1_500_000] ^= 1; // between the samples
    put(t.path(), "Baum A/baum.stl", &a);
    put(t.path(), "Baum B/baum.stl", &b);
    let mut lib = Library::in_memory(t.path()).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    assert_eq!(lib.duplicates().unwrap().pending, 2);
    lib.verify_duplicates(&vault_core::Progress::default()).unwrap();
    let d = lib.duplicates().unwrap();
    assert!(d.groups.is_empty() && d.pending == 0);
}

#[test]
fn fingerprint_of_big_files() {
    let t = tempfile::tempdir().unwrap();
    let big: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
    let mut other = big.clone();
    other[1_500_000] ^= 1; // not where a sample is taken
    other[0] ^= 1;
    fs::write(t.path().join("a.stl"), &big).unwrap();
    fs::write(t.path().join("b.stl"), &big).unwrap();
    fs::write(t.path().join("c.stl"), &other).unwrap();
    let f = |n: &str| vault_core::library::fingerprint(&t.path().join(n)).unwrap();
    assert_eq!(f("a.stl"), f("b.stl"));
    assert_ne!(f("a.stl"), f("c.stl"));
    fs::write(t.path().join("small.stl"), b"solid x").unwrap();
    assert_eq!(f("small.stl"), vault_core::library::sha256_file(&t.path().join("small.stl")).unwrap());
}

#[test]
fn an_emptied_folder_keeps_the_index() {
    let t = library();
    let mut lib = Library::in_memory(t.path()).unwrap();
    lib.refresh(GroupMode::PerFolder).unwrap();
    let before = lib.models(&Query::default()).unwrap().len();
    for e in fs::read_dir(t.path()).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) }.unwrap();
    }
    // a share that is not mounted looks empty: tags and notes must not go with it
    assert!(matches!(lib.refresh(GroupMode::PerFolder), Err(Error::EmptyFolder)));
    assert_eq!(lib.models(&Query::default()).unwrap().len(), before);
}

#[test]
fn unchanged_zips_are_not_opened_again() {
    let t = library();
    let mut lib = Library::in_memory(t.path()).unwrap();
    lib.refresh(GroupMode::PerFile).unwrap();
    let cache: std::collections::HashMap<String, (u64, i64, bool)> = serde_json::from_str(&lib.setting("zip_models").unwrap().unwrap()).unwrap();
    assert_eq!(cache["Downloads/lose/Boot.zip"].2, true);
    assert_eq!(cache["Downloads/lose/nur_bilder.zip"].2, false);
    // the index's answer counts while size and time are the same: a broken ZIP still holds models
    let boot = t.path().join("Downloads/lose/Boot.zip");
    let (len, time) = (fs::metadata(&boot).unwrap().len(), fs::metadata(&boot).unwrap().modified().unwrap());
    fs::write(&boot, vec![0u8; len as usize]).unwrap();
    fs::File::options().write(true).open(&boot).unwrap().set_modified(time).unwrap();
    lib.refresh(GroupMode::PerFile).unwrap();
    assert!(lib.models(&Query::default()).unwrap().iter().any(|m| m.name.starts_with("Boot")));
}
