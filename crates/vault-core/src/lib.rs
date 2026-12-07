//! Kern von FormPly3D Vault: den Bibliotheksordner einlesen, zu Modellen gruppieren,
//! Vorschaubilder und Druckdaten aus den Dateien lesen und alles mit Tags, Notizen und
//! Favoriten in einem lokalen Index halten. Ohne Oberfläche, damit Windows-, iOS- und
//! Android-App denselben Kern nutzen.

pub mod kinds;
pub mod library;
pub mod meta;
pub mod metalog;
pub mod scan;

pub use kinds::{Kind, ModelFormat, PrintFormat};
pub use library::{CategoryCount, Duplicates, Error, FileRow, Library, ModelDetail, ModelRow, Query, RefreshReport, Result, Sort};
pub use meta::{ImageFormat, PrintInfo, Thumbnail};
pub use metalog::{Event, Lock, META_DIR, MetaLog, Seal};
pub use scan::{GroupMode, Progress, ScannedFile, ScannedModel, scan};
