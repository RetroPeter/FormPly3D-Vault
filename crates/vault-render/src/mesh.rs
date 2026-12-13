//! Reading triangle meshes from STL (binary and ASCII), OBJ, 3MF and FormPly3D designs.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::collections::HashMap;
use std::io::{self, BufReader, Read};
use std::path::Path;

/// A triangle mesh: every three points one triangle, in millimetres (or the file's units).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub tris: Vec<[[f32; 3]; 3]>,
}

#[derive(Debug, thiserror::Error)]
pub enum MeshError {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("kein lesbares Netz: {0}")]
    Format(String),
    #[error("Format ohne Netz-Leser")]
    Unsupported,
}

impl Mesh {
    pub fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }

    /// The smallest and the largest corner of the bounding box.
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let mut it = self.tris.iter().flatten().filter(|p| p.iter().all(|c| c.is_finite()));
        let first = *it.next()?;
        let (mut lo, mut hi) = (first, first);
        for p in it {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        Some((lo, hi))
    }

    pub fn translate(&mut self, d: [f32; 3]) {
        for t in &mut self.tris {
            for p in t {
                for i in 0..3 {
                    p[i] += d[i];
                }
            }
        }
    }

    pub fn append(&mut self, other: &Mesh) {
        self.tris.extend_from_slice(&other.tris);
    }
}

/// Reads a mesh by the file's extension (STL, OBJ, 3MF, FormPly3D design).
pub fn load(path: &Path) -> Result<Mesh, MeshError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "stl" => stl(&std::fs::read(path)?),
        "obj" => obj(&std::fs::read(path)?),
        "3mf" => threemf(std::fs::File::open(path)?),
        "formply" => formply(std::fs::File::open(path)?),
        _ => Err(MeshError::Unsupported),
    }
}

/// The largest file read from a ZIP (unpacked).
const ZIP_ENTRY_MAX: u64 = 512 << 20;

/// The meshes in a ZIP (STL, OBJ, 3MF, in subfolders too), without unpacking it.
pub fn load_zip(path: &Path) -> Result<Vec<Mesh>, MeshError> {
    let mut zip = zip::ZipArchive::new(BufReader::new(std::fs::File::open(path)?)).map_err(|e| MeshError::Format(e.to_string()))?;
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let Ok(mut e) = zip.by_index(i) else { continue };
        let Ok(name) = e.name().map(|n| n.to_ascii_lowercase()) else { continue };
        if !e.is_file() || e.size() > ZIP_ENTRY_MAX || name.starts_with("__macosx/") {
            continue;
        }
        let ext = name.rsplit_once('.').map_or("", |(_, x)| x).to_string();
        if !matches!(ext.as_str(), "stl" | "obj" | "3mf") {
            continue;
        }
        let mut b = Vec::with_capacity(e.size() as usize);
        if e.read_to_end(&mut b).is_err() {
            continue;
        }
        let m = match ext.as_str() {
            "stl" => stl(&b),
            "obj" => obj(&b),
            _ => threemf(io::Cursor::new(b)),
        };
        if let Ok(m) = m
            && !m.is_empty()
        {
            out.push(m);
        }
    }
    if out.is_empty() {
        return Err(MeshError::Format("ZIP ohne lesbare 3D-Datei".into()));
    }
    Ok(out)
}

/// All meshes of a file: one for STL/OBJ/3MF, several for a ZIP.
pub fn load_all(path: &Path) -> Result<Vec<Mesh>, MeshError> {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
        load_zip(path)
    } else {
        load(path).map(|m| vec![m])
    }
}

// ---------- FormPly3D design ----------

/// The largest display mesh FormPly3D saves with a design.
const FORMPLY_MESH_MAX: u64 = 8 << 20;

