//! Projections between the sketches of one page (data-model.md `Projection`, research D6).
use crate::{Ids, Page};
use sketchcraft_geom::Point;
use sketchcraft_sketch::{Id, Ref, Shape, Sketch, SketchError};

/// The positions that a projection of `source` copies, or `None` if the source is gone or is
/// not a point or a line.
fn source_positions(sketch: &Sketch, source: Ref) -> Option<Vec<Point>> {
    match source {
        Ref::Point(id) => Some(vec![sketch.point(id)?.pos]),
        Ref::Element(id) => match sketch.element(id)?.shape {
            Shape::Line { a, b } => Some(vec![sketch.point(a)?.pos, sketch.point(b)?.pos]),
            _ => None,
        },
    }
}

impl Page {
    /// Projects a point or a line of `source_layer` into the sketch of `target`. Refuses the
    /// same layer (FR-025), a locked target, a loop of projections (FR-024), and other sources.
    pub fn project(
        &mut self,
        ids: &mut Ids,
        target: Id,
        source_layer: Id,
        source: Ref,
    ) -> Result<Id, SketchError> {
        if target == source_layer {
            return Err(SketchError::SameSketch);
        }
        let views = self.layers();
        let t = views
            .iter()
            .find(|v| v.layer.id == target)
            .ok_or(SketchError::NotFound(target))?;
        if t.locked {
            return Err(SketchError::LockedLayer);
        }
        let s = self
            .layer(source_layer)
            .ok_or(SketchError::NotFound(source_layer))?;
        let at = source_positions(&s.sketch, source).ok_or(match source {
            Ref::Point(_) => SketchError::UnknownRef(source),
            Ref::Element(id) if s.sketch.element(id).is_none() => SketchError::UnknownRef(source),
            Ref::Element(_) => SketchError::BadValue("Only a point or a line can be projected."),
        })?;
        let name = s.sketch.ref_name(source);
        if self.reaches(source_layer, target) {
            return Err(SketchError::Cycle);
        }
        let layer = self
            .layer_mut(target)
            .ok_or(SketchError::NotFound(target))?;
        layer
            .sketch
            .add_projection(ids, source_layer, source, &at, name)
    }

    /// True if `from` projects from `to`, directly or through other layers (depth-first).
    fn reaches(&self, from: Id, to: Id) -> bool {
        let mut stack = vec![from];
        let mut seen = Vec::new();
        while let Some(id) = stack.pop() {
            if id == to {
                return true;
            }
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            if let Some(l) = self.layer(id) {
                stack.extend(l.sketch.projections.iter().map(|p| p.source_layer));
            }
        }
        false
    }

    /// Removes a projection, its parts and the constraints that bind them. The source does not
    /// change.
    pub fn remove_projection(&mut self, target: Id, id: Id) -> Result<(), SketchError> {
        self.layer_mut(target)
            .ok_or(SketchError::NotFound(target))?
            .sketch
            .remove_projection(id)
    }

