use crate::catalogue::Command;
use egui::emath::GuiRounding as _;

use egui::{Color32, ColorImage, Context, Rect, TextureHandle, TextureOptions, Ui, pos2, vec2};
use resvg::{tiny_skia, usvg};
use std::collections::BTreeMap;

pub(super) const SIZE: f32 = 16.0;
const CACHE_ID: &str = "scene tree icons";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Group,
    Layer,
    Geometry,
    Point,
    Line,
    Circle,
    Arc,
    Polygon,
}

impl Role {
    pub(super) fn for_kind(kind: &str) -> Self {
        Self::geometry(kind).unwrap_or(Self::Geometry)
    }

    fn for_command(command: &Command) -> Option<Self> {
        Self::geometry(command.label)
    }

    fn geometry(kind: &str) -> Option<Self> {
        Some(match kind {
            "Point" => Self::Point,
            "Line" => Self::Line,
            "Circle" => Self::Circle,
            "Arc" => Self::Arc,
            "Polygon" => Self::Polygon,
            _ => return None,
        })
    }

    fn svg(self) -> &'static str {
        match self {
            Self::Group => include_str!("../../../assets/icons/scene-tree/group.svg"),
            Self::Layer => include_str!("../../../assets/icons/scene-tree/layer.svg"),
            Self::Geometry => include_str!("../../../assets/icons/scene-tree/geometry.svg"),
            Self::Point => include_str!("../../../assets/icons/scene-tree/point.svg"),
            Self::Line => include_str!("../../../assets/icons/scene-tree/line.svg"),
            Self::Circle => include_str!("../../../assets/icons/scene-tree/circle.svg"),
            Self::Arc => include_str!("../../../assets/icons/scene-tree/arc.svg"),
            Self::Polygon => include_str!("../../../assets/icons/scene-tree/polygon.svg"),
        }
    }

    pub(super) fn texture(self, ctx: &Context) -> Option<TextureHandle> {
        texture(ctx, self.svg()).or_else(|| {
            if self == Self::Geometry {
                None
            } else {
                texture(ctx, Self::Geometry.svg())
            }
        })
    }

    pub(super) fn atom(self, ui: &Ui, tint: Option<Color32>) -> Option<egui::Atom<'static>> {
        let handle = self.texture(ui.ctx())?;
        Some(atom(ui, handle, tint))
    }

    pub(super) fn show(self, ui: &mut Ui) {
        if let Some(handle) = self.texture(ui.ctx()) {
            let (rect, _) = ui.allocate_exact_size(vec2(SIZE, SIZE), egui::Sense::hover());
            paint(ui.painter(), rect, &handle, ui.visuals().text_color());
        }
    }
}

pub(super) fn command_texture(ctx: &Context, command: &Command) -> Option<TextureHandle> {
    texture(ctx, Role::for_command(command)?.svg())
}

pub(super) fn atom(ui: &Ui, handle: TextureHandle, tint: Option<Color32>) -> egui::Atom<'static> {
    let tint = tint.or(ui.visuals().override_text_color);
    egui::Atom::paint(vec2(SIZE, SIZE), move |ui, args| {
        paint(
            ui.painter(),
            args.rect,
            &handle,
            tint.unwrap_or(args.fallback_text_color),
        );
    })
}

#[derive(Clone, Default)]
struct IconCache {
    pixel_size: u32,
    handles: BTreeMap<&'static str, Option<TextureHandle>>,
}

fn rasterize(svg: &str, pixels: u32) -> Option<ColorImage> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(pixels, pixels)?;
    let scale = tiny_skia::Transform::from_scale(
        pixels as f32 / tree.size().width(),
        pixels as f32 / tree.size().height(),
    );
    resvg::render(&tree, scale, &mut pixmap.as_mut());
    Some(ColorImage::from_rgba_premultiplied(
        [pixels as usize; 2],
        pixmap.data(),
    ))
}

fn texture(ctx: &Context, svg: &'static str) -> Option<TextureHandle> {
    let pixels = (SIZE * ctx.pixels_per_point()).round().max(1.0) as u32;
    let id = egui::Id::unique(CACHE_ID);
    let entry = ctx.data_mut(|data| {
        let cache = data.get_temp_mut_or_default::<IconCache>(id);
        if cache.pixel_size != pixels {
            cache.pixel_size = pixels;
            cache.handles.clear();
        }
        cache.handles.get(svg).cloned()
    });
    if let Some(handle) = entry {
        return handle;
    }

    let handle = rasterize(svg, pixels)
        .map(|image| ctx.load_texture(CACHE_ID, image, TextureOptions::LINEAR));
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<IconCache>(id)
            .handles
            .insert(svg, handle.clone());
    });
    handle
}

