//! SVG files drawn through resvg, at the size and turn the import's
//! transform plans for the size the file gives, with text in the machine's
//! fonts.

use std::fmt::Display;
use std::path::Path;
use std::sync::Arc;

use arc_swap::ArcSwap;
use image::{DynamicImage, RgbaImage};
use pwrs::prelude::*;
use resvg::tiny_skia::{FillRule, IntRect, Mask, PathBuilder, Pixmap, Rect, Transform as Affine};
use resvg::usvg::filter::{Filter, Kind};
use resvg::usvg::fontdb::{self, Database};
use resvg::usvg::{FontFamily, FontResolver, Group, Node, Options, Size, Tree};

use super::{framed, noted, unreadable, Drawing, Framing, Reading};
use crate::transform::Transform;

/// The faces each CSS generic family is set to, the first of its list the
/// machine has: those Windows and macOS carry, then the usual ones of Linux
/// and FreeBSD.
const SERIF: [&str; 6] = ["Times New Roman", "Times", "Liberation Serif", "DejaVu Serif", "Noto Serif", "FreeSerif"];
const SANS_SERIF: [&str; 6] = ["Arial", "Helvetica", "Liberation Sans", "DejaVu Sans", "Noto Sans", "FreeSans"];
const MONOSPACE: [&str; 6] = ["Courier New", "Courier", "Liberation Mono", "DejaVu Sans Mono", "Noto Sans Mono", "FreeMono"];
const CURSIVE: [&str; 2] = ["Comic Sans MS", "Apple Chancery"];
const FANTASY: [&str; 2] = ["Impact", "Papyrus"];

/// The machine's fonts.
pub(super) fn system_fonts() -> Database {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    fonts
}

/// The first of `names` that a face `fonts` holds is of.
fn first_held(fonts: &Database, names: &[&str]) -> Option<String> {
    names.iter().find(|name| fonts.faces().any(|face| face.families.iter().any(|(family, _)| family == *name))).map(|name| name.to_string())
}

/// `fonts` with each CSS generic family set to the first face of its list
/// `fonts` holds, or else to the serif family's face, which is the first
/// face of all where `fonts` holds none of serif's list; with the serif
/// family's name, the default text is drawn in, `None` for no fonts.
fn with_generic_families(mut fonts: Database) -> (Database, Option<String>) {
    let any = fonts.faces().next().and_then(|face| face.families.first()).map(|(family, _)| family.clone());
    let serif = match first_held(&fonts, &SERIF).or(any) {
        Some(serif) => serif,
        None => return (fonts, None),
    };
    let or_serif = |held: Option<String>| held.unwrap_or_else(|| serif.clone());
    let sans_serif = or_serif(first_held(&fonts, &SANS_SERIF));
    let monospace = or_serif(first_held(&fonts, &MONOSPACE));
    let cursive = or_serif(first_held(&fonts, &CURSIVE));
    let fantasy = or_serif(first_held(&fonts, &FANTASY));
    fonts.set_serif_family(serif.clone());
    fonts.set_sans_serif_family(sans_serif);
    fonts.set_monospace_family(monospace);
    fonts.set_cursive_family(cursive);
    fonts.set_fantasy_family(fantasy);
    (fonts, Some(serif))
}

/// Whether `face` is of `family`, a generic family being the face `fonts`
/// sets it to.
fn of(face: &fontdb::FaceInfo, family: &FontFamily, fonts: &Database) -> bool {
    let name = match family {
        FontFamily::Serif => fonts.family_name(&fontdb::Family::Serif),
        FontFamily::SansSerif => fonts.family_name(&fontdb::Family::SansSerif),
        FontFamily::Cursive => fonts.family_name(&fontdb::Family::Cursive),
        FontFamily::Fantasy => fonts.family_name(&fontdb::Family::Fantasy),
        FontFamily::Monospace => fonts.family_name(&fontdb::Family::Monospace),
        FontFamily::Named(name) => name.as_str(),
    };
    face.families.iter().any(|(held, _)| held.eq_ignore_ascii_case(name))
}

/// The widest canvas a margin makes: resvg gives a filter a layer five
/// canvases across, and this keeps that layer within 16,384 pixels.
const WIDEST_CANVAS: u32 = 16_384 / 5;