/// A FormPly3D design: the display mesh the app saves with it since 1.0.8 (`cache/preview.bin`
/// in the design's ZIP, one block per body). A design without one (saved by an older version,
/// with a sketch open or a failed step, or too large for the app's limit) has no mesh to read.
pub fn formply(file: impl Read + io::Seek) -> Result<Mesh, MeshError> {
    let mut zip = zip::ZipArchive::new(BufReader::new(file)).map_err(|e| MeshError::Format(e.to_string()))?;
    let part = zip.by_name("cache/preview.bin").map_err(|_| MeshError::Format("Design ohne Anzeige-Netz".into()))?;
    let mut b = Vec::new();
    // one byte past the limit shows a part that is too large, whatever size it declares
    part.take(FORMPLY_MESH_MAX + 1).read_to_end(&mut b)?;
    if b.len() as u64 > FORMPLY_MESH_MAX {
        return Err(MeshError::Format("Anzeige-Netz zu groß".into()));
    }
    let mut out = Mesh::default();
    let mut rest = b.as_slice();
    while !rest.is_empty() {
        rest = formply_body(rest, &mut out).ok_or_else(|| MeshError::Format("Anzeige-Netz beschädigt".into()))?;
    }
    Ok(out)
}

/// Adds one body's triangles and returns the bytes after its block; `None` when the block is
/// damaged. A block: "SCMESH01" or "SCMESH02", the number of coordinates and of corner indices
/// (u64, little-endian; "02" also the number of normal coordinates), then the coordinates (f64),
/// the indices (u32) and the normals (f64, not needed here).
fn formply_body<'a>(b: &'a [u8], out: &mut Mesh) -> Option<&'a [u8]> {
    let shaded = match b.get(..8)? {
        b"SCMESH01" => false,
        b"SCMESH02" => true,
        _ => return None,
    };
    // no count is larger than the block itself, so the sizes below cannot overflow
    let count = |at: usize| usize::try_from(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?)).ok().filter(|n| *n <= b.len());
    let (coords, corners) = (count(8)?, count(16)?);
    let (normals, header) = if shaded { (count(24)?, 32) } else { (0, 24) };
    let indices = header + coords * 8;
    let end = indices + corners * 4 + normals * 8;
    if coords % 3 != 0 || corners % 3 != 0 || end > b.len() {
        return None;
    }
    let point = |i: usize| -> Option<[f32; 3]> {
        let index = u32::from_le_bytes(b.get(indices + i * 4..indices + i * 4 + 4)?.try_into().ok()?) as usize;
        let at = header + index.checked_mul(24).filter(|_| index < coords / 3)?;
        let c = |k: usize| Some(f64::from_le_bytes(b.get(at + k * 8..at + k * 8 + 8)?.try_into().ok()?) as f32);
        Some([c(0)?, c(1)?, c(2)?])
    };
    out.tris.reserve(corners / 3);
    for t in 0..corners / 3 {
        out.tris.push([point(t * 3)?, point(t * 3 + 1)?, point(t * 3 + 2)?]);
    }
    b.get(end..)
}

// ---------- STL ----------

/// STL, binary or ASCII.
pub fn stl(b: &[u8]) -> Result<Mesh, MeshError> {
    if b.len() >= 84 {
        let n = u32::from_le_bytes([b[80], b[81], b[82], b[83]]) as usize;
        // binary when the size fits exactly (some writers start ASCII-looking with "solid")
        let need = n.checked_mul(50).and_then(|x| x.checked_add(84));
        if need == Some(b.len()) || (!b.starts_with(b"solid") && need.is_some_and(|need| b.len() >= need)) {
            let mut tris = Vec::with_capacity(n);
            for i in 0..n {
                let o = 84 + i * 50 + 12;
                let f = |k: usize| f32::from_le_bytes([b[o + k * 4], b[o + k * 4 + 1], b[o + k * 4 + 2], b[o + k * 4 + 3]]);
                tris.push([[f(0), f(1), f(2)], [f(3), f(4), f(5)], [f(6), f(7), f(8)]]);
            }
            return Ok(Mesh { tris });
        }
    }
    let text = String::from_utf8_lossy(b);
    let mut tris = Vec::new();
    let mut cur: Vec<[f32; 3]> = Vec::with_capacity(3);
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if it.next() != Some("vertex") {
            continue;
        }
        let v: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
        if v.len() != 3 {
            return Err(MeshError::Format("STL: kaputte vertex-Zeile".into()));
        }
        cur.push([v[0], v[1], v[2]]);
        if cur.len() == 3 {
            tris.push([cur[0], cur[1], cur[2]]);
            cur.clear();
        }
    }
    if tris.is_empty() {
        return Err(MeshError::Format("STL ohne Dreiecke".into()));
    }
    Ok(Mesh { tris })
}

