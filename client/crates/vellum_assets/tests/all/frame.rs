//! Vellum's drawn card frame: the picture of a face whose scan has not been downloaded, at both
//! face sizes.

use kit_base::atlas::{FaceId, FaceSize};
use vellum_assets::{
    AdventureBox, AdventureFace, FaceText, MatchFace, Plate, PlateKind, cost_over, dimensions,
    frame, frames_drawn_on_this_thread, mode_over, plate_over, title_over, type_line_over,
};

const SIZES: [FaceSize; 2] = [FaceSize::Board, FaceSize::Full];

/// A face with `text`'s words and no card behind it.
fn made_up(name: &str, colors: &[&str], text: FaceText) -> MatchFace {
    MatchFace {
        scan: String::new(),
        key: String::new(),
        fallback: None,
        name: name.to_owned(),
        colors: colors.iter().map(|&c| c.to_owned()).collect(),
        text,
        plate: None,
        printed_cost: None,
        printed_type_line: None,
        title: None,
        mode: None,
        declared_x: None,
        adventure: None,
        half: false,
        split: None,
    }
}

/// The pixels of a face `width` pixels wide whose channels are all below `dark`, in the rows
/// and columns given as shares of the face's height and width.
fn dark_pixels(
    pixels: &[u8],
    width: u32,
    rows: (f32, f32),
    columns: (f32, f32),
    dark: u8,
) -> usize {
    let height = pixels.len() as u32 / 4 / width;
    let span = |(from, to): (f32, f32), length: u32| {
        (from * length as f32) as u32..(to * length as f32) as u32
    };
    let mut count = 0;
    for y in span(rows, height) {
        for x in span(columns, width) {
            let at = ((y * width + x) * 4) as usize;
            if pixels[at..at + 3].iter().all(|&c| c < dark) {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn counterspell_is_drawn_at_both_sizes_with_its_name_inked_in_the_name_bar() {
    let counterspell = made_up(
        "Counterspell",
        &["U"],
        FaceText {
            mana_cost: Some("{U}{U}".to_owned()),
            type_line: "Instant".to_owned(),
            rules: Some("Counter target spell.".to_owned()),
            ..FaceText::default()
        },
    );
    assert_eq!(counterspell.text.mana_cost.as_deref(), Some("{U}{U}"));
    for size in SIZES {
        let pixels = frame(&counterspell, size);
        let (width, height) = dimensions(size);
        assert_eq!(pixels.len(), (width * height * 4) as usize, "{size:?}");
        // The name bar's middle third, from the rim's left edge: about a tenth of the face from
        // its top on both frames. Its color is pale blue, its name nearly black.
        let rows = match size {
            FaceSize::Board => (0.07, 0.12),
            FaceSize::Full => (0.075, 0.12),
        };
        let inked = dark_pixels(&pixels, width, rows, (0.12, 0.45), 60);
        assert!(
            inked > 20,
            "{size:?}: {inked} pixels of ink in the name bar"
        );
        // The bar's right end, past the name and (on the full frame) the cost's left edge, holds
        // no ink.
        let bar = dark_pixels(&pixels, width, rows, (0.6, 0.7), 60);
        assert_eq!(bar, 0, "{size:?}");
    }
}

#[test]
fn a_long_rules_text_shrinks_to_fit_its_box() {
    let text = |rules: &str| FaceText {
        type_line: "Sorcery".to_owned(),
        rules: Some(rules.to_owned()),
        ..FaceText::default()
    };
    let long = ["Draw a card, then scry {2}."; 80].join(" ");
    assert!(long.split_whitespace().count() >= 400);
    let blank = frame(&made_up("Long", &["U"], text("")), FaceSize::Full);
    let full = frame(&made_up("Long", &["U"], text(&long)), FaceSize::Full);
    let (width, height) = dimensions(FaceSize::Full);
    let row = (width * 4) as usize;
    // The rules box ends a little above the card's foot (`card-full`'s padding, 0.84em, and the
    // rim's, 0.23em); every pixel below it is the same as with no text.
    let foot = (height as f32 - 1.2 * width as f32 / 12.0) as usize;
    assert_eq!(
        full[foot * row..],
        blank[foot * row..],
        "the text ran out of its box"
    );
    // The type bar above the box is untouched too.
    let top = (height as f32 * 0.55) as usize;
    assert_eq!(full[..top * row], blank[..top * row]);
    // And the box is full of words.
    let words = dark_pixels(&full, width, (0.62, 0.9), (0.1, 0.9), 90);
    assert!(words > 5_000, "{words} pixels of words");
}

#[test]
fn a_token_a_planeswalker_and_an_ability_plate_draw() {
    let token = made_up(
        "Spirit",
        &["W"],
        FaceText {
            type_line: "Token Creature — Spirit".to_owned(),
            rules: Some("Flying".to_owned()),
            power: Some("1".to_owned()),
            toughness: Some("1".to_owned()),
            token: true,
            ..FaceText::default()
        },
    );
    let walker = made_up(
        "Walker",
        &["W", "U"],
        FaceText {
            mana_cost: Some("{2}{W}{U}".to_owned()),
            type_line: "Legendary Planeswalker".to_owned(),
            rules: Some("+1: Draw a card.\n−3: Tap target creature.".to_owned()),
            loyalty: Some("4".to_owned()),
            ..FaceText::default()
        },
    );
    let mut plate = walker.clone();
    plate.plate = Some(Plate {
        source: FaceId(1),
        kind: PlateKind::Activated,
        choice: false,
        scroll: false,
        rules_size: 74,
        rules: "+1: Draw a card.".to_owned(),
        title: None,
        numeral: None,
    });
    for size in SIZES {
        let (width, height) = dimensions(size);
        for face in [&token, &walker, &plate] {
            assert_eq!(frame(face, size).len(), (width * height * 4) as usize);
        }
        // The token's body is pewter where a card's is black: its foot, below the rim.
        let token = frame(&token, size);
        let at = (((height - 4) * width + width / 2) * 4) as usize;
        assert!(
            token[at] > 90,
            "{size:?}: the token's foot is {:?}",
            &token[at..at + 3]
        );
    }
    assert!(frames_drawn_on_this_thread() >= 6);
}

#[test]
fn a_scanned_ability_choice_preserves_the_art_and_covers_the_printed_text() {
    let size = FaceSize::Full;
    let (width, height) = dimensions(size);
    let scan = [80, 90, 100, 255];
    let plate = Plate {
        source: FaceId(1),
        kind: PlateKind::Activated,
        choice: true,
        scroll: false,
        rules_size: 74,
        rules: "{T}: Draw a card.".to_owned(),
        title: None,
        numeral: None,
    };
    let mut face = made_up(
        "Seer",
        &["U"],
        FaceText {
            type_line: "Artifact".to_owned(),
            rules: Some("{T}: Draw a card.".to_owned()),
            ..FaceText::default()
        },
    );
    face.plate = Some(plate);
    let pixels = plate_over(scan.repeat((width * height) as usize), &face, size);
    let pixel = |x: u32, y: u32| {
        let at = ((y * width + x) * 4) as usize;
        &pixels[at..at + 4]
    };
    assert_eq!(pixel(width / 2, height / 4), scan);
    assert_ne!(pixel(width / 2, height * 9 / 10), scan);
    assert_eq!(pixel(width / 8, height - 1)[3], 0);
    assert_eq!(pixel(width / 2, height - 2)[3], 255);
}

/// A Saga's scroll holds its scan's art, cut where that kind of Saga prints it, on parchment with
/// a margin at the left for the numerals, and nothing outside its rolls.
#[test]
fn a_sagas_scroll_holds_the_art_of_its_scan() {
    let (ordinary, creature) = ((0.1145, 0.8365), (0.2115, 0.755));
    for (power, (top, bottom)) in [(None, ordinary), (Some("4".to_owned()), creature)] {
        for size in SIZES {
            let (width, height) = dimensions(size);
            let (art, words) = ([20, 200, 40, 255], [240, 20, 220, 255]);
            let mut scan = Vec::new();
            for y in 0..height {
                for x in 0..width {
                    let at = (x as f32 / width as f32, y as f32 / height as f32);
                    // A little past the printed edge, which resampling mixes in.
                    let inside = (0.493..0.930).contains(&at.0)
                        && (top - 0.01..bottom + 0.01).contains(&at.1);
                    scan.extend(if inside { art } else { words });
                }
            }
            let mut face = made_up(
                "Saga",
                &["U"],
                FaceText {
                    type_line: "Enchantment — Saga".to_owned(),
                    power: power.clone(),
                    ..FaceText::default()
                },
            );
            face.plate = Some(Plate {
                source: FaceId(1),
                kind: PlateKind::Triggered,
                choice: false,
                scroll: true,
                rules_size: 74,
                rules: String::new(),
                title: None,
                numeral: None,
            });
            let pixels = plate_over(scan, &face, size);
            let pixel = |x: f32, y: f32| {
                let (x, y) = ((x * width as f32) as u32, (y * height as f32) as u32);
                let at = ((y * width + x) * 4) as usize;
                [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]
            };
            assert_eq!(pixel(0.585, 0.5), art, "{size:?}, {power:?}: the art");
            assert_eq!(pixel(0.005, 0.5)[3], 0, "{size:?}: beside the parchment");
            let margin = pixel(0.165, 0.5);
            assert_eq!(margin[3], 255);
            assert!(
                margin[..3].iter().all(|&c| c > 150),
                "parchment: {margin:?}"
            );
            let print = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[0] > 200 && p[1] < 60);
            assert_eq!(print.count(), 0, "{size:?}: some of the scan's words show");
        }
    }
}

/// The plate's paper at `face`'s full size: the average color of a strip down its left side,
/// clear of the label and the words.
fn plate_paper(face: &MatchFace) -> [f32; 3] {
    let size = FaceSize::Full;
    let (width, height) = dimensions(size);
    let pixels = plate_over(vec![128; (width * height * 4) as usize], face, size);
    let mut sum = [0.0; 3];
    let mut count = 0.0;
    for y in (height * 70 / 100)..(height * 90 / 100) {
        for x in (width * 9 / 100)..(width * 11 / 100) {
            let at = ((y * width + x) * 4) as usize;
            for (total, &value) in sum.iter_mut().zip(&pixels[at..at + 3]) {
                *total += f32::from(value);
            }
            count += 1.0;
        }
    }
    sum.map(|total| total / count)
}

/// WCAG's relative luminance of an sRGB color given in 0 to 255.
fn luminance(rgb: [f32; 3]) -> f32 {
    let linear = rgb.map(|c| {
        let c = c / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
}

#[test]
fn each_frame_family_has_its_own_legible_plate() {
    let ability = |colors: &[&str], type_line: &str, rules: &str| {
        let mut face = made_up(
            "Source",
            colors,
            FaceText {
                type_line: type_line.to_owned(),
                rules: Some(rules.to_owned()),
                ..FaceText::default()
            },
        );
        face.plate = Some(Plate {
            source: FaceId(1),
            kind: PlateKind::Activated,
            choice: false,
            scroll: false,
            rules_size: 74,
            rules: rules.lines().last().unwrap_or_default().to_owned(),
            title: None,
            numeral: None,
        });
        face
    };
    let families = [
        ("white", ability(&["W"], "Creature", "{1}: Gain 1 life.")),
        ("blue", ability(&["U"], "Creature", "{1}: Scry 1.")),
        ("black", ability(&["B"], "Creature", "{1}: Lose 1 life.")),
        ("red", ability(&["R"], "Creature", "{1}: Deal 1 damage.")),
        ("green", ability(&["G"], "Creature", "{1}: Untap it.")),
        (
            "multicolored",
            ability(&["W", "U"], "Creature", "{1}: Tap it."),
        ),
        ("colorless", ability(&[], "Artifact", "{1}: Draw a card.")),
        (
            "land",
            ability(&[], "Land", "{T}: Add {C}.\n{1}, {T}: Scry 1."),
        ),
        // A colorless land that adds blue mana has a blue frame, as Lonely Sandbar does. Its
        // ability is the blue card's, so that the words cover the same pixels.
        (
            "blue land",
            ability(&[], "Land", "{T}: Add {U}.\n{1}: Scry 1."),
        ),
    ];
    let papers: Vec<_> = families.iter().map(|(_, face)| plate_paper(face)).collect();
    let ink = luminance([20.0, 18.0, 16.0]);
    for ((name, _), paper) in families.iter().zip(&papers) {
        let contrast = (luminance(*paper) + 0.05) / (ink + 0.05);
        assert!(
            contrast >= 7.0,
            "{name}: the words' contrast is {contrast:.1} on {paper:?}"
        );
    }
    // Every family but the blue land is told apart from every other by its paper.
    for (i, ((a, _), first)) in families.iter().zip(&papers).enumerate().take(8) {
        for ((b, _), second) in families.iter().zip(&papers).take(8).skip(i + 1) {
            let apart: f32 = first.iter().zip(second).map(|(x, y)| (x - y).abs()).sum();
            assert!(
                apart > 12.0,
                "{a} and {b} plates look alike: {first:?} and {second:?}"
            );
        }
    }
    let distance = |other: &[f32; 3]| -> f32 {
        papers[8]
            .iter()
            .zip(other)
            .map(|(x, y)| (x - y).abs())
            .sum()
    };
    let nearest = (0..8)
        .min_by(|&a, &b| distance(&papers[a]).total_cmp(&distance(&papers[b])))
        .map(|at| families[at].0);
    assert_eq!(
        nearest,
        Some("blue"),
        "the blue land's plate is {:?}",
        papers[8]
    );
}

/// A card in hand whose cost a reduction changed, such as Reality Smasher beside Eye of Ugin, is
/// its scan with the current cost drawn over the scan's cost corner: the art and the rest of the
/// name bar are the scan's, never a drawn card's.
#[test]
fn a_reduced_cost_is_drawn_over_the_scans_cost_corner() {
    let mut smasher = made_up(
        "Reality Smasher",
        &[],
        FaceText {
            mana_cost: Some("{2}{C}".to_owned()),
            type_line: "Creature — Eldrazi".to_owned(),
            ..FaceText::default()
        },
    );
    let magenta = [0xff, 0x00, 0xff];
    for size in SIZES {
        let (width, height) = dimensions(size);
        // A scan that is pure magenta, a color no frame uses.
        let scan = [0xff, 0x00, 0xff, 0xff].repeat((width * height) as usize);
        let at = |pixels: &[u8], x: f32, y: f32| {
            let at =
                (((y * height as f32) as u32 * width + (x * width as f32) as u32) * 4) as usize;
            [pixels[at], pixels[at + 1], pixels[at + 2]]
        };
        smasher.printed_cost = None;
        assert_eq!(
            cost_over(scan.clone(), &smasher, size),
            scan,
            "{size:?}: a printed cost leaves the scan alone"
        );
        smasher.printed_cost = Some("{4}{C}".to_owned());
        let shown = cost_over(scan, &smasher, size);
        assert_eq!(at(&shown, 0.5, 0.3), magenta, "{size:?}: the art");
        assert_eq!(at(&shown, 0.3, 0.068), magenta, "{size:?}: the name");
        assert_eq!(at(&shown, 0.5, 0.9), magenta, "{size:?}: the rules box");
        assert_ne!(at(&shown, 0.9, 0.068), magenta, "{size:?}: the cost corner");
    }
}

/// Each current cost is a picture of its own, so a cost that falls again is drawn again.
#[test]
fn each_reduced_cost_draws_its_own_symbols() {
    let mut monitor = made_up("Thought Monitor", &["U"], FaceText::default());
    monitor.printed_cost = Some("{6}{U}".to_owned());
    let size = FaceSize::Board;
    let (width, height) = dimensions(size);
    let scan = vec![128; (width * height * 4) as usize];
    monitor.text.mana_cost = Some("{1}{U}".to_owned());
    let one = cost_over(scan.clone(), &monitor, size);
    monitor.text.mana_cost = Some("{U}".to_owned());
    assert_ne!(cost_over(scan, &monitor, size), one);
}

/// A hybrid symbol was left out of a drawn card's cost and printed as the letters "{B/R}" in its
/// rules text. Each half is a disc of its own color, the first up and to the left of the second.
#[test]
fn a_hybrid_symbol_is_two_discs_in_the_cost_and_the_rules_text() {
    const BLACK: [u8; 3] = [0xb3, 0xa8, 0xa3];
    const RED: [u8; 3] = [0xef, 0x9c, 0x7c];
    let goblin = made_up(
        "Ultimate Green Goblin",
        &["B", "R"],
        FaceText {
            mana_cost: Some("{B/R}".to_owned()),
            type_line: "Legendary Creature — Goblin Human Villain".to_owned(),
            rules: Some("{B/R}".to_owned()),
            ..FaceText::default()
        },
    );
    // The board's smaller face shows neither a cost nor rules text.
    let size = FaceSize::Full;
    let (width, height) = dimensions(size);
    let pixels = frame(&goblin, size);
    // The middle of the pixels of exactly `color` in the rows given as shares of the height.
    let middle = |color: [u8; 3], rows: (f32, f32)| {
        let (mut count, mut sum) = (0.0_f32, (0.0_f32, 0.0_f32));
        for y in (rows.0 * height as f32) as u32..(rows.1 * height as f32) as u32 {
            for x in 0..width {
                let at = ((y * width + x) * 4) as usize;
                if pixels[at..at + 3] == color {
                    count += 1.0;
                    sum = (sum.0 + x as f32, sum.1 + y as f32);
                }
            }
        }
        assert!(count > 0.0, "no disc of {color:?} in {rows:?}");
        (sum.0 / count, sum.1 / count)
    };
    for rows in [(0.0, 0.15), (0.6, 1.0)] {
        let (black, red) = (middle(BLACK, rows), middle(RED, rows));
        assert!(
            black.0 < red.0 && black.1 < red.1,
            "{black:?} {red:?} in {rows:?}"
        );
    }
}

/// Each mode of a "Choose two" Command shows its own words, as Arena's mode chooser does: the
/// rules box of the scan is covered in its own paper color and the mode is inked in it, and
/// the rest of the scan is untouched. Two modes are two different pictures.
#[test]
fn each_mode_prints_its_words_over_the_scan_s_rules_box() {
    let mut command = made_up("Kozilek's Command", &[], FaceText::default());
    let paper = [0xe8, 0xe0, 0xd0];
    for size in SIZES {
        let (width, height) = dimensions(size);
        // Art that is pure magenta, a color no frame uses, over a pale rules box.
        let mut scan = [0xff, 0x00, 0xff, 0xff].repeat((width * height) as usize);
        let rules_top = (0.63 * height as f32) as usize;
        for pixel in scan
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .skip(rules_top * width as usize)
        {
            pixel[..3].copy_from_slice(&paper);
        }
        command.mode = None;
        assert_eq!(
            mode_over(scan.clone(), &command, size),
            scan,
            "{size:?}: a card's own face leaves the scan alone"
        );
        command.mode = Some("Target player scries X, then draws a card.".to_owned());
        let scries = mode_over(scan.clone(), &command, size);
        let at = |pixels: &[u8], x: f32, y: f32| {
            let at =
                (((y * height as f32) as u32 * width + (x * width as f32) as u32) * 4) as usize;
            [pixels[at], pixels[at + 1], pixels[at + 2]]
        };
        assert_eq!(
            at(&scries, 0.5, 0.3),
            [0xff, 0x00, 0xff],
            "{size:?}: the art"
        );
        assert_eq!(
            at(&scries, 0.9, 0.65),
            paper,
            "{size:?}: the box keeps its paper"
        );
        assert!(
            dark_pixels(&scries, width, (0.66, 0.88), (0.08, 0.92), 100) > 0,
            "{size:?}: the mode's words are inked in the rules box"
        );
        command.mode = Some("Exile up to X target cards from graveyards.".to_owned());
        assert_ne!(
            mode_over(scan, &command, size),
            scries,
            "{size:?}: each mode is a picture of its own"
        );
    }
}

/// Layout checks see the face as a single image. Measure the ink of a short
/// instruction in both versions of the face. At 124 points wide, ordinary
/// card text had letters only four points tall in the chooser.
#[test]
fn a_short_mode_uses_the_space_in_the_rules_box() {
    let mut spell = made_up("Preordain", &[], FaceText::default());
    spell.mode = Some("Scry 2.".to_owned());
    spell.text.rules.clone_from(&spell.mode);
    for size in SIZES {
        let (width, height) = dimensions(size);
        let scan = [255; 4].repeat((width * height) as usize);
        for pixels in [mode_over(scan, &spell, size), frame(&spell, size)] {
            let rows = pixels.chunks_exact(width as usize * 4);
            let ink = rows
                .enumerate()
                .filter(|(y, row)| {
                    let down = *y as f32 / height as f32;
                    (0.67..0.87).contains(&down)
                        && row[width as usize / 2..width as usize * 3]
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .any(|pixel| pixel[..3].iter().all(|&channel| channel < 100))
                })
                .count();
            assert!(
                ink as f32 * 124.0 / width as f32 >= 8.0,
                "{size:?}: {ink} rows of ink"
            );
        }
    }
}

/// A copy whose type line an effect changed, as Mockingbird makes a Zombie a Zombie Bird, prints
/// the current type line over its scan's type bar, in the bar's own color, and the rest of the
/// scan, including the set symbol at the bar's right end, is untouched.
#[test]
fn a_changed_type_line_is_printed_over_the_scan_s_type_bar() {
    let mut supplier = made_up(
        "Stitcher's Supplier",
        &["B"],
        FaceText {
            type_line: "Creature \u{2014} Zombie Bird".to_owned(),
            ..FaceText::default()
        },
    );
    let bar = [0xc0, 0xbc, 0xb8];
    for size in SIZES {
        let (width, height) = dimensions(size);
        // Art that is pure magenta, a color no frame uses, with a pale type bar across it.
        let mut scan = [0xff, 0x00, 0xff, 0xff].repeat((width * height) as usize);
        let rows = (0.56 * height as f32) as usize..(0.62 * height as f32) as usize;
        for row in rows {
            let from = row * width as usize * 4;
            for pixel in scan[from..from + width as usize * 4].as_chunks_mut::<4>().0 {
                pixel[..3].copy_from_slice(&bar);
            }
        }
        supplier.printed_type_line = None;
        assert_eq!(
            type_line_over(scan.clone(), &supplier, size),
            scan,
            "{size:?}: a card whose type line is the printed one keeps its scan"
        );
        supplier.printed_type_line = Some("Creature \u{2014} Zombie".to_owned());
        let shown = type_line_over(scan.clone(), &supplier, size);
        let at = |pixels: &[u8], x: f32, y: f32| {
            let at =
                (((y * height as f32) as u32 * width + (x * width as f32) as u32) * 4) as usize;
            [pixels[at], pixels[at + 1], pixels[at + 2]]
        };
        assert_eq!(
            at(&shown, 0.5, 0.3),
            [0xff, 0x00, 0xff],
            "{size:?}: the art"
        );
        assert_eq!(
            at(&shown, 0.5, 0.75),
            [0xff, 0x00, 0xff],
            "{size:?}: the rules box"
        );
        assert_eq!(
            at(&shown, 0.88, 0.59),
            bar,
            "{size:?}: the set symbol's end of the bar"
        );
        assert!(
            dark_pixels(&shown, width, (0.568, 0.611), (0.07, 0.82), 100) > 0,
            "{size:?}: the current type line is inked on the bar"
        );
    }
}

/// Average RGB brightness in a normalized region of a face image.
fn mean_brightness(pixels: &[u8], width: u32, rows: (f32, f32), columns: (f32, f32)) -> f32 {
    let height = pixels.len() as u32 / 4 / width;
    let span = |(from, to): (f32, f32), length: u32| {
        (from * length as f32) as u32..(to * length as f32) as u32
    };
    let mut sum = 0.0_f64;
    let mut count = 0_u64;
    for y in span(rows, height) {
        for x in span(columns, width) {
            let at = ((y * width + x) * 4) as usize;
            sum += f64::from(pixels[at]) + f64::from(pixels[at + 1]) + f64::from(pixels[at + 2]);
            count += 3;
        }
    }
    (sum / count as f64) as f32
}

/// An Adventure card draws the permanent's title, cost, art, type line, rules and power/toughness
/// alongside the Adventure's name, cost, type line and rules in a distinct lower-left box, and
/// visually distinguishes the Adventure box when that face is active.
#[test]
fn an_adventure_frame_draws_both_faces_and_distinguishes_the_active_adventure_box() {
    let ordinary = made_up(
        "Brazen Borrower",
        &["U"],
        FaceText {
            mana_cost: Some("{1}{U}{U}".to_owned()),
            type_line: "Creature — Faerie Rogue".to_owned(),
            rules: Some(
                "Flash\nFlying\nThis creature can block only creatures with flying.".to_owned(),
            ),
            power: Some("3".to_owned()),
            toughness: Some("1".to_owned()),
            ..FaceText::default()
        },
    );
    let adventure = |active| AdventureFace {
        name: "Petty Theft".to_owned(),
        colors: vec!["U".to_owned()],
        text: FaceText {
            mana_cost: Some("{1}{U}".to_owned()),
            type_line: "Instant — Adventure".to_owned(),
            rules: Some(
                "Return target nonland permanent an opponent controls to its owner's hand."
                    .to_owned(),
            ),
            ..FaceText::default()
        },
        active,
    };
    let perm_active = ordinary
        .clone()
        .with_adventure(Some(adventure(AdventureBox::Permanent)));
    let adv_active = ordinary
        .clone()
        .with_adventure(Some(adventure(AdventureBox::Adventure)));
    assert_eq!(perm_active.adventure_box(), Some(AdventureBox::Permanent));
    assert!(!perm_active.is_adventure_active());
    assert_eq!(adv_active.adventure_box(), Some(AdventureBox::Adventure));
    assert!(adv_active.is_adventure_active());

    for size in SIZES {
        let (width, height) = dimensions(size);
        let expected_len = (width * height * 4) as usize;
        assert_eq!(frame(&perm_active, size).len(), expected_len);
        assert_eq!(frame(&adv_active, size).len(), expected_len);
    }

    let (width, height) = dimensions(FaceSize::Full);
    let row = (width * 4) as usize;
    let plain_px = frame(&ordinary, FaceSize::Full);
    let perm_px = frame(&perm_active, FaceSize::Full);
    let adv_px = frame(&adv_active, FaceSize::Full);

    // Above the lower rules area (name bar, art and type bar), both Adventure states match the
    // ordinary permanent frame pixel-for-pixel.
    let upper = (height as f32 * 0.58) as usize;
    assert_eq!(perm_px[..upper * row], plain_px[..upper * row]);
    assert_eq!(adv_px[..upper * row], plain_px[..upper * row]);

    // The lower-left Adventure box has ink in its header, type band and rules body, and the
    // lower-right box has ink for the permanent's rules.
    assert!(
        dark_pixels(&adv_px, width, (0.64, 0.72), (0.09, 0.48), 80) > 60,
        "Adventure header and type line should be inked in the lower-left box"
    );
    assert!(
        dark_pixels(&adv_px, width, (0.74, 0.90), (0.09, 0.48), 80) > 100,
        "Adventure rules text should be inked in the lower-left box"
    );
    assert!(
        dark_pixels(&adv_px, width, (0.64, 0.85), (0.53, 0.90), 80) > 80,
        "Permanent rules text should be inked in the lower-right box"
    );

    // When the Adventure box is active, the inactive permanent rules half is dimmed and the
    // combined lower area differs clearly from the permanent-active frame.
    let perm_right = mean_brightness(&perm_px, width, (0.66, 0.84), (0.54, 0.88));
    let adv_right = mean_brightness(&adv_px, width, (0.66, 0.84), (0.54, 0.88));
    assert!(
        adv_right < perm_right - 15.0,
        "active Adventure should dim the permanent rules half ({adv_right:.1} vs {perm_right:.1})"
    );
    assert_ne!(
        perm_px[upper * row..],
        plain_px[upper * row..],
        "Adventure lower layout differs from an ordinary frame"
    );
}

#[test]
fn interface_font_scale_keeps_printed_card_text_at_its_original_size() {
    use kit_base::tokens::type_style;
    use kit_text::text::Text;

    let card = made_up(
        "Counterspell",
        &["U"],
        FaceText {
            mana_cost: Some("{U}{U}".to_owned()),
            type_line: "Instant".to_owned(),
            rules: Some("Counter target spell.".to_owned()),
            ..FaceText::default()
        },
    );
    let mut interface = Text::new();
    let style = type_style::BODY;
    let normal = interface.measure(&card.name, style, &[], None).0;
    let printed = frame(&card, FaceSize::Full);

    interface.set_font_scale(1.5);
    let large = interface.measure(&card.name, style, &[], None).0;
    assert!(large > normal);
    assert_eq!(frame(&card, FaceSize::Full), printed);
}

/// The scene checks cannot see the ink in a texture. Only the selected lines should
/// change when a different pair is announced, on the scan and the drawn frame alike.
#[test]
fn announced_modes_change_the_ink_of_the_selected_bullets() {
    let mut spell = made_up(
        "Command",
        &[],
        FaceText {
            rules: Some("Choose two —\n• Draw a card.\n• Gain 3 life.\n• Scry 1.".into()),
            ..FaceText::default()
        },
    );
    for size in SIZES {
        let (width, height) = dimensions(size);
        let scan = [240, 240, 240, 255].repeat((width * height) as usize);
        let render = |spell: &MatchFace| [mode_over(scan.clone(), spell, size), frame(spell, size)];
        spell.mode = Some("Draw a card.\nScry 1.".into());
        let first = render(&spell);
        spell.mode = Some("Gain 3 life.\nScry 1.".into());
        let second = render(&spell);
        for (a, b) in first.iter().zip(second.iter()) {
            let colored_rows = |pixels: &[u8], blue: bool| {
                pixels
                    .chunks_exact(width as usize * 4)
                    .enumerate()
                    .skip(height as usize * 3 / 5)
                    .filter_map(|(y, row)| {
                        let colored = row.as_chunks::<4>().0.iter().any(|p| {
                            if blue {
                                p[2].saturating_sub(p[0]) > 80
                            } else {
                                p[0].saturating_sub(p[2]) > 80
                            }
                        });
                        colored.then_some(y)
                    })
                    .collect::<Vec<_>>()
            };
            let last = colored_rows(a, false);
            assert!(!last.is_empty());
            assert_eq!(last, colored_rows(b, false));
            let top = colored_rows(a, true);
            let middle = colored_rows(b, true);
            assert!(top.last().unwrap() < middle.first().unwrap());
            assert!(middle.last().unwrap() < last.first().unwrap());
        }
    }
}

#[test]
fn declared_x_is_drawn_in_blue_on_scans_and_frames_alone_and_with_modes() {
    let spell = made_up(
        "Forth Eorlingas!",
        &["R", "W"],
        FaceText {
            mana_cost: Some("{X}{R}{W}".into()),
            type_line: "Sorcery".into(),
            rules: Some(
                "Create X 2/2 red Human Knight creature tokens with trample and haste.".into(),
            ),
            ..FaceText::default()
        },
    );
    let mut modal = made_up(
        "Kozilek's Command",
        &[],
        FaceText {
            mana_cost: Some("{X}{C}{C}".into()),
            type_line: "Kindred Instant — Eldrazi".into(),
            rules: Some(
                "Choose two —\n• Target player creates X 0/1 colorless Eldrazi Spawn creature tokens.\n• Target player scries X, then draws a card.\n• Exile up to X target cards from graveyards."
                    .into(),
            ),
            ..FaceText::default()
        },
    );
    modal.mode = Some(
        "Choose two —\n• Target player creates X 0/1 colorless Eldrazi Spawn creature tokens.\n• Exile up to X target cards from graveyards."
            .into(),
    );
    let x2 = spell.clone().with_declared_x(Some(2));
    let x0 = spell.clone().with_declared_x(Some(0));
    let modal_x2 = modal.clone().with_declared_x(Some(2));
    for size in SIZES {
        let (width, height) = dimensions(size);
        let scan = [240, 240, 240, 255].repeat((width * height) as usize);
        assert_eq!(mode_over(scan.clone(), &spell, size), scan);
        let blue_rows = |pixels: &[u8]| {
            pixels
                .chunks_exact(width as usize * 4)
                .enumerate()
                .skip(height as usize * 3 / 5)
                .filter(|(_, row)| {
                    row.as_chunks::<4>()
                        .0
                        .iter()
                        .any(|p| p[2].saturating_sub(p[0]) > 80)
                })
                .count()
        };
        let x2_scan = mode_over(scan.clone(), &x2, size);
        let x2_frame = frame(&x2, size);
        assert!(blue_rows(&x2_scan) > 0, "{size:?}: scan inks X=2 in blue");
        assert!(blue_rows(&x2_frame) > 0, "{size:?}: frame inks X=2 in blue");
        let x0_scan = mode_over(scan.clone(), &x0, size);
        assert!(blue_rows(&x0_scan) > 0, "{size:?}: scan inks X=0 in blue");
        assert_ne!(x0_scan, x2_scan);

        let modes_only = mode_over(scan.clone(), &modal, size);
        let modes_and_x = mode_over(scan, &modal_x2, size);
        assert_ne!(modes_and_x, modes_only);
        assert!(blue_rows(&modes_and_x) > blue_rows(&modes_only));
    }
}

/// Earthbend's return is drawn over its land's scan. Its title goes in the title bar, and a plate
/// with no title of its own keeps the name the scan prints.
#[test]
fn an_ability_s_own_title_is_printed_over_the_scan_s_name() {
    let mut forest = made_up("Forest", &[], FaceText::default());
    let mut plate = Plate {
        source: FaceId(0),
        kind: PlateKind::Triggered,
        choice: false,
        scroll: false,
        rules_size: 74,
        rules: "When this dies or is exiled, return it.".to_owned(),
        title: None,
        numeral: None,
    };
    for size in SIZES {
        let (width, height) = dimensions(size);
        let scan = [0xc0, 0xbc, 0xb8, 0xff].repeat((width * height) as usize);
        plate.title = None;
        forest.plate = Some(plate.clone());
        assert_eq!(title_over(scan.clone(), &forest, size), scan, "{size:?}");
        plate.title = Some("Earthbend".to_owned());
        forest.plate = Some(plate.clone());
        let shown = title_over(scan.clone(), &forest, size);
        assert!(
            dark_pixels(&shown, width, (0.05, 0.093), (0.07, 0.6), 100) > 0,
            "{size:?}: the title is inked on the title bar"
        );
        let below = (0.12 * height as f32) as usize * width as usize * 4;
        assert_eq!(
            shown[below..],
            scan[below..],
            "{size:?}: the rest of the scan"
        );
    }
}

/// A copy that keeps its own name, as Superior Spider-Man does, prints it over the name on the
/// copied card's scan, and the mana cost at the title bar's right end stays.
#[test]
fn a_copy_s_own_name_is_printed_over_the_scan_s_name() {
    let mut bear = made_up(
        "Grizzly Bears",
        &["G"],
        FaceText {
            mana_cost: Some("{1}{G}".to_owned()),
            ..FaceText::default()
        },
    );
    bear.title = Some("Superior Spider-Man".to_owned());
    for size in SIZES {
        let (width, height) = dimensions(size);
        let mut scan = [0xc0, 0xbc, 0xb8, 0xff].repeat((width * height) as usize);
        // The cost, in a color no frame uses.
        for y in (0.05 * height as f32) as u32..(0.093 * height as f32) as u32 {
            for x in (0.84 * width as f32) as u32..(0.93 * width as f32) as u32 {
                let at = ((y * width + x) * 4) as usize;
                scan[at..at + 3].copy_from_slice(&[0xff, 0x00, 0xff]);
            }
        }
        let shown = title_over(scan.clone(), &bear, size);
        assert!(
            dark_pixels(&shown, width, (0.05, 0.093), (0.07, 0.6), 100) > 0,
            "{size:?}: the name is inked on the title bar"
        );
        let cost = |pixels: &[u8]| {
            let magenta = |pixel: &&[u8; 4]| pixel[..3] == [0xff, 0x00, 0xff];
            pixels.as_chunks::<4>().0.iter().filter(magenta).count()
        };
        assert_eq!(cost(&shown), cost(&scan), "{size:?}: the mana cost");
    }
}