    /// Copies the source positions into all projections of the page, or marks them lost.
    /// The visible and locked states of the source do not matter. Returns true on a change.
    pub fn refresh_projections(&mut self) -> bool {
        let mut any = false;
        // A projection of a projection needs one pass per link; there are no loops (FR-024).
        for _ in 0..=self.layers().len() {
            let updates: Vec<(Id, Id, Option<Vec<Point>>)> = self
                .layers()
                .iter()
                .flat_map(|v| {
                    v.layer.sketch.projections.iter().map(|p| {
                        let at = self
                            .layer(p.source_layer)
                            .and_then(|s| source_positions(&s.sketch, p.source));
                        (v.layer.id, p.id, at)
                    })
                })
                .collect();
            let mut changed = false;
            for (layer, id, at) in updates {
                if let Some(l) = self.layer_mut(layer) {
                    changed |= l.sketch.update_projection(id, at.as_deref());
                }
            }
            if !changed {
                break;
            }
            any = true;
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Layer, LayerNode};
    use sketchcraft_sketch::ConstraintKind;

    /// A page with layers A (a line) and B (empty), and the line id.
    fn page() -> (Page, Ids, Id, Id, Id) {
        let mut ids = Ids::default();
        let mut page = Page::new(&mut ids, "p");
        let mut a = Layer::new(&mut ids, "A");
        let p0 = a.sketch.add_point(&mut ids, Point::new(0.0, 0.0)).unwrap();
        let p1 = a.sketch.add_point(&mut ids, Point::new(10.0, 0.0)).unwrap();
        let line = a
            .sketch
            .add_element(&mut ids, "Edge", Shape::Line { a: p0, b: p1 })
            .unwrap();
        let b = Layer::new(&mut ids, "B");
        let (aid, bid) = (a.id, b.id);
        page.layers = vec![LayerNode::Layer(a), LayerNode::Layer(b)];
        (page, ids, aid, bid, line)
    }

    fn line_of(page: &Page, layer: Id, pr: Id) -> Vec<Point> {
        let s = &page.layer(layer).unwrap().sketch;
        s.projection_points(pr)
            .iter()
            .map(|&p| s.point(p).unwrap().pos)
            .collect()
    }

    #[test]
    fn projection_follows_its_source() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let first = page
            .layer(a)
            .unwrap()
            .sketch
            .element(line)
            .unwrap()
            .shape
            .points()[0];
        page.layer_mut(a)
            .unwrap()
            .sketch
            .move_point(first, Point::new(5.0, 5.0))
            .unwrap();
        assert!(page.refresh_projections());
        assert_eq!(
            line_of(&page, b, pr),
            [Point::new(5.0, 5.0), Point::new(10.0, 0.0)]
        );
        assert!(!page.refresh_projections());
    }

