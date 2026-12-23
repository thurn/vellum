//! Where an inline icon's disc sits on its line, and its glyph on its disc.

use std::borrow::Cow;

use kit_text::text::fonts::{ALL, Font};
use kit_text::text::{Block, InlineIcon, Span, Text, TypeStyle, cap_height, ink};

/// The prompt's style: the serif face, whose numbers' glyphs in the symbols font are drawn
/// low and to the left of their advance.
const PROMPT: TypeStyle = TypeStyle {
    font: Font::Serif,
    weight: 700,
    italic: false,
    size: 26.0,
    line_height: 1.15,
    letter_spacing: 0.0,
};

/// The symbols font's glyphs for a generic 2, a generic 10 and blue, and the letters
/// themselves for a hybrid symbol, which the symbols font has no glyph for.
fn icon(name: &str) -> InlineIcon<'_> {
    let glyph = match name {
        "2" => Some('\u{e607}'),
        "10" => Some('\u{e60f}'),
        "U" => Some('\u{e601}'),
        _ => None,
    };
    InlineIcon {
        glyph: glyph.map_or((Cow::Borrowed(name), None), |glyph| {
            (Cow::Owned(glyph.to_string()), Some(Font::Symbols))
        }),
        background: [200, 200, 200, 255],
        ink: [0, 0, 0, 255],
        other: None,
        art: None,
    }
}

/// The middle of the ink of the glyphs drawn on `disc` of `block`, in the block's coordinates:
/// those of the `disc`th run with a color of its own, as each symbol's glyphs have and no other
/// run of these texts does.
fn ink_middle(block: &Block, disc: usize) -> (f32, f32) {
    let mut runs: Vec<u16> = Vec::new();
    for glyph in &block.glyphs {
        if block.run(glyph.run).color.is_some() && !runs.contains(&glyph.run) {
            runs.push(glyph.run);
        }
    }
    let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for glyph in &block.glyphs {
        if glyph.run != runs[disc] {
            continue;
        }
        let file = &ALL[usize::from(glyph.font)];
        let [left, bottom, right, top] = ink(file.data, 0, glyph.glyph).expect("an outline");
        let size = block.run(glyph.run).style.size;
        bounds = [
            bounds[0].min(glyph.x + left * size),
            bounds[1].min(glyph.y - top * size),
            bounds[2].max(glyph.x + right * size),
            bounds[3].max(glyph.y - bottom * size),
        ];
    }
    assert!(bounds[0] < bounds[2], "no glyph on disc {disc}: {block:?}");
    (bounds[0].midpoint(bounds[2]), bounds[1].midpoint(bounds[3]))
}

#[test]
fn a_symbols_glyph_is_centered_on_its_disc() {
    let mut text = Text::with_icons(Some(icon));
    let block = text
        .block("Pay {2}{U}{U}{10}{W/U}.", PROMPT, &[], None)
        .clone();
    assert_eq!(block.symbols.len(), 5);
    for disc in 0..block.symbols.len() {
        let rect = block.symbols[disc].rect;
        let (x, y) = ink_middle(&block, disc);
        let (want_x, want_y) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        assert!(
            (x - want_x).abs() < 0.1 && (y - want_y).abs() < 0.1,
            "disc {disc} at {rect:?}: ink middle ({x}, {y}), not ({want_x}, {want_y})"
        );
    }
}

#[test]
fn a_disc_is_centered_on_the_capital_letters_of_its_text() {
    let mut text = Text::with_icons(Some(icon));
    let block = text.block("Pay {2}{U}.", PROMPT, &[], None).clone();
    let file = &ALL[usize::from(PROMPT.font.face(PROMPT.weight, false))];
    let cap = cap_height(file.data).expect("the serif face has a cap height") * PROMPT.size;
    let middle = block.lines[0].baseline - cap / 2.0;
    for symbol in &block.symbols {
        let center = symbol.rect.y + symbol.rect.height / 2.0;
        assert!(
            (center - middle).abs() < 0.1,
            "{symbol:?}: {center} not {middle}"
        );
    }
}

#[test]
fn a_larger_symbol_is_centered_on_the_count_beside_it() {
    // A count in the text's own style, after a larger symbol in a span.
    let count = TypeStyle {
        font: Font::OpenSans,
        weight: 700,
        size: 15.0,
        line_height: 1.0,
        ..PROMPT
    };
    let spans = [Span {
        range: 0..3,
        style: TypeStyle {
            weight: 400,
            size: 20.0,
            ..count
        },
        color: None,
    }];
    let mut text = Text::with_icons(Some(icon));
    let block = text.block("{U}3", count, &spans, None).clone();
    let symbol = block.symbols[0].rect;
    assert!((symbol.height - 20.0).abs() < 0.01, "{symbol:?}");
    let digit = block
        .glyphs
        .iter()
        .find(|glyph| block.run(glyph.run).color.is_none())
        .expect("the count's digit");
    let [_, bottom, _, top] = ink(ALL[usize::from(digit.font)].data, 0, digit.glyph).expect("a 3");
    let digit_middle = digit.y - top.midpoint(bottom) * count.size;
    let center = symbol.y + symbol.height / 2.0;
    assert!(
        (center - digit_middle).abs() < 0.5,
        "disc center {center}, digit middle {digit_middle}"
    );
}

#[test]
fn every_bundled_glyph_has_the_left_side_bearing_of_its_outline() {
    // A TrueType rasterizer moves an outline so that its left edge lies at its `hmtx` left side
    // bearing. A font editor that wrote zero bearings drew every inline icon's glyph left of
    // its disc, though shaping, which reads advances only, put it in the middle.
    use read_fonts::types::GlyphId;
    use read_fonts::{FontRef, TableProvider};

    for file in &ALL {
        let font = FontRef::new(file.data).expect("a font");
        let (loca, glyf, hmtx) = (
            font.loca(None).expect("loca"),
            font.glyf().expect("glyf"),
            font.hmtx().expect("hmtx"),
        );
        let count = font.maxp().expect("maxp").num_glyphs();
        let wrong: Vec<u16> = (0..count)
            .filter(|&id| {
                let glyph = GlyphId::new(u32::from(id));
                let Ok(Some(outline)) = loca.get_glyf(glyph, &glyf) else {
                    return false;
                };
                hmtx.side_bearing(glyph) != Some(outline.x_min())
            })
            .collect();
        assert!(
            wrong.is_empty(),
            "{}: {} glyphs, first {:?}",
            file.file,
            wrong.len(),
            &wrong[..wrong.len().min(5)]
        );
    }
}
