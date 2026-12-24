//! The design tokens the build script writes from `data/design-tokens.json`, against the CSS
//! values the web interface draws with.

use kit_base::paint::Shadow;
use kit_base::palette::Palette;
use kit_base::tokens::{color, shadow, size, space, type_style};
use kit_base::typography::fonts::Font;

#[test]
fn colors_are_the_css_values() {
    // `--text-faint` is `--text` at 38% opacity, the alpha rounded from 96.9.
    assert_eq!(
        color::TEXT_FAINT,
        [color::TEXT[0], color::TEXT[1], color::TEXT[2], 97]
    );
    // `--playable: rgb(var(--playable-rgb))`, with `--playable-rgb: 74 222 108`.
    assert_eq!(color::PLAYABLE, [74, 222, 108, 0xff]);
    // The flat layer's panel: `--surface` with the alpha `flat.color.PANEL` gives it.
    assert_eq!(
        color::PANEL,
        [
            color::SURFACE[0],
            color::SURFACE[1],
            color::SURFACE[2],
            0xe0
        ]
    );
    assert_eq!(color::CARD_PANEL, color::SURFACE);
    assert_eq!(color::SECONDARY, [0x10, 0x15, 0x20, 0xff]);
    assert_eq!(color::SILVER, [0x96, 0x9d, 0xb6, 0xff]);
}

#[test]
fn flat_values_follow_the_tokens_they_name() {
    // `--button-font: 24px`.
    exactly(type_style::BUTTON.size, 24.0);
    assert_eq!(type_style::BUTTON.font, Font::CrimsonPro);
    assert_eq!(type_style::BUTTON.weight, 590);
    // `--button-gap: 10px` and `--button-height: 48px`.
    exactly(space::M, 10.0);
    exactly(size::BUTTON_HEIGHT, 48.0);
    exactly(size::BUTTON_COMPACT_MIN_WIDTH, 132.0);
    exactly(size::BUTTON_PADDING, 21.6);
    exactly(size::FIELD_RADIUS, 7.0);
    exactly(size::SLIDER_THUMB, 20.0);
    assert!(type_style::ALL.contains(&type_style::TITLE));
}

#[test]
fn shadows_are_the_css_lists() {
    // `.tip`: `0 3px 8px rgb(0 0 0 / 50%)`, the alpha rounded from 127.5.
    assert_eq!(shadow::TIP, [Shadow::new(0.0, 3.0, 8.0, [0, 0, 0, 128])]);
    // `flat.shadow.LIFTED` names `--shadow-lifted`: two layers.
    assert_eq!(shadow::LIFTED.len(), 2);
    // An inset ring in the icon button's rim colour.
    assert_eq!(
        shadow::ICON_BUTTON[0],
        Shadow::new(0.0, 0.0, 0.0, color::ICON_BUTTON_RIM)
            .spread(1.0)
            .inset()
    );
}

/// Asserts that `a` is exactly `b`: a token's pixels are written as they are, not computed.
fn exactly(a: f32, b: f32) {
    assert_eq!(a.to_bits(), b.to_bits(), "{a} is not {b}");
}

/// The default palette holds the state colours the client drew before they moved into a palette,
/// so a player with Colourblind indicators off sees no change.
#[test]
fn default_palette_keeps_the_state_colours() {
    let palette = Palette::DEFAULT;
    assert_eq!(palette.aim_line, [20, 194, 255, 255]);
    assert_eq!(palette.friendly_target, [20, 235, 128, 255]);
    assert_eq!(palette.hostile_target, [255, 43, 26, 255]);
    assert_eq!(palette.attack_line, [235, 58, 78, 255]);
    assert_eq!(palette.block_line, [255, 168, 26, 255]);
    assert_eq!(palette.source_line, [136, 208, 192, 255]);
    assert_eq!(palette.aim_line_core, [220, 252, 255, 255]);
    assert_eq!(palette.friendly_target_core, [219, 255, 230, 255]);
    assert_eq!(palette.hostile_target_core, [255, 219, 179, 255]);
    assert_eq!(palette.attack_line_core, [255, 224, 230, 255]);
    assert_eq!(palette.block_line_core, [255, 247, 204, 255]);
    assert_eq!(palette.source_line_core, [224, 248, 242, 255]);
    assert_eq!(palette.mark_eligible, [51, 220, 254, 255]);
    assert_eq!(palette.mark_hover, [90, 175, 255, 255]);
    assert_eq!(palette.mark_selected, [255, 205, 96, 255]);
    assert_eq!(palette.mark_suggested, color::GLOW);
    assert_eq!(palette.mark_paying, [243, 234, 215, 255]);
    assert_eq!(palette.mark_friendly_target, [116, 240, 136, 255]);
    assert_eq!(palette.mark_hostile_target, [255, 92, 74, 255]);
    assert_eq!(Palette::of(false), &Palette::DEFAULT);
}

