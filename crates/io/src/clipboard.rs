//! The clipboard text of copied sketch geometry (research D13; contracts/project-file.md,
//! "Clipboard text").
use crate::FileError;
use serde::{Deserialize, Serialize};
use sketchcraft_sketch::Sketch;

/// The version of the clipboard text.
// shortcut: clipboard geometry must have the same format version, migrate it when a format 2 exists.
pub const GEOMETRY_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Clip {
    sketchcraft_geometry: u32,
    sketch: Sketch,
}

/// The text for the system clipboard. Projected parts never come along.
pub fn geometry_to_text(sketch: &Sketch) -> String {
    let mut sketch = sketch.clone();
    sketch.projections.clear();
    sketch.elements.retain(|e| e.link.is_none());
    sketch.points.retain(|p| p.link.is_none());
    serde_json::to_string(&Clip {
        sketchcraft_geometry: GEOMETRY_VERSION,
        sketch,
    })
    .unwrap_or_default()
}

/// `None`: the text is not SketchCraft geometry, so a paste does nothing.
pub fn geometry_from_text(text: &str) -> Option<Result<Sketch, FileError>> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let version = value.get("sketchcraft_geometry")?;
    Some(match version.as_u64() {
        Some(v) if v == u64::from(GEOMETRY_VERSION) => serde_json::from_value::<Clip>(value)
            .map(|c| c.sketch)
            .map_err(|e| FileError::Damaged(e.to_string())),
        Some(v) if v > u64::from(GEOMETRY_VERSION) => Err(FileError::Newer {
            file: u32::try_from(v).unwrap_or(u32::MAX),
            supported: GEOMETRY_VERSION,
        }),
        _ => Err(FileError::Damaged(
            "The copied geometry has a wrong version.".into(),
        )),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchcraft_doc::Project;

    fn outline() -> Sketch {
        let p = Project::sample("t");
        let v = p.pages[0].layers();
        let s = &v
            .iter()
            .find(|v| v.layer.name == "Outline")
            .unwrap()
            .layer
            .sketch;
        let ids: Vec<_> = s.elements.iter().map(|e| e.id).collect();
        s.extract(&ids)
    }

    #[test]
    fn round_trip() {
        let s = outline();
        assert_eq!(geometry_from_text(&geometry_to_text(&s)), Some(Ok(s)));
    }

    #[test]
    fn other_text_is_not_geometry() {
        assert_eq!(geometry_from_text("hello"), None);
        assert_eq!(geometry_from_text(r#"{"a":1}"#), None);
    }

    #[test]
    fn a_different_version_is_refused() {
        let text = geometry_to_text(&outline())
            .replace("\"sketchcraft_geometry\":1", "\"sketchcraft_geometry\":2");
        assert!(matches!(
            geometry_from_text(&text),
            Some(Err(FileError::Newer { file: 2, .. }))
        ));
        let text = geometry_to_text(&outline())
            .replace("\"sketchcraft_geometry\":1", "\"sketchcraft_geometry\":0");
        assert!(matches!(
            geometry_from_text(&text),
            Some(Err(FileError::Damaged(_)))
        ));
    }
}
