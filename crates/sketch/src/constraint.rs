//! Constraints: a kind with an optional value, and the points and elements that it binds.
use crate::{Id, Ref, Shape, Sketch, SketchError};
use serde::{Deserialize, Serialize};

/// What a constraint does. Values are millimetres (Distance, Radius) or degrees (Angle).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ConstraintKind {
    Fixed,
    Coincident,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Tangent,
    Equal,
    Symmetric,
    Distance(f64),
    Radius(f64),
    Angle(f64),
}

impl ConstraintKind {
    pub const fn name(&self) -> &'static str {
        match self {
            ConstraintKind::Fixed => "Fixed",
            ConstraintKind::Coincident => "Coincident",
            ConstraintKind::Horizontal => "Horizontal",
            ConstraintKind::Vertical => "Vertical",
            ConstraintKind::Parallel => "Parallel",
            ConstraintKind::Perpendicular => "Perpendicular",
            ConstraintKind::Tangent => "Tangent",
            ConstraintKind::Equal => "Equal",
            ConstraintKind::Symmetric => "Symmetric",
            ConstraintKind::Distance(_) => "Distance",
            ConstraintKind::Radius(_) => "Radius",
            ConstraintKind::Angle(_) => "Angle",
        }
    }

    pub fn label(&self) -> String {
        match self {
            ConstraintKind::Distance(d) => format!("Distance {d:.2} mm"),
            ConstraintKind::Radius(r) => format!("Radius {r:.2} mm"),
            ConstraintKind::Angle(a) => format!("Angle {a:.1}°"),
            other => other.name().to_owned(),
        }
    }

    /// The value rules (data-model.md, `Constraint.kind`).
    pub fn check_value(&self) -> Result<(), SketchError> {
        match *self {
            ConstraintKind::Distance(d) if !d.is_finite() || d < 0.0 => Err(SketchError::BadValue(
                "A distance must be a number of 0 mm or more.",
            )),
            ConstraintKind::Radius(r) if !r.is_finite() || r <= 0.0 => Err(SketchError::BadValue(
                "A radius must be a number of more than 0 mm.",
            )),
            ConstraintKind::Angle(a) if !a.is_finite() => {
                Err(SketchError::BadValue("An angle must be a number."))
            }
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Constraint {
    pub id: Id,
    pub kind: ConstraintKind,
    pub refs: Vec<Ref>,
}

/// The class of one reference, for the reference table.
#[derive(Clone, Copy, PartialEq)]
enum Class {
    Point,
    Line,
    /// A circle or an arc.
    Round,
    /// A point element or a polygon.
    Other,
}

/// Checks `refs` against the reference table of `kind` (spec FR-013, data-model.md
/// `Constraint.refs`): all refs exist in `sketch`, are different, and have the accepted classes.
pub fn check_refs(kind: &ConstraintKind, refs: &[Ref], sketch: &Sketch) -> Result<(), SketchError> {
    let mut classes = Vec::with_capacity(refs.len());
    for (i, r) in refs.iter().enumerate() {
        if refs[..i].contains(r) {
            return Err(SketchError::WrongRefs(kind.clone()));
        }
        let class = match *r {
            Ref::Point(id) => sketch.point(id).map(|_| Class::Point),
            Ref::Element(id) => sketch.element(id).map(|e| match e.shape {
                Shape::Line { .. } => Class::Line,
                Shape::Circle { .. } | Shape::Arc { .. } => Class::Round,
                Shape::Point { .. } | Shape::Polygon { .. } => Class::Other,
            }),
        };
        classes.push(class.ok_or(SketchError::UnknownRef(*r))?);
    }
    use Class::{Line as L, Other as O, Point as P, Round as R};
    use ConstraintKind as K;
    let ok = matches!(
        (kind, classes.as_slice()),
        (K::Fixed, [P | L | R | O])
            | (K::Coincident, [P, P] | [P, L | R])
            | (K::Horizontal | K::Vertical, [L] | [P, P])
            | (K::Parallel | K::Perpendicular | K::Angle(_), [L, L])
            | (K::Tangent, [L, R] | [R, R])
            | (K::Equal, [L, L] | [R, R])
            | (K::Symmetric, [P, P, L])
            | (K::Distance(_), [P, P] | [P, L])
            | (K::Radius(_), [R])
    );
    if ok {
        Ok(())
    } else {
        Err(SketchError::WrongRefs(kind.clone()))
    }
}