/// The colourblind palette changes only the colours that told a friendly target from a hostile
/// one, and none of its target colours is the eligible cyan, the outline of a card you can play.
#[test]
fn colourblind_palette_swaps_only_the_target_colours() {
    let palette = Palette::of(true);
    assert_eq!(palette, &Palette::COLOURBLIND);
    let targets = [
        palette.friendly_target,
        palette.hostile_target,
        palette.mark_friendly_target,
        palette.mark_hostile_target,
    ];
    let defaults = [
        Palette::DEFAULT.friendly_target,
        Palette::DEFAULT.hostile_target,
        Palette::DEFAULT.mark_friendly_target,
        Palette::DEFAULT.mark_hostile_target,
    ];
    for (colour, default) in targets.into_iter().zip(defaults) {
        assert_ne!(colour, default);
        assert_ne!(colour, palette.mark_eligible);
    }
    assert_eq!(
        Palette {
            friendly_target: Palette::DEFAULT.friendly_target,
            hostile_target: Palette::DEFAULT.hostile_target,
            friendly_target_core: Palette::DEFAULT.friendly_target_core,
            hostile_target_core: Palette::DEFAULT.hostile_target_core,
            mark_friendly_target: Palette::DEFAULT.mark_friendly_target,
            mark_hostile_target: Palette::DEFAULT.mark_hostile_target,
            mark_suggested: Palette::DEFAULT.mark_suggested,
            ..*palette
        },
        Palette::DEFAULT
    );
}

/// Tokens whose colour is warm (hue 10 to 55 degrees, saturation 0.3 or more) because they
/// colour a mark on a card or a player, and not chrome. Each has the reason, in a few words.
const WARM_MARKS: &[(&str, &str)] = &[
    ("gold", "the outline of a picked card, as Arena draws it"),
    ("THINKING", "the thinking indicator's spinner"),
    (
        "SPEED_3",
        "the third chevron of a player's speed, yellow as in Arena",
    ),
];

/// Every colour written in `text`: a `#` hex colour or an `rgb()` or `rgba()` call, as
/// `[red, green, blue, alpha]` with every part from 0 to 1.
fn colours_in(text: &str) -> Vec<[f32; 4]> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(['#', 'r']) {
        rest = &rest[at..];
        if let Some(hex) = rest.strip_prefix('#') {
            let digits: String = hex.chars().take_while(char::is_ascii_hexdigit).collect();
            let part = |i: usize, width: usize| {
                let text = &digits[i * width..(i + 1) * width];
                let value = f32::from(u8::from_str_radix(text, 16).unwrap());
                (if width == 1 { value * 17.0 } else { value }) / 255.0
            };
            match digits.len() {
                3 | 4 => found.push([
                    part(0, 1),
                    part(1, 1),
                    part(2, 1),
                    if digits.len() == 4 { part(3, 1) } else { 1.0 },
                ]),
                6 | 8 => found.push([
                    part(0, 2),
                    part(1, 2),
                    part(2, 2),
                    if digits.len() == 8 { part(3, 2) } else { 1.0 },
                ]),
                _ => {}
            }
            rest = &rest[1..];
        } else if rest.starts_with("rgb(") || rest.starts_with("rgba(") {
            let inside = &rest[rest.find('(').unwrap() + 1..];
            let inside = &inside[..inside.find(')').expect("rgb( is closed")];
            // `rgb(var(--playable-rgb))` names another token, which is checked on its own.
            let numbers: Vec<f32> = inside
                .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
                .filter(|part| !part.is_empty())
                .map_while(|part| {
                    let number = part.trim_end_matches('%').parse::<f32>().ok()?;
                    Some(number / if part.ends_with('%') { 100.0 } else { 1.0 })
                })
                .collect();
            if numbers.len() < 3 {
                rest = &rest[1..];
                continue;
            }
            let alpha = numbers.get(3).copied().unwrap_or(1.0);
            found.push([
                numbers[0] / 255.0,
                numbers[1] / 255.0,
                numbers[2] / 255.0,
                alpha,
            ]);
            rest = &rest[1..];
        } else {
            rest = &rest[1..];
        }
    }
    found
}