/// How far `filter` can carry a pixel, in the units of the group it is on:
/// three standard deviations of a blur, which a box blur stays within, the
/// length of an offset, and so on through its steps, and never further than
/// across its region, which holds all it reads. A tile, which repeats one
/// part of that region across the rest, reaches all of it.
fn filter_reach(filter: &Filter) -> f64 {
    let farthest = |across: f32, down: f32| f64::from(across.abs().max(down.abs()));
    let blurred = |across: f32, down: f32| 3.0 * farthest(across, down);
    let region = farthest(filter.rect().width(), filter.rect().height());
    let reach = |kind: &Kind| match kind {
        Kind::DisplacementMap(map) => farthest(map.scale(), 0.0) / 2.0,
        Kind::DropShadow(shadow) => blurred(shadow.std_dev_x().get(), shadow.std_dev_y().get()) + farthest(shadow.dx(), shadow.dy()),
        Kind::GaussianBlur(blur) => blurred(blur.std_dev_x().get(), blur.std_dev_y().get()),
        Kind::Morphology(morphology) => farthest(morphology.radius_x().get(), morphology.radius_y().get()),
        Kind::Offset(offset) => farthest(offset.dx(), offset.dy()),
        Kind::Tile(_) => region,
        _ => 0.0,
    };
    filter.primitives().iter().map(|primitive| reach(primitive.kind())).sum::<f64>().min(region)
}

/// How far the filters on `group` and on the groups inside it can carry a
/// pixel, in the drawing's own units.
fn group_reach(group: &Group) -> f64 {
    let turned = group.abs_transform();
    let scale = f64::from(turned.sx.hypot(turned.ky).max(turned.kx.hypot(turned.sy)));
    let own = group.filters().iter().map(|filter| filter_reach(filter) * scale).sum::<f64>();
    let inside = group.children().iter().map(|node| if let Node::Group(group) = node { group_reach(group) } else { 0.0 }).fold(0.0, f64::max);
    own + inside
}

/// How many pixels to draw past each side of a picture of `size` for
/// filters that carry a pixel `reach` pixels, and how far that takes in.
/// resvg clips a filter's layer two canvases past each side of the canvas,
/// so a margin of m on a canvas w wide takes in 2 w + 5 m. A filter reaching
/// further than that would leave what is beyond out of a small picture and
/// keep it in its neighbor, which shows as a seam.
fn filter_margin(reach: f64, (width, height): (u32, u32)) -> (u32, f64) {
    let shorter = f64::from(width.min(height));
    let needed = ((reach - 2.0 * shorter) / 5.0).ceil().max(0.0);
    let margin = needed.min(f64::from(WIDEST_CANVAS.saturating_sub(width.max(height)) / 2)) as u32;
    (margin, 2.0 * shorter + 5.0 * f64::from(margin))
}

/// Clears what `pixmap`, drawn through `map`, holds past the edges of a
/// drawing of `size`, which an SVG's shapes can reach beyond.
fn clear_past_edges(pixmap: &mut Pixmap, size: Size, map: Affine) -> Option<()> {
    let mut inside = Mask::new(pixmap.width(), pixmap.height())?;
    let edges = PathBuilder::from_rect(Rect::from_xywh(0.0, 0.0, size.width(), size.height())?);
    inside.fill_path(&edges, FillRule::Winding, true, map);
    pixmap.apply_mask(&inside);
    Some(())
}