pub(super) fn paint(painter: &egui::Painter, rect: Rect, handle: &TextureHandle, tint: Color32) {
    let rect = Rect::from_min_size(
        rect.min.round_to_pixels(painter.ctx().pixels_per_point()),
        vec2(SIZE, SIZE),
    );
    painter.image(
        handle.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        tint,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::DARK as T;

    const SAMPLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><path fill="white" d="M3 3H13V13H3Z"/></svg>"#;

    #[test]
    fn only_draw_commands_use_their_exact_masters() {
        let cases = [
            (
                "Point",
                include_str!("../../../assets/icons/scene-tree/point.svg"),
            ),
            (
                "Line",
                include_str!("../../../assets/icons/scene-tree/line.svg"),
            ),
            (
                "Circle",
                include_str!("../../../assets/icons/scene-tree/circle.svg"),
            ),
            (
                "Arc",
                include_str!("../../../assets/icons/scene-tree/arc.svg"),
            ),
            (
                "Polygon",
                include_str!("../../../assets/icons/scene-tree/polygon.svg"),
            ),
        ];
        let mut matched = 0;
        for workspace in crate::catalogue::CATALOGUE {
            for (_, category, command) in workspace.commands() {
                let expected = cases.iter().find(|(label, _)| *label == command.label);
                assert_eq!(
                    Role::for_command(command).map(Role::svg),
                    expected.map(|(_, svg)| *svg)
                );
                if expected.is_some() {
                    assert_eq!(category.name, "Draw");
                    matched += 1;
                }
            }
        }
        assert_eq!(matched, cases.len());
    }

    #[test]
    fn geometry_kinds_use_their_images_or_the_generic_image() {
        use sketchcraft_sketch::{Id, Shape};

        let p = Id(1);
        let cases = [
            (Shape::Point { p }, Role::Point),
            (Shape::Line { a: p, b: p }, Role::Line),
            (
                Shape::Circle {
                    center: p,
                    radius: 1.0,
                },
                Role::Circle,
            ),
            (
                Shape::Arc {
                    center: p,
                    start: p,
                    end: p,
                },
                Role::Arc,
            ),
            (
                Shape::Polygon {
                    center: p,
                    radius: 1.0,
                    sides: 5,
                    rotation_deg: 0.0,
                },
                Role::Polygon,
            ),
        ];
        for (shape, role) in cases {
            assert_eq!(Role::for_kind(shape.kind()), role);
        }
        assert_eq!(Role::for_kind("Unknown"), Role::Geometry);
    }

    #[test]
    fn original_masks_have_ink_margins_and_distinct_shapes() {
        use std::collections::BTreeSet;

        let roles = [
            Role::Group,
            Role::Layer,
            Role::Geometry,
            Role::Point,
            Role::Line,
            Role::Circle,
            Role::Arc,
            Role::Polygon,
        ];
        for pixels in [16, 32] {
            let mut masks = BTreeSet::new();
            for role in roles {
                let image = rasterize(role.svg(), pixels).unwrap();
                let side = pixels as usize;
                assert_eq!(image.size, [side; 2]);
                let alpha: Vec<_> = image
                    .pixels
                    .iter()
                    .map(|pixel| {
                        let [r, g, b, a] = pixel.to_array();
                        assert_eq!([r, g, b], [a; 3]);
                        a
                    })
                    .collect();
                assert!(alpha.contains(&255), "{role:?} has no opaque ink");
                for i in 0..side {
                    for edge in [i, side * (side - 1) + i, i * side, i * side + side - 1] {
                        assert_eq!(alpha[edge], 0, "{role:?} has ink on an edge");
                    }
                }
                assert!(masks.insert(alpha), "{role:?} repeats a mask");
            }
        }
    }

    #[test]
    fn rasterization_checks_input_and_size() {
        assert!(rasterize("malformed", 16).is_none());
        assert!(rasterize(SAMPLE, 0).is_none());
        for pixels in [16, 32] {
            let image = rasterize(SAMPLE, pixels).unwrap();
            assert_eq!(image.size, [pixels as usize; 2]);
            assert_eq!(image.pixels[0].a(), 0);
            assert_eq!(
                image.pixels.iter().filter(|pixel| pixel.a() == 255).count(),
                (pixels as usize * 10 / 16).pow(2)
            );
        }
    }

    #[test]
    fn textures_survive_tint_changes_and_follow_density() {
        let ctx = Context::default();
        let mut ids = Vec::new();
        for (density, tint) in [(1.0, T.text), (1.0, T.text_dim), (2.0, T.text)] {
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(density);
            let mut output = ctx.run_ui(input, |ui| {
                let command = crate::catalogue::CATALOGUE[0].find("Line").unwrap();
                let handle = command_texture(&ctx, command).unwrap();
                assert_eq!(handle.id(), Role::Line.texture(&ctx).unwrap().id());
                assert_eq!(handle.size(), [(SIZE * density) as usize; 2]);
                ids.push(handle.id());
                paint(
                    ui.painter(),
                    Rect::from_min_size(pos2(0.0, 0.0), vec2(SIZE, SIZE)),
                    &handle,
                    tint,
                );
            });
            let mesh = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Mesh(mesh) if mesh.texture_id == *ids.last().unwrap() => {
                        Some(mesh)
                    }
                    _ => None,
                })
                .unwrap();
            assert!(mesh.vertices.iter().all(|vertex| vertex.color == tint));
            output.textures_delta.clear();
        }
        assert_eq!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        ctx.data(|data| {
            let cache = data
                .get_temp::<IconCache>(egui::Id::unique(CACHE_ID))
                .unwrap();
            assert_eq!(cache.handles.len(), 1);
        });
    }
}