    #[test]
    fn projected_parts_are_read_only_and_take_constraints() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.layer_mut(b).unwrap().sketch;
        let pts = s.projection_points(pr);
        let el = s.elements[0].id;
        let before = s.clone();
        assert_eq!(
            s.move_point(pts[0], Point::new(1.0, 1.0)),
            Err(SketchError::ReadOnly(pts[0]))
        );
        assert_eq!(s.delete_element(el), Err(SketchError::ReadOnly(el)));
        let q = s.add_point(&mut ids, Point::new(3.0, 4.0)).unwrap();
        assert_eq!(
            s.add_element(&mut ids, "x", Shape::Line { a: q, b: pts[0] }),
            Err(SketchError::ReadOnly(pts[0]))
        );
        s.points.retain(|p| p.id != q);
        assert_eq!(*s, before);
        let c = s.add_point(&mut ids, Point::new(3.0, 4.0)).unwrap();
        let circle = s
            .add_element(
                &mut ids,
                "Hole",
                Shape::Circle {
                    center: c,
                    radius: 1.0,
                },
            )
            .unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Distance(4.0),
            vec![Ref::Point(c), Ref::Element(el)],
        )
        .unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Tangent,
            vec![Ref::Element(el), Ref::Element(circle)],
        )
        .unwrap();
    }

    #[test]
    fn source_delete_marks_lost_and_keeps_the_rest() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.layer_mut(b).unwrap().sketch;
        let el = s.elements[0].id;
        let c = s.add_point(&mut ids, Point::new(3.0, 4.0)).unwrap();
        s.add_constraint(
            &mut ids,
            ConstraintKind::Distance(4.0),
            vec![Ref::Point(c), Ref::Element(el)],
        )
        .unwrap();
        page.layer_mut(a)
            .unwrap()
            .sketch
            .delete_element(line)
            .unwrap();
        assert!(page.refresh_projections());
        let s = &page.layer(b).unwrap().sketch;
        assert!(s.projections[0].lost);
        assert_eq!(s.constraints.len(), 1);
        assert_eq!(
            line_of(&page, b, pr),
            [Point::new(0.0, 0.0), Point::new(10.0, 0.0)]
        );
    }

    #[test]
    fn same_layer_cycle_locked_and_bad_sources_are_refused() {
        let (mut page, mut ids, a, b, line) = page();
        let before = page.clone();
        let e = Ref::Element(line);
        assert_eq!(
            page.project(&mut ids, a, a, e),
            Err(SketchError::SameSketch)
        );
        page.project(&mut ids, b, a, e).unwrap();
        let projected = page.layer(b).unwrap().sketch.elements[0].id;
        let snapshot = page.clone();
        assert_eq!(
            page.project(&mut ids, a, b, Ref::Element(projected)),
            Err(SketchError::Cycle)
        );
        assert_eq!(page, snapshot);
        page.layer_mut(a).unwrap().locked = true;
        assert_eq!(
            page.project(&mut ids, a, b, Ref::Element(projected)),
            Err(SketchError::LockedLayer)
        );
        let mut page = before;
        let p = page.layer(a).unwrap().sketch.points[0].id;
        let circle = page
            .layer_mut(a)
            .unwrap()
            .sketch
            .add_element(
                &mut ids,
                "c",
                Shape::Circle {
                    center: p,
                    radius: 1.0,
                },
            )
            .unwrap();
        assert!(matches!(
            page.project(&mut ids, b, a, Ref::Element(circle)),
            Err(SketchError::BadValue(_))
        ));
        assert_eq!(
            page.project(&mut ids, b, a, Ref::Point(Id(999))),
            Err(SketchError::UnknownRef(Ref::Point(Id(999))))
        );
        // A point projection owns one point and no element.
        let pp = page.project(&mut ids, b, a, Ref::Point(p)).unwrap();
        let s = &page.layer(b).unwrap().sketch;
        assert_eq!(s.projection_points(pp).len(), 1);
        assert!(s.elements.is_empty());
    }

    #[test]
    fn remove_projection_removes_its_parts_and_not_the_source() {
        let (mut page, mut ids, a, b, line) = page();
        let source = page.layer(a).unwrap().clone();
        let empty = page.layer(b).unwrap().sketch.clone();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let s = &mut page.layer_mut(b).unwrap().sketch;
        let el = s.elements[0].id;
        s.add_constraint(&mut ids, ConstraintKind::Horizontal, vec![Ref::Element(el)])
            .unwrap();
        page.remove_projection(b, pr).unwrap();
        assert_eq!(page.layer(b).unwrap().sketch, empty);
        assert_eq!(page.layer(a).unwrap(), &source);
    }

    #[test]
    fn hidden_locked_source_still_updates() {
        let (mut page, mut ids, a, b, line) = page();
        let pr = page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let l = page.layer_mut(a).unwrap();
        l.visible = false;
        l.locked = true;
        let p0 = l.sketch.points[0].id;
        l.sketch.move_point(p0, Point::new(-1.0, 0.0)).unwrap();
        assert!(page.refresh_projections());
        assert_eq!(line_of(&page, b, pr)[0], Point::new(-1.0, 0.0));
    }

    #[test]
    fn chained_projections_update_in_one_refresh() {
        let (mut page, mut ids, a, b, line) = page();
        let c = Layer::new(&mut ids, "C");
        let cid = c.id;
        page.layers.push(LayerNode::Layer(c));
        page.project(&mut ids, b, a, Ref::Element(line)).unwrap();
        let mid = page.layer(b).unwrap().sketch.elements[0].id;
        let pc = page.project(&mut ids, cid, b, Ref::Element(mid)).unwrap();
        let l = page.layer_mut(a).unwrap();
        let p0 = l.sketch.points[0].id;
        l.sketch.move_point(p0, Point::new(2.0, 2.0)).unwrap();
        page.refresh_projections();
        assert_eq!(line_of(&page, cid, pc)[0], Point::new(2.0, 2.0));
    }
}
