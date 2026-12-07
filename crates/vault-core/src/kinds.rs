//! Was für eine Datei ist das? Nach der Endung, ohne die Datei zu öffnen.

use serde::{Deserialize, Serialize};

/// Die Art einer Datei in der Bibliothek.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Ein druckbares oder konstruierbares Modell (STL, 3MF, STEP, .formply …).
    Model(ModelFormat),
    /// Eine fertig geslicte Druckdatei.
    Print(PrintFormat),
    Image,
    Document,
    Archive,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelFormat {
    Stl,
    ThreeMf,
    Obj,
    Step,
    Iges,
    Formply,
    Ply,
    Gltf,
    Amf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrintFormat {
    Gcode,
    Bgcode,
}

impl Kind {
    /// Die Art nach der Dateiendung (Groß-/Kleinschreibung egal).
    pub fn of(name: &str) -> Kind {
        let lower = name.to_ascii_lowercase();
        let ext = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
        use ModelFormat::*;
        match ext {
            "stl" => Kind::Model(Stl),
            "3mf" => Kind::Model(ThreeMf),
            "obj" => Kind::Model(Obj),
            "step" | "stp" => Kind::Model(Step),
            "iges" | "igs" => Kind::Model(Iges),
            "formply" => Kind::Model(Formply),
            "ply" => Kind::Model(Ply),
            "gltf" | "glb" => Kind::Model(Gltf),
            "amf" => Kind::Model(Amf),
            "gcode" | "gco" | "g" => Kind::Print(PrintFormat::Gcode),
            "bgcode" => Kind::Print(PrintFormat::Bgcode),
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" => Kind::Image,
            "pdf" | "txt" | "md" | "html" | "htm" | "doc" | "docx" | "odt" | "rtf" => Kind::Document,
            "zip" | "7z" | "rar" => Kind::Archive,
            _ => Kind::Other,
        }
    }

    /// Modell oder Druckdatei: Dateien, um die es in der Bibliothek geht.
    pub fn is_printable(self) -> bool {
        matches!(self, Kind::Model(_) | Kind::Print(_))
    }

    /// Kurzer Name für Anzeige und Filter, z. B. "STL" oder "G-Code".
    pub fn label(self) -> &'static str {
        use ModelFormat::*;
        match self {
            Kind::Model(Stl) => "STL",
            Kind::Model(ThreeMf) => "3MF",
            Kind::Model(Obj) => "OBJ",
            Kind::Model(Step) => "STEP",
            Kind::Model(Iges) => "IGES",
            Kind::Model(Formply) => "FormPly",
            Kind::Model(Ply) => "PLY",
            Kind::Model(Gltf) => "glTF",
            Kind::Model(Amf) => "AMF",
            Kind::Print(PrintFormat::Gcode) => "G-Code",
            Kind::Print(PrintFormat::Bgcode) => "BG-Code",
            Kind::Image => "Bild",
            Kind::Document => "Dokument",
            Kind::Archive => "Archiv",
            Kind::Other => "Datei",
        }
    }
}

/// Unterordner, die zu einem Modell gehören und keine eigene Kategorie sind, wie Download-
/// Seiten sie anlegen ("files", "images" …). Ihr Inhalt zählt zum Modell darüber.
pub fn is_part_folder(name: &str) -> bool {
    const NAMES: &[&str] = &[
        "files",
        "file",
        "stl",
        "stls",
        "stl files",
        "3mf",
        "step",
        "obj",
        "models",
        "model",
        "parts",
        "teile",
        "images",
        "image",
        "img",
        "imgs",
        "pictures",
        "pics",
        "photos",
        "fotos",
        "bilder",
        "renders",
        "render",
        "gcode",
        "gcodes",
        "print files",
        "druckdateien",
        "prints",
        "docs",
        "documents",
        "instructions",
        "anleitung",
        "anleitungen",
        "manual",
        "supports",
        "supported",
        "presupported",
        "pre-supported",
        "unsupported",
        "lychee",
        "chitubox",
        "source",
        "sources",
        "cad",
        "extras",
    ];
    let n = name.trim().to_ascii_lowercase();
    NAMES.contains(&n.as_str())
}

/// Dateien und Ordner, die der Vault nie anfasst (versteckt, Sync- und Systemordner).
pub fn is_ignored(name: &str) -> bool {
    name.starts_with('.')
        || name.starts_with("~$")
        || matches!(
            name.to_ascii_lowercase().as_str(),
            "thumbs.db" | "desktop.ini" | "__macosx" | "$recycle.bin" | "system volume information"
                // NAS: Synology (@eaDir holds a preview folder for every file), QNAP
                | "@eadir" | "@recycle" | "@tmp" | "@sharebin" | "#recycle" | "#snapshot" | "@recently-snapshot"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(Kind::of("Drache_Kopf.STL"), Kind::Model(ModelFormat::Stl));
        assert_eq!(Kind::of("a.stp"), Kind::Model(ModelFormat::Step));
        assert_eq!(Kind::of("x.gcode"), Kind::Print(PrintFormat::Gcode));
        assert_eq!(Kind::of("Foto.JPG"), Kind::Image);
        assert_eq!(Kind::of("README"), Kind::Other);
        assert!(Kind::of("a.3mf").is_printable());
        assert!(!Kind::of("a.pdf").is_printable());
        assert!(is_part_folder("Files") && is_part_folder("Pre-Supported") && !is_part_folder("Drache"));
        assert!(is_ignored(".formply-sync") && is_ignored("Thumbs.db") && !is_ignored("Drache"));
        assert!(is_ignored("@eaDir") && is_ignored("#recycle") && is_ignored("#snapshot") && !is_ignored("#1 Benchy.stl"));
    }
}