// ---------- OBJ ----------

/// Wavefront OBJ (geometry only; polygons are split into fans).
pub fn obj(b: &[u8]) -> Result<Mesh, MeshError> {
    let text = String::from_utf8_lossy(b);
    let mut verts: Vec<[f32; 3]> = Vec::new();
    let mut tris = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("v") => {
                let v: Vec<f32> = it.take(3).filter_map(|x| x.parse().ok()).collect();
                if v.len() == 3 {
                    verts.push([v[0], v[1], v[2]]);
                }
            }
            Some("f") => {
                let idx: Vec<usize> = it
                    .filter_map(|t| {
                        let i: i64 = t.split('/').next()?.parse().ok()?;
                        let n = verts.len() as i64;
                        let i = if i < 0 { n + i } else { i - 1 };
                        (0..n).contains(&i).then_some(i as usize)
                    })
                    .collect();
                for k in 1..idx.len().saturating_sub(1) {
                    tris.push([verts[idx[0]], verts[idx[k]], verts[idx[k + 1]]]);
                }
            }
            _ => {}
        }
    }
    if tris.is_empty() {
        return Err(MeshError::Format("OBJ ohne Flächen".into()));
    }
    Ok(Mesh { tris })
}

// ---------- 3MF ----------

type Transform = [f32; 12]; // 3MF order: m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32

const IDENTITY: Transform = [1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.];

fn apply(t: &Transform, p: [f32; 3]) -> [f32; 3] {
    [
        p[0] * t[0] + p[1] * t[3] + p[2] * t[6] + t[9],
        p[0] * t[1] + p[1] * t[4] + p[2] * t[7] + t[10],
        p[0] * t[2] + p[1] * t[5] + p[2] * t[8] + t[11],
    ]
}

/// a then b
fn compose(a: &Transform, b: &Transform) -> Transform {
    let r = |i: usize, j: usize| a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j] + if i == 3 { b[9 + j] } else { 0.0 };
    [r(0, 0), r(0, 1), r(0, 2), r(1, 0), r(1, 1), r(1, 2), r(2, 0), r(2, 1), r(2, 2), r(3, 0), r(3, 1), r(3, 2)]
}

fn parse_transform(s: &str) -> Transform {
    let v: Vec<f32> = s.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    if v.len() == 12 { v.try_into().unwrap_or(IDENTITY) } else { IDENTITY }
}

#[derive(Default)]
struct Object {
    verts: Vec<[f32; 3]>,
    tris: Vec<[usize; 3]>,
    components: Vec<(String, String, Transform)>, // path ("" = same file), object id, transform
}

#[derive(Default)]
struct ModelFile {
    objects: HashMap<String, Object>,
    build: Vec<(String, String, Transform)>,
}

fn attr(e: &BytesStart<'_>, name: &[u8]) -> Option<String> {
    e.attributes().flatten().find(|a| a.key.local_name().as_ref() == name).map(|a| String::from_utf8_lossy(&a.value).into_owned())
}

fn attr_f(e: &BytesStart<'_>, name: &[u8]) -> f32 {
    attr(e, name).and_then(|v| v.parse().ok()).unwrap_or(0.0)
}