/// The SVG file at `path`, holding `bytes`, drawn at the size and turn
/// `transform` plans for the size it gives or for `reading`'s region of it,
/// which is empty past the file's edges, its text in `fonts`: a font-family
/// the fonts hold none of draws in the serif family's face, which a warning
/// says.
pub(super) fn draw(path: &Path, bytes: &[u8], transform: &Transform, reading: Reading, fonts: Database) -> PsResult<Drawing> {
    let region = reading.region;
    let fail = |e: &dyn Display| unreadable(path, e);
    let (fonts, default_family) = with_generic_families(fonts);
    let missing = Arc::new(ArcSwap::from_pointee(Vec::new()));
    let missing_here = Arc::clone(&missing);
    let choose = FontResolver::default_font_selector();
    let options = Options {
        resources_dir: path.parent().map(Path::to_path_buf),
        // With no fonts, usvg's own default, as the text is left out.
        font_family: match &default_family {
            Some(family) => family.clone(),
            None => Options::default().font_family,
        },
        fontdb: Arc::new(fonts),
        font_resolver: FontResolver {
            // usvg's choice, which falls back to the serif family's face;
            // a choice of no face of the families asked for is noted.
            select_font: Box::new(move |font, fonts| {
                let chosen = choose(font, fonts);
                let asked = chosen.and_then(|id| fonts.face(id)).is_some_and(|face| font.families().iter().any(|family| of(face, family, fonts)));
                if !asked {
                    noted(&missing_here, font.families().iter().map(ToString::to_string).collect::<Vec<_>>().join(", "));
                }
                chosen
            }),
            select_fallback: FontResolver::default_fallback_selector(),
        },
        ..Options::default()
    };
    let tree = Tree::from_data(bytes, &options).map_err(|e| fail(&e))?;
    let size = tree.size();
    let (across, down) = (f64::from(size.width()), f64::from(size.height()));
    let Framing { own, size: (width, height), map: m } = framed((across, down), 1.0, region, transform)?;
    reading.fits(width, height, u64::from(width) * u64::from(height) * 4)?;
    let too_large = || fail(&format!("it would be drawn at {width}x{height} pixels, more than resvg draws"));
    let pixels_a_unit = m[0].hypot(m[1]).max(m[2].hypot(m[3]));
    let reach = group_reach(tree.root()) * pixels_a_unit;
    let (margin, taken_in) = filter_margin(reach, (width, height));
    let canvas = |side: u32| side.checked_add(2 * margin).ok_or_else(too_large);
    let mut pixmap = Pixmap::new(canvas(width)?, canvas(height)?).ok_or_else(too_large)?;
    let shift = f64::from(margin);
    let map = Affine::from_row(m[0] as f32, m[1] as f32, m[2] as f32, m[3] as f32, (m[4] + shift) as f32, (m[5] + shift) as f32);
    resvg::render(&tree, map, &mut pixmap.as_mut());
    if region.is_some_and(|[left, top, wide, high]| left < 0.0 || top < 0.0 || left + wide > across || top + high > down) {
        clear_past_edges(&mut pixmap, size, map).ok_or_else(too_large)?;
    }
    if margin > 0 {
        let shown = IntRect::from_xywh(margin as i32, margin as i32, width, height).and_then(|shown| pixmap.clone_rect(shown));
        pixmap = shown.ok_or_else(too_large)?;
    }
    let rgba: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    let image = RgbaImage::from_raw(width, height, rgba).ok_or_else(|| fail(&"its pixels do not fill the drawing"))?;
    let mut warnings: Vec<String> = missing
        .load()
        .iter()
        .map(|families| match &default_family {
            Some(face) => format!("the SVG's text in the font-family {families} was drawn in {face}, the default family, as the machine has none of the fonts it names"),
            None => format!("the SVG's text in the font-family {families} was left out, as the machine has no fonts"),
        })
        .collect();
    if reach > taken_in {
        warnings.push(format!("the SVG's filters reach {reach:.0} pixels at this size, and a drawing this size takes in {taken_in:.0}, so they left out what is further away"));
    }
    let said = vec![match region {
        Some([left, top, wide, high]) => format!("the SVG file's region of {wide}x{high} at {left},{top}, {}x{} at this scale, was drawn at {width}x{height}", own.0, own.1),
        None => format!("the SVG file, {}x{} at its own size, was drawn at {width}x{height}", own.0, own.1),
    }];
    Ok(Drawing { frames: vec![DynamicImage::ImageRgba8(image)], ground: [0.0; 4], warnings, said })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transform::{Crop, FlipDirection};

    /// The bundled Noto Sans subset, the only face the tests draw text in.
    const NOTO_SANS: &[u8] = include_bytes!("../../tests/fonts/NotoSans-Regular-subset.ttf");

    fn test_fonts() -> Database {
        let mut fonts = Database::new();
        fonts.load_font_data(NOTO_SANS.to_vec());
        fonts
    }

    fn drawn_as(name: &str, bytes: &[u8], transform: Transform) -> Drawing {
        drawn_region(name, bytes, transform, None)
    }

    fn drawn_region(name: &str, bytes: &[u8], transform: Transform, region: Option<[f64; 4]>) -> Drawing {
        match draw(Path::new(name), bytes, &transform, Reading { region, ..Reading::default() }, test_fonts()) {
            Ok(drawing) => drawing,
            Err(e) => panic!("{name} draws: {e:?}"),
        }
    }

    /// A reference PNG's pixels, straight RGBA.
    fn reference(png: &[u8]) -> RgbaImage {
        match image::load_from_memory(png) {
            Ok(image) => image.to_rgba8(),
            Err(e) => panic!("the reference decodes: {e}"),
        }
    }

    fn assert_same(drawing: &Drawing, want: &RgbaImage, what: &str) {
        assert_eq!(drawing.frames.len(), 1, "{what}: one drawing");
        let got = drawing.frames[0].to_rgba8();
        assert_eq!(got.dimensions(), want.dimensions(), "{what}: size");
        assert!(got.as_raw() == want.as_raw(), "{what}: the pixels differ from resvg's own");
    }

    /// The drawing is resvg's own, as its command line draws and writes
    /// it: at the size the file gives, at a width, at half the size, from
    /// an SVGZ file, of an embedded PNG, and of text in the one face the
    /// fonts hold.
    #[test]
    fn draws_as_resvgs_command_line_draws() {
        let shapes: &[u8] = include_bytes!("../../tests/svg/shapes.svg");
        assert_same(&drawn_as("shapes.svg", shapes, Transform::default()), &reference(include_bytes!("../../tests/svg/shapes.png")), "own size");
        assert_same(&drawn_as("shapes.svg", shapes, Transform { width: Some(80), ..Default::default() }), &reference(include_bytes!("../../tests/svg/shapes-80.png")), "width 80");
        assert_same(&drawn_as("shapes.svg", shapes, Transform { scale: Some(0.5), ..Default::default() }), &reference(include_bytes!("../../tests/svg/shapes-half.png")), "half size");
        assert_same(&drawn_as("shapes.svgz", include_bytes!("../../tests/svg/shapes.svgz"), Transform::default()), &reference(include_bytes!("../../tests/svg/shapes.png")), "svgz");
        assert_same(&drawn_as("image.svg", include_bytes!("../../tests/svg/image.svg"), Transform::default()), &reference(include_bytes!("../../tests/svg/image.png")), "embedded PNG");
        let text = drawn_as("text.svg", include_bytes!("../../tests/svg/text.svg"), Transform::default());
        assert_same(&text, &reference(include_bytes!("../../tests/svg/text.png")), "text");
        assert_eq!(text.warnings, vec!["the SVG's text in the font-family \"No Such Family\" was drawn in Noto Sans, the default family, as the machine has none of the fonts it names".to_string()]);
    }

    /// Drawn cropped, turned and flipped, a file of shapes on whole pixels
    /// is its drawing at its own size with those changes made to the
    /// pixels.
    #[test]
    fn draws_the_crop_turn_and_flip_into_the_drawing() {
        let blocks: &[u8] = include_bytes!("../../tests/svg/blocks.svg");
        let whole = drawn_as("blocks.svg", blocks, Transform::default()).frames.remove(0);
        for rotate in [None, Some(90), Some(180), Some(270)] {
            for flip in [None, Some(FlipDirection::Horizontal), Some(FlipDirection::Vertical)] {
                let asked = Transform { crop: Some(Crop::Region { x: 1, y: 1, width: 10, height: 6 }), rotate, flip, ..Default::default() };
                let mut want = whole.crop_imm(1, 1, 10, 6);
                want = match rotate {
                    Some(90) => want.rotate90(),
                    Some(180) => want.rotate180(),
                    Some(270) => want.rotate270(),
                    _ => want,
                };
                want = match flip {
                    Some(FlipDirection::Horizontal) => want.fliph(),
                    Some(FlipDirection::Vertical) => want.flipv(),
                    None => want,
                };
                let got = drawn_as("blocks.svg", blocks, asked).frames.remove(0);
                assert!(got.to_rgba8() == want.to_rgba8(), "{rotate:?} {flip:?}");
            }
        }
    }

    /// Generic families are set to faces the fonts hold, and text with no
    /// fonts at all is left out with a warning.
    #[test]
    fn sets_generic_families_to_faces_the_machine_has() {
        let (fonts, default_family) = with_generic_families(test_fonts());
        assert_eq!(default_family.as_deref(), Some("Noto Sans"));
        for generic in [fontdb::Family::Serif, fontdb::Family::SansSerif, fontdb::Family::Monospace, fontdb::Family::Cursive, fontdb::Family::Fantasy] {
            assert_eq!(fonts.family_name(&generic), "Noto Sans");
        }
        let none = match draw(Path::new("text.svg"), include_bytes!("../../tests/svg/text.svg"), &Transform::default(), Reading::default(), Database::new()) {
            Ok(drawing) => drawing,
            Err(e) => panic!("text.svg draws with no fonts: {e:?}"),
        };
        assert!(none.warnings.contains(&"the SVG's text in the font-family \"No Such Family\" was left out, as the machine has no fonts".to_string()), "{:?}", none.warnings);
        assert!(none.frames[0].to_rgba8().pixels().all(|p| p[3] == 0), "no text is drawn without fonts");
    }

    /// An SVG's size in inches converts at CSS's 96 pixels an inch.
    #[test]
    fn takes_its_own_size_in_any_unit() {
        let inches = br#"<svg xmlns="http://www.w3.org/2000/svg" width="0.5in" height="0.25in"/>"#;
        let drawing = drawn_as("inches.svg", inches, Transform::default());
        assert_eq!((drawing.frames[0].width(), drawing.frames[0].height()), (48, 24));
    }

    /// Test drawings a region draws exactly: shapes with straight edges on
    /// whole pixels, and an embedded image.
    const STRAIGHT: [(&str, &[u8]); 2] = [("blocks.svg", include_bytes!("../../tests/svg/blocks.svg")), ("image.svg", include_bytes!("../../tests/svg/image.svg"))];

    /// Test drawings of curves. tiny-skia splits a curve it clips and draws
    /// each piece as its own line segments, so the anti-aliased edge of a
    /// curve lands a little differently where a region clips it.
    const CURVED: [(&str, &[u8]); 2] = [("shapes.svg", include_bytes!("../../tests/svg/shapes.svg")), ("text.svg", include_bytes!("../../tests/svg/text.svg"))];

    /// The most a pixel on a curve's anti-aliased edge differs between two
    /// drawings that clip the curve in different places, in a premultiplied
    /// channel out of 255: 5 of the 16 steps of coverage tiny-skia draws in.
    const EDGE: u32 = 80;

    /// One pixel in this many at most is on such an edge and differs.
    const EDGE_SHARE: usize = 25;

    /// Filters that reach far past a region 16 pixels wide at eight times
    /// their size: a blur, a drop shadow and a blur in a group scaled up.
    const FILTERED: [(&str, &[u8]); 3] = [
        ("blur.svg", br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><filter id="f" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="6"/></filter><rect x="8" y="8" width="8" height="8" fill="#cc3300" filter="url(#f)"/></svg>"##),
        ("shadow.svg", br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><filter id="f" x="-50%" y="-50%" width="200%" height="200%"><feDropShadow dx="2" dy="2" stdDeviation="4"/></filter><rect x="6" y="6" width="10" height="10" fill="#3366cc" filter="url(#f)"/></svg>"##),
        ("group.svg", br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><filter id="f" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="3"/></filter><g transform="scale(2)"><rect x="4" y="4" width="4" height="4" fill="#cc3300" filter="url(#f)"/></g></svg>"##),
    ];

    fn scaled(scale: u32) -> Transform {
        Transform { scale: Some(f64::from(scale)), ..Default::default() }
    }

    /// The pixels of `file` at `scale` from (`left`, `top`) of `wide` by
    /// `high`, drawn as a region, in the drawing's own units, of just those.
    fn region_pixels(name: &str, file: &[u8], scale: u32, (left, top, wide, high): (u32, u32, u32, u32)) -> RgbaImage {
        let region = [left, top, wide, high].map(|pixels| f64::from(pixels) / f64::from(scale));
        let pixels = drawn_region(name, file, scaled(scale), Some(region)).frames.remove(0).to_rgba8();
        assert_eq!(pixels.dimensions(), (wide, high), "{name} at {scale}");
        pixels
    }

    fn part(image: &RgbaImage, left: u32, top: u32, wide: u32, high: u32) -> RgbaImage {
        image::imageops::crop_imm(image, left, top, wide, high).to_image()
    }

    /// The largest difference between two images of one size in any of
    /// their premultiplied channels, and how many of their pixels differ.
    fn apart(got: &RgbaImage, want: &RgbaImage) -> (u32, usize) {
        assert_eq!(got.dimensions(), want.dimensions());
        let premultiplied = |pixel: &image::Rgba<u8>| [pixel[0], pixel[1], pixel[2]].map(|channel| (u32::from(channel) * u32::from(pixel[3]) + 127) / 255);
        got.pixels().zip(want.pixels()).fold((0, 0), |(largest, count), (got, want)| {
            let colors = premultiplied(got).into_iter().zip(premultiplied(want)).map(|(a, b)| a.abs_diff(b)).fold(0, u32::max);
            let difference = colors.max(u32::from(got[3].abs_diff(want[3])));
            (largest.max(difference), count + usize::from(difference > 0))
        })
    }

    /// Regions of `tile` pixels a side, drawn one at a time and put together
    /// to the size of `whole`.
    fn tiled(name: &str, file: &[u8], scale: u32, whole: &RgbaImage, tile: u32) -> RgbaImage {
        let (across, down) = whole.dimensions();
        let mut joined = RgbaImage::new(across, down);
        for top in (0..down).step_by(tile as usize) {
            for left in (0..across).step_by(tile as usize) {
                let piece = region_pixels(name, file, scale, (left, top, tile.min(across - left), tile.min(down - top)));
                image::imageops::replace(&mut joined, &piece, i64::from(left), i64::from(top));
            }
        }
        joined
    }

    /// A region whose edges are on whole pixels at the scale, fractions of
    /// a unit among them, is those pixels of the whole drawing, but for what
    /// clipping a curve does to its anti-aliased edge.
    #[test]
    fn draws_a_region_as_that_part_of_the_whole_drawing() {
        for (name, file) in STRAIGHT.into_iter().chain(CURVED) {
            let straight = STRAIGHT.iter().any(|(exact, _)| *exact == name);
            for scale in [1, 3, 7] {
                let whole = drawn_as(name, file, scaled(scale)).frames.remove(0).to_rgba8();
                let (across, down) = whole.dimensions();
                for (left, top, wide, high) in [(0, 0, across, down), (1, 1, across - 2, down - 2), (across / 3, down / 2, across / 2, down / 3), (across - 1, down - 1, 1, 1)] {
                    let got = region_pixels(name, file, scale, (left, top, wide, high));
                    let want = part(&whole, left, top, wide, high);
                    let (largest, pixels) = apart(&got, &want);
                    let most = if straight { (0, 0) } else { (EDGE, (wide * high) as usize / EDGE_SHARE) };
                    assert!(largest <= most.0 && pixels <= most.1, "{name} at {scale}: the region at {left},{top} of {wide}x{high} differs by {largest} on {pixels} pixels");
                }
            }
        }
    }

    /// Regions that share edges on whole pixels add up to the whole drawing,
    /// and draw the same pixels where one reaches into its neighbors, but
    /// for what clipping a curve does to its anti-aliased edge.
    #[test]
    fn neighboring_regions_meet_without_seams() {
        const TILE: u32 = 31;
        for (name, file) in STRAIGHT.into_iter().chain(CURVED) {
            let straight = STRAIGHT.iter().any(|(exact, _)| *exact == name);
            for scale in [1, 3, 7] {
                let whole = drawn_as(name, file, scaled(scale)).frames.remove(0).to_rgba8();
                let (across, down) = whole.dimensions();
                let (largest, pixels) = apart(&tiled(name, file, scale, &whole, TILE), &whole);
                let most = if straight { (0, 0) } else { (EDGE, (across * down) as usize / EDGE_SHARE) };
                assert!(largest <= most.0 && pixels <= most.1, "{name} at {scale}: the regions differ from the whole by {largest} on {pixels} pixels");
                for top in (0..down.saturating_sub(2 * TILE)).step_by(TILE as usize) {
                    for left in (0..across.saturating_sub(2 * TILE)).step_by(TILE as usize) {
                        let reaching = region_pixels(name, file, scale, (left, top, TILE + 2, TILE + 2));
                        let right = region_pixels(name, file, scale, (left + TILE, top, TILE, TILE));
                        let below = region_pixels(name, file, scale, (left, top + TILE, TILE, TILE));
                        let (across_seam, _) = apart(&part(&reaching, TILE, 0, 2, TILE), &part(&right, 0, 0, 2, TILE));
                        let (down_seam, _) = apart(&part(&reaching, 0, TILE, TILE, 2), &part(&below, 0, 0, TILE, 2));
                        let most = if straight { 0 } else { EDGE };
                        assert!(across_seam <= most && down_seam <= most, "{name} at {scale}: the region at {left},{top} differs from its neighbors by {across_seam} and {down_seam}");
                    }
                }
            }
        }
    }

    /// A small region takes in what a filter carries from far outside it,
    /// so it draws what the whole drawing draws there, within rounding.
    #[test]
    fn draws_what_a_filter_carries_into_a_small_region() {
        for (name, file) in FILTERED {
            let whole = drawn_as(name, file, scaled(8)).frames.remove(0).to_rgba8();
            let (largest, _) = apart(&tiled(name, file, 8, &whole, 16), &whole);
            assert!(largest <= 5, "{name} differs by {largest}");
        }
    }

    /// The margin takes in a filter's reach, up to the widest canvas.
    #[test]
    fn draws_a_margin_as_wide_as_a_filter_needs() {
        assert_eq!(filter_margin(0.0, (256, 256)), (0, 512.0));
        assert_eq!(filter_margin(512.0, (256, 256)), (0, 512.0), "a canvas takes in twice itself");
        assert_eq!(filter_margin(1024.0, (256, 256)), (103, 1027.0));
        assert_eq!(filter_margin(1024.0, (256, 64)), (180, 1028.0), "the shorter side decides");
        assert_eq!(filter_margin(12_000.0, (8, 8)), (1634, 8186.0), "the widest canvas stops it");
        assert_eq!(filter_margin(20_000.0, (4000, 4000)), (0, 8000.0), "a canvas past the widest takes no margin");
    }

    /// A filter that reaches further than the widest canvas takes in draws
    /// what it can, and a warning says so.
    #[test]
    fn warns_of_a_filter_reaching_past_what_a_drawing_takes_in() {
        let far = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="8"><filter id="f" filterUnits="userSpaceOnUse" x="-10000" y="0" width="20000" height="8"><feGaussianBlur stdDeviation="4000 0"/></filter><rect width="64" height="8" fill="#cc3300" filter="url(#f)"/></svg>"##;
        let drawing = drawn_region("far.svg", far, Transform::default(), Some([0.0, 0.0, 8.0, 8.0]));
        assert_eq!((drawing.frames[0].width(), drawing.frames[0].height()), (8, 8));
        assert_eq!(drawing.warnings, ["the SVG's filters reach 12000 pixels at this size, and a drawing this size takes in 8186, so they left out what is further away"]);
        assert!(drawn_region("shapes.svg", CURVED[0].1, Transform::default(), Some([0.0, 0.0, 8.0, 8.0])).warnings.is_empty());
    }

    /// A region's size is its width and height at the scale, rounded to
    /// whole pixels, with the scale kept exact for what it draws.
    #[test]
    fn sizes_a_region_by_the_exact_scale() {
        let drawing = drawn_region("shapes.svg", CURVED[0].1, scaled(3), Some([0.0, 0.0, 256.0 / 3.0, 40.0 / 3.0]));
        assert_eq!((drawing.frames[0].width(), drawing.frames[0].height()), (256, 40));
        let small = drawn_region("shapes.svg", CURVED[0].1, Transform { scale: Some(0.25), ..Default::default() }, Some([0.0, 0.0, 1.0, 1.0]));
        assert_eq!((small.frames[0].width(), small.frames[0].height()), (1, 1), "at least a pixel a side");
    }

    /// A region is in the pixels of the drawing's own size, whatever units
    /// its viewBox counts in.
    #[test]
    fn takes_a_region_in_the_drawings_own_size() {
        let doubled = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16" viewBox="0 0 12 8"><rect width="6" height="4" fill="#cc3300"/></svg>"##;
        let whole = drawn_as("doubled.svg", doubled, Transform::default()).frames.remove(0).to_rgba8();
        let got = drawn_region("doubled.svg", doubled, Transform::default(), Some([8.0, 2.0, 8.0, 4.0])).frames.remove(0).to_rgba8();
        assert!(got == image::imageops::crop_imm(&whole, 8, 2, 8, 4).to_image());
    }

    /// Past the drawing's edges a region is its full size and empty, even
    /// of a shape that reaches beyond them; an edge inside a pixel covers
    /// part of it; and a region wholly outside is blank.
    #[test]
    fn leaves_a_region_empty_past_the_drawings_edges() {
        let reaching = br##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect x="-4" y="-4" width="16" height="16" fill="#336699"/></svg>"##;
        let got = drawn_region("reaching.svg", reaching, scaled(2), Some([-1.0, 6.0, 4.0, 4.0])).frames.remove(0).to_rgba8();
        assert_eq!(got.dimensions(), (8, 8));
        for (x, y, pixel) in got.enumerate_pixels() {
            assert_eq!(pixel[3], if x >= 2 && y < 4 { 255 } else { 0 }, "({x}, {y})");
        }
        let half = drawn_region("reaching.svg", reaching, scaled(2), Some([-0.25, 0.0, 2.0, 2.0])).frames.remove(0).to_rgba8();
        assert!(half.get_pixel(0, 0)[3].abs_diff(128) <= 8, "{:?}", half.get_pixel(0, 0));
        assert_eq!(half.get_pixel(1, 0)[3], 255);
        let outside = drawn_region("reaching.svg", reaching, scaled(2), Some([20.0, 20.0, 4.0, 4.0])).frames.remove(0).to_rgba8();
        assert_eq!(outside.dimensions(), (8, 8));
        assert!(outside.pixels().all(|pixel| pixel[3] == 0), "a region wholly outside is blank");
    }

    /// The crop, turn, flip and new size work on the region's picture, drawn
    /// and not resampled.
    #[test]
    fn transforms_the_picture_of_a_region() {
        let blocks: &[u8] = include_bytes!("../../tests/svg/blocks.svg");
        let region = Some([1.0, 1.0, 10.0, 6.0]);
        let picture = drawn_region("blocks.svg", blocks, scaled(2), region).frames.remove(0);
        for rotate in [None, Some(90), Some(180), Some(270)] {
            for flip in [None, Some(FlipDirection::Horizontal), Some(FlipDirection::Vertical)] {
                let asked = Transform { crop: Some(Crop::Region { x: 2, y: 2, width: 12, height: 8 }), rotate, flip, ..scaled(2) };
                let mut want = picture.crop_imm(2, 2, 12, 8);
                want = match rotate {
                    Some(90) => want.rotate90(),
                    Some(180) => want.rotate180(),
                    Some(270) => want.rotate270(),
                    _ => want,
                };
                want = match flip {
                    Some(FlipDirection::Horizontal) => want.fliph(),
                    Some(FlipDirection::Vertical) => want.flipv(),
                    None => want,
                };
                let got = drawn_region("blocks.svg", blocks, asked, region).frames.remove(0);
                assert!(got.to_rgba8() == want.to_rgba8(), "{rotate:?} {flip:?}");
            }
        }
        let wide = drawn_region("blocks.svg", blocks, Transform { width: Some(40), ..Default::default() }, region);
        assert_same(&wide, &drawn_region("blocks.svg", blocks, scaled(4), region).frames[0].to_rgba8(), "a new width");
    }

    /// A region's scale is refused as a drawing's is, and a filter goes
    /// with it.
    #[test]
    fn takes_a_regions_scale_as_a_drawing_takes_one() {
        let shapes = CURVED[0].1;
        let reading = Reading { region: Some([0.0, 0.0, 4.0, 4.0]), ..Reading::default() };
        let refused = |transform: Transform| match draw(Path::new("shapes.svg"), shapes, &transform, reading, test_fonts()) {
            Ok(_) => panic!("{transform:?} draws"),
            Err(e) => e.message,
        };
        assert_eq!(refused(Transform { scale: Some(2.0), width: Some(8), ..Default::default() }), "give -Scale, or -Width and -Height, not both");
        assert_eq!(refused(Transform { scale: Some(0.0), ..Default::default() }), "-Scale is a number above 0, not 0");
        assert_eq!(refused(Transform { filter: Some(crate::transform::ResizeFilter::Box), ..Default::default() }), "-Filter applies with a new size: -Width, -Height, -Scale, -MaxSize or -PowerOfTwo");
        let filtered = drawn_region("shapes.svg", shapes, Transform { filter: Some(crate::transform::ResizeFilter::Box), ..scaled(2) }, Some([0.0, 0.0, 4.0, 4.0]));
        assert_eq!((filtered.frames[0].width(), filtered.frames[0].height()), (8, 8));
    }
}
