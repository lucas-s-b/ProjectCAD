//! DWG import and export (CADCraft reads and writes DWG the same way) through `acadrust` (MPL-2.0, used
//! unmodified): a DWG file goes through acadrust's DXF writer into the DXF importer, and the DXF export goes through
//! acadrust's DXF reader into a DWG 2018 file.
use crate::dxf_in::{ImportError, ImportReport, from_dxf};
use acadrust::types::DxfVersion;
use acadrust::{DwgReader, DwgWriter, DxfReader, DxfWriter};
use cad_document::{Document, SketchId};
use std::io::Cursor;

/// The document of a DWG file: its entities as the DXF importer reads them (lines, circles, arcs, polylines,
/// ellipses, splines, text, points and the rest it knows), with the same report of what was left out.
pub fn from_dwg(bytes: &[u8], name: &str) -> Result<(Document, ImportReport), ImportError> {
    let bad = |e: acadrust::DxfError| ImportError::Format(format!("DWG: {e}"));
    let cad = DwgReader::from_stream(Cursor::new(bytes.to_vec())).read().map_err(bad)?;
    let dxf = DxfWriter::new(&cad).write_to_vec().map_err(bad)?;
    from_dxf(&String::from_utf8_lossy(&dxf), name)
}

/// The visible 2D entities of `sketch` as a DWG 2018 (AC1032) file: what `to_dxf` writes, converted by acadrust.
pub fn to_dwg(doc: &Document, sketch: SketchId) -> Result<Vec<u8>, String> {
    let dxf = crate::to_dxf(doc, sketch);
    let mut cad = DxfReader::from_reader(Cursor::new(dxf.into_bytes())).and_then(|r| r.read()).map_err(|e| format!("DWG: {e}"))?;
    cad.version = DxfVersion::AC1032;
    DwgWriter::write_to_vec(&cad).map_err(|e| format!("DWG: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use cad_geometry::Shape;

    #[test]
    fn a_drawing_survives_dwg_out_and_back() {
        let doc = sample::doc();
        let dwg = to_dwg(&doc, 0).unwrap();
        // "AC1032" opens every DWG 2018 file.
        assert_eq!(&dwg[..6], b"AC1032");
        let (back, _) = from_dwg(&dwg, "back").unwrap();
        let kinds = |d: &Document| {
            let mut k: Vec<&str> = d.entities().filter(|e| !e.shape.is_solid()).map(|e| e.shape.kind()).collect();
            k.sort_unstable();
            k
        };
        // As through DXF: the rectangle comes back as a closed polyline, the dimension exploded into lines and text.
        for kind in ["Arc", "Circle", "Line", "Polyline", "Text"] {
            assert!(kinds(&back).contains(&kind), "{kind} missing: {:?}", kinds(&back));
        }
        let line = |d: &Document| d.entities().find_map(|e| matches!(e.shape, Shape::Line { .. }).then(|| e.shape.clone()));
        assert_eq!(line(&back), line(&doc));
    }

    #[test]
    fn garbage_is_an_error() {
        assert!(from_dwg(b"not a dwg file", "x").is_err());
    }
}