fn parse_model(src: impl io::BufRead) -> Result<ModelFile, MeshError> {
    let mut r = Reader::from_reader(src);
    let mut buf = Vec::new();
    let mut mf = ModelFile::default();
    let mut cur: Option<(String, Object)> = None;
    loop {
        let ev = r.read_event_into(&mut buf).map_err(|e| MeshError::Format(e.to_string()))?;
        let (e, end) = match &ev {
            Event::Start(e) => (Some(e), false),
            Event::Empty(e) => (Some(e), true),
            Event::End(e) => {
                if e.local_name().as_ref() == b"object"
                    && let Some((id, o)) = cur.take()
                {
                    mf.objects.insert(id, o);
                }
                buf.clear();
                continue;
            }
            Event::Eof => break,
            _ => (None, false),
        };
        if let Some(e) = e {
            match e.local_name().as_ref() {
                b"object" => {
                    let o = (attr(e, b"id").unwrap_or_default(), Object::default());
                    if end {
                        mf.objects.insert(o.0, o.1);
                    } else {
                        cur = Some(o);
                    }
                }
                b"vertex" => {
                    if let Some((_, o)) = cur.as_mut() {
                        o.verts.push([attr_f(e, b"x"), attr_f(e, b"y"), attr_f(e, b"z")]);
                    }
                }
                b"triangle" => {
                    if let Some((_, o)) = cur.as_mut() {
                        let i = |n: &[u8]| attr(e, n).and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
                        o.tris.push([i(b"v1"), i(b"v2"), i(b"v3")]);
                    }
                }
                b"component" => {
                    if let Some((_, o)) = cur.as_mut() {
                        o.components.push((attr(e, b"path").unwrap_or_default(), attr(e, b"objectid").unwrap_or_default(), attr(e, b"transform").map_or(IDENTITY, |t| parse_transform(&t))));
                    }
                }
                b"item" => mf.build.push((attr(e, b"path").unwrap_or_default(), attr(e, b"objectid").unwrap_or_default(), attr(e, b"transform").map_or(IDENTITY, |t| parse_transform(&t)))),
                _ => {}
            }
        }
        buf.clear();
    }
    Ok(mf)
}

/// 3MF: all parts of the print plate, with their transformations (Bambu/Orca projects too,
/// whose meshes lie in files of their own under `3D/Objects/`).
pub fn threemf(file: impl Read + io::Seek) -> Result<Mesh, MeshError> {
    let mut zip = zip::ZipArchive::new(BufReader::new(file)).map_err(|e| MeshError::Format(e.to_string()))?;
    let names: Vec<String> = zip.file_names().filter_map(|n| n.ok().map(|n| n.into_owned())).collect();
    let mut files: HashMap<String, ModelFile> = HashMap::new();
    for n in names.iter().filter(|n| n.to_ascii_lowercase().ends_with(".model")) {
        let e = zip.by_name(n).map_err(|e| MeshError::Format(e.to_string()))?;
        files.insert(format!("/{}", n.trim_start_matches('/')), parse_model(BufReader::new(e))?);
    }
    let root = files.keys().find(|k| k.eq_ignore_ascii_case("/3D/3dmodel.model")).cloned().or_else(|| files.keys().next().cloned()).ok_or_else(|| MeshError::Format("3MF ohne Modell".into()))?;
    let mut out = Mesh::default();
    let build = files[&root].build.clone();
    for (path, id, t) in build {
        let file = if path.is_empty() { root.clone() } else { path };
        emit(&files, &file, &id, &t, 0, &mut out);
    }
    if out.is_empty() {
        // no build items: take every mesh as is
        for f in files.values() {
            for o in f.objects.values() {
                push_object(o, &IDENTITY, &mut out);
            }
        }
    }
    if out.is_empty() {
        return Err(MeshError::Format("3MF ohne Netz".into()));
    }
    Ok(out)
}

fn emit(files: &HashMap<String, ModelFile>, file: &str, id: &str, t: &Transform, depth: usize, out: &mut Mesh) {
    if depth > 16 {
        return;
    }
    let Some(o) = files.get(file).and_then(|f| f.objects.get(id)) else { return };
    push_object(o, t, out);
    for (path, cid, ct) in &o.components {
        let f = if path.is_empty() { file.to_string() } else { format!("/{}", path.trim_start_matches('/')) };
        emit(files, &f, cid, &compose(ct, t), depth + 1, out);
    }
}

