//! The core of FormPly3D Vault: reading the library folder, grouping it into models,
//! reading preview pictures and print data from the files and keeping it all, with tags,
//! notes and favourites, in a local index. Without an interface, so the Windows, iOS and
//! Android apps use the same core.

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
