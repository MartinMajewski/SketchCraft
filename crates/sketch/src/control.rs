//! Control points: the grab points of an element and the atomic drag of one of them
//! (`specs/012-geometry-control-points/data-model.md`, L1).
use crate::Id;
use sketchcraft_geom::Point;

/// The identity of a control point inside one element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKey {
    /// A sketch point: a vertex or a centre.
    Point(Id),
    /// The circle radius point at 0 degrees.
    Circumference,
    /// A polygon corner, `0..sides`.
    Corner(u32),
}

/// A control point of one element, at its model position in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlPoint {
    pub key: ControlKey,
    pub pos: Point,
}