fn push_object(o: &Object, t: &Transform, out: &mut Mesh) {
    for tri in &o.tris {
        if let (Some(a), Some(b), Some(c)) = (o.verts.get(tri[0]), o.verts.get(tri[1]), o.verts.get(tri[2])) {
            out.tris.push([apply(t, *a), apply(t, *b), apply(t, *c)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body's block as FormPly3D writes it: `normals` makes it the shaded kind.
    fn formply_block(points: &[[f64; 3]], corners: &[u32], normals: bool) -> Vec<u8> {
        let mut b = if normals { b"SCMESH02".to_vec() } else { b"SCMESH01".to_vec() };
        b.extend((points.len() as u64 * 3).to_le_bytes());
        b.extend((corners.len() as u64).to_le_bytes());
        if normals {
            b.extend((corners.len() as u64 * 3).to_le_bytes());
        }
        b.extend(points.iter().flatten().flat_map(|c| c.to_le_bytes()));
        b.extend(corners.iter().flat_map(|i| i.to_le_bytes()));
        if normals {
            b.extend(corners.iter().flat_map(|_| [0f64, 0., 1.]).flat_map(|c| c.to_le_bytes()));
        }
        b
    }

    fn design(preview: Option<&[u8]>) -> io::Cursor<Vec<u8>> {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file("container.json", stored).unwrap();
        z.write_all(b"{}").unwrap();
        if let Some(p) = preview {
            z.start_file("cache/preview.bin", stored).unwrap();
            z.write_all(p).unwrap();
        }
        z.finish().unwrap()
    }

    #[test]
    fn formply_design_gives_the_bodies_of_its_display_mesh() {
        let square = [[0., 0., 0.], [10., 0., 0.], [10., 10., 0.], [0., 10., 0.]];
        let mut bin = formply_block(&square, &[0, 1, 2, 0, 2, 3], true);
        bin.extend(formply_block(&[[0., 0., 5.], [1., 0., 5.], [0., 1., 5.]], &[0, 1, 2], false));
        let m = formply(design(Some(&bin))).unwrap();
        assert_eq!(m.tris.len(), 3);
        assert_eq!(m.tris[1], [[0., 0., 0.], [10., 10., 0.], [0., 10., 0.]]);
        assert_eq!(m.tris[2], [[0., 0., 5.], [1., 0., 5.], [0., 1., 5.]]);
    }

    #[test]
    fn formply_design_without_or_with_a_damaged_display_mesh_is_refused() {
        // saved by an older version: no display mesh
        assert!(formply(design(None)).is_err());
        let good = formply_block(&[[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]], &[0, 1, 2], true);
        // cut short, a corner that points past the points, an unknown kind, counts beyond the block
        let mut past = good.clone();
        past[32 + 9 * 8..32 + 9 * 8 + 4].copy_from_slice(&3u32.to_le_bytes());
        let mut kind = good.clone();
        kind[7] = b'9';
        let mut huge = good.clone();
        huge[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
        for damaged in [&good[..good.len() - 1], &past, &kind, &huge, &good[..20]] {
            assert!(formply(design(Some(damaged))).is_err());
        }
        // rubbish after a whole block
        let mut trailing = good.clone();
        trailing.extend(b"x");
        assert!(formply(design(Some(&trailing))).is_err());
    }

    #[test]
    fn stl_ascii_and_binary() {
        let a = b"solid x\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid x\n";
        assert_eq!(stl(a).unwrap().tris, [[[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]]]);
        // binary whose header starts with "solid" (common)
        let mut b = b"solid but binary".to_vec();
        b.resize(80, 0);
        b.extend(1u32.to_le_bytes());
        for v in [0f32, 0., 1., 0., 0., 0., 2., 0., 0., 0., 2., 0.] {
            b.extend(v.to_le_bytes());
        }
        b.extend([0, 0]);
        assert_eq!(stl(&b).unwrap().tris, [[[0., 0., 0.], [2., 0., 0.], [0., 2., 0.]]]);
    }

    #[test]
    fn obj_faces() {
        let m = obj(b"v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1/1/1 2/2/2 3/3/3 4/4/4\nf -4 -3 -2\n").unwrap();
        assert_eq!(m.tris.len(), 3);
    }

    #[test]
    fn transforms() {
        let t = parse_transform("1 0 0 0 1 0 0 0 1 10 20 30");
        assert_eq!(apply(&t, [1., 2., 3.]), [11., 22., 33.]);
        let rot90z = parse_transform("0 1 0 -1 0 0 0 0 1 0 0 0");
        assert_eq!(apply(&rot90z, [1., 0., 0.]), [0., 1., 0.]);
        // child transform, then the item's
        let c = compose(&rot90z, &t);
        assert_eq!(apply(&c, [1., 0., 0.]), [10., 21., 30.]);
    }
}
