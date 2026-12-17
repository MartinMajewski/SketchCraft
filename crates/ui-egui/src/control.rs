//! Control points on the canvas: which ones show, and how they look
//! (`specs/012-geometry-control-points/contracts/canvas-control-points.md`, L5).
use crate::theme::DARK as T;
use egui::{Painter, Pos2, Stroke};
use sketchcraft_doc::{ElementRef, Id, Page};
use sketchcraft_geom::Point;
use sketchcraft_sketch::{ControlKey, ControlPoint};

/// The diameter of a control point in screen points. It does not change with the zoom.
pub(crate) const DOT: f32 = 8.0;

/// A control point on the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shown {
    /// The element that owns the control point.
    pub target: ElementRef,
    pub cp: ControlPoint,
    pub editable: bool,
}

/// The control points of the selected, visible elements of the active layer, in drawing order.
/// A shared sketch point shows one time. The last element in drawing order owns it (FR-008).
pub(crate) fn collect(page: &Page, selection: &[ElementRef], active: Id) -> Vec<Shown> {
    let Some(view) = page.layers().into_iter().find(|v| v.layer.id == active) else {
        return Vec::new();
    };
    if !view.visible {
        return Vec::new();
    }
    let sketch = &view.layer.sketch;
    let mut out: Vec<Shown> = Vec::new();
    // Walk the elements, not the selection, so that the result is in drawing order.
    for e in sketch.elements.iter().filter(|e| e.visible) {
        let target = ElementRef {
            layer: active,
            element: e.id,
        };
        if !selection.contains(&target) {
            continue;
        }
        for cp in sketch.control_points(e.id) {
            if matches!(cp.key, ControlKey::Point(_)) {
                out.retain(|s| s.cp.key != cp.key);
            }
            out.push(Shown {
                target,
                cp,
                editable: page.control_editable(target, cp.key),
            });
        }
    }
    out
}

/// Draws the control points after all elements. `to_screen` maps a model point to the screen.
pub(crate) fn draw(painter: &Painter, to_screen: impl Fn(Point) -> Pos2, shown: &[Shown]) {
    for s in shown {
        let at = to_screen(s.cp.pos);
        if s.editable {
            painter.circle(at, DOT / 2.0, T.sheet, Stroke::new(1.5, T.chrome));
        } else {
            painter.circle_stroke(at, DOT / 2.0, Stroke::new(1.5, T.text_dim));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchcraft_doc::Project;
    use sketchcraft_sketch::Shape;

    #[test]
    fn collect_keeps_active_visible_selection_and_merges_shared_points() {
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let active = page.layers()[0].layer.id;
        let other = sketchcraft_doc::Layer::new(&mut project.ids, "Other");
        let other_id = other.id;
        page.layers.push(sketchcraft_doc::LayerNode::Layer(other));
        let ids = &mut project.ids;
        let s = &mut page.layer_mut(active).unwrap().sketch;
        let [a, b, c] = [0.0, 10.0, 20.0].map(|x| s.add_point(ids, Point::new(x, 0.0)).unwrap());
        let l1 = s.add_element(ids, "L1", Shape::Line { a, b }).unwrap();
        let l2 = s
            .add_element(ids, "L2", Shape::Line { a: b, b: c })
            .unwrap();
        let hidden = s
            .add_line(ids, Point::new(0.0, 5.0), Point::new(9.0, 5.0))
            .unwrap();
        let locked = s
            .add_line(ids, Point::new(0.0, 7.0), Point::new(9.0, 7.0))
            .unwrap();
        s.element_mut(hidden).unwrap().visible = false;
        s.element_mut(locked).unwrap().locked = true;
        let foreign = page
            .layer_mut(other_id)
            .unwrap()
            .sketch
            .add_line(ids, Point::new(0.0, 9.0), Point::new(9.0, 9.0))
            .unwrap();
        let r = |layer, element| ElementRef { layer, element };

        // The selection order does not matter. The shared point b shows one time, with L2.
        let sel = [r(active, l2), r(active, l1)];
        let shown = collect(page, &sel, active);
        assert_eq!(shown.len(), 3);
        assert!(shown.iter().all(|s| s.editable));
        let at_b = shown
            .iter()
            .find(|s| s.cp.key == ControlKey::Point(b))
            .unwrap();
        assert_eq!(at_b.target, r(active, l2));
        assert_eq!(shown.last().unwrap().target, r(active, l2));

        // Hidden elements and elements of a different layer show nothing. A locked element shows
        // the non-editable look.
        let sel = [r(active, hidden), r(other_id, foreign), r(active, locked)];
        let shown = collect(page, &sel, active);
        assert_eq!(shown.len(), 2);
        assert!(shown.iter().all(|s| !s.editable));
        assert!(collect(page, &sel, other_id).len() == 2);
        assert!(collect(page, &[], active).is_empty());
        page.layer_mut(active).unwrap().visible = false;
        assert!(collect(page, &sel, active).is_empty());
    }
}