/// The hue in degrees and the HSV saturation of `[red, green, blue, ..]`.
fn hue_and_saturation([red, green, blue, _]: [f32; 4]) -> (f32, f32) {
    let high = red.max(green).max(blue);
    let low = red.min(green).min(blue);
    let spread = high - low;
    if spread <= 0.0 {
        return (0.0, 0.0);
    }
    let saturation = spread / high;
    let hue = if red >= green && red >= blue {
        ((green - blue) / spread).rem_euclid(6.0)
    } else if green >= blue {
        (blue - red) / spread + 2.0
    } else {
        (red - green) / spread + 4.0
    };
    (hue * 60.0, saturation)
}

#[test]
fn a_warm_colour_is_a_stated_mark_and_never_chrome() {
    let text =
        vellum_test_files::read_to_string("data/design-tokens.json").expect("the token file");
    let file: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut entries: Vec<(String, String)> = Vec::new();
    for token in file["tokens"].as_array().unwrap() {
        entries.push((
            token["name"].as_str().unwrap().to_owned(),
            token["value"].as_str().unwrap_or_default().to_owned(),
        ));
    }
    for group in ["color", "gradient", "shadow"] {
        for (name, token) in file["flat"][group].as_object().unwrap() {
            if let Some(value) = token["value"].as_str() {
                entries.push((name.clone(), value.to_owned()));
            }
        }
    }
    let is_warm = |value: &str| {
        colours_in(value).into_iter().any(|colour| {
            let (hue, saturation) = hue_and_saturation(colour);
            colour[3] > 0.0 && (10.0..=55.0).contains(&hue) && saturation >= 0.3
        })
    };
    let listed = |name: &str| WARM_MARKS.iter().any(|(mark, _)| *mark == name);
    let warm: Vec<&str> = entries
        .iter()
        .filter(|(name, value)| is_warm(value) && !listed(name))
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(
        warm.is_empty(),
        "{warm:?} are orange or gold. Use an Amethyst token for chrome (docs/amethyst/README.md), \
         or add the token's name to WARM_MARKS with the reason that it colours a mark."
    );
    let stale: Vec<&str> = WARM_MARKS
        .iter()
        .map(|(mark, _)| *mark)
        .filter(|mark| {
            !entries
                .iter()
                .any(|(name, value)| name == mark && is_warm(value))
        })
        .collect();
    assert!(
        stale.is_empty(),
        "{stale:?} are in WARM_MARKS but are no warm token: delete the entries"
    );
    assert!(WARM_MARKS.iter().all(|(_, reason)| !reason.is_empty()));
}

#[test]
fn the_hue_test_sees_an_orange_hex_colour() {
    let (hue, saturation) = hue_and_saturation(colours_in("0 0 0 1px #e4a242")[0]);
    assert!((hue - 36.0).abs() < 1.0 && saturation > 0.7);
    let (hue, _) = hue_and_saturation(colours_in("rgb(240 122 28 / 50%)")[0]);
    assert!((10.0..=55.0).contains(&hue));
}
