//! The scan of an Adventure or Omen card, made to show one of its halves.

use kit_base::atlas::FaceSize;
use vellum_assets::{
    AdventureBox, AdventureFace, FaceText, MatchFace, dimensions, frame, inset_over,
};

const SIZE: FaceSize = FaceSize::Full;
const RED: [u8; 4] = [200, 0, 0, 255];

fn face() -> MatchFace {
    let text = FaceText {
        type_line: "Creature — Dragon".to_owned(),
        ..FaceText::default()
    };
    let name = "Dirgur Island Dragon".to_owned();
    MatchFace::from_image("", name, vec!["U".to_owned()], text, None, None)
}

/// The color of `pixels` at the point `(x, y)`, in shares of the picture's sides.
fn at(pixels: &[u8], (x, y): (f32, f32)) -> [u8; 4] {
    let (width, height) = dimensions(SIZE);
    let (column, row) = ((x * width as f32) as usize, (y * height as f32) as usize);
    let start = (row * width as usize + column) * 4;
    pixels[start..start + 4].try_into().expect("a pixel")
}

fn red_scan() -> Vec<u8> {
    let (width, height) = dimensions(SIZE);
    RED.repeat((width * height) as usize)
}

/// A half shown alone is Vellum's frame around the art of the scan.
#[test]
fn a_half_alone_keeps_the_scans_art_and_none_of_its_words() {
    let whole = face();
    let half = face().with_half(true);
    assert_ne!(whole.key, half.key, "each is a picture of its own");
    let pixels = inset_over(red_scan(), &half, SIZE);
    assert_eq!(at(&pixels, (0.5, 0.3)), RED);
    let drawn = frame(&half, SIZE);
    for outside in [(0.2, 0.07), (0.3, 0.8)] {
        assert_eq!(at(&pixels, outside), at(&drawn, outside));
    }
    assert_eq!(inset_over(red_scan(), &whole, SIZE), red_scan());
}

/// On the stack the scan keeps the spell's box as printed and dims the creature's beside it.
#[test]
fn a_cast_inset_dims_the_permanents_half_of_the_scan() {
    let cast = face().with_adventure(Some(AdventureFace {
        name: "Skimming Strike".to_owned(),
        colors: vec!["U".to_owned()],
        text: FaceText::default(),
        active: AdventureBox::Adventure,
    }));
    assert_ne!(cast.key, face().key, "the dimmed scan is another picture");
    let pixels = inset_over(red_scan(), &cast, SIZE);
    assert_eq!(at(&pixels, (0.3, 0.8)), RED);
    assert!(at(&pixels, (0.7, 0.8))[0] < 150);
    assert_eq!(at(&pixels, (0.5, 0.3)), RED);
}

/// The replay tree lists the same name for a permanent spell and the card in hand. Only
/// the pixels tell whether each player can see which half was cast, with or without a scan.
#[test]
fn adventure_spells_keep_both_boxes_and_dim_opposite_sides_at_both_sizes() {
    let picture = |active| {
        MatchFace::from_image(
            "",
            "Brazen Borrower".to_owned(),
            vec!["U".to_owned()],
            FaceText {
                type_line: "Creature — Faerie Rogue".to_owned(),
                ..FaceText::default()
            },
            None,
            None,
        )
        .with_fallback("english")
        .with_adventure(Some(AdventureFace {
            name: "Petty Theft".to_owned(),
            colors: vec!["U".to_owned()],
            text: FaceText {
                type_line: "Instant — Adventure".to_owned(),
                rules: Some(
                    "Return target nonland permanent an opponent controls to its owner's hand."
                        .to_owned(),
                ),
                ..FaceText::default()
            },
            active,
        }))
    };
    let hand = picture(AdventureBox::Permanent);
    let permanent = picture(AdventureBox::PermanentSpell);
    let adventure = picture(AdventureBox::Adventure);
    for other in [&hand, &adventure] {
        assert_ne!(permanent.key, other.key);
        assert_ne!(permanent.fallback, other.fallback);
    }
    for size in [FaceSize::Board, FaceSize::Full] {
        let (width, height) = dimensions(size);
        let scan = RED.repeat((width * height) as usize);
        assert_eq!(inset_over(scan.clone(), &hand, size), scan);
        for scanned in [false, true] {
            let render = |card| {
                if scanned {
                    inset_over(scan.clone(), card, size)
                } else {
                    frame(card, size)
                }
            };
            let main = render(&permanent);
            let inset = render(&adventure);
            // Sample a strip through the middle of each rules box, away from the frame.
            let brightness = |pixels: &[u8], x: u32| {
                let y = height * 4 / 5;
                let start = ((y * width + x) * 4) as usize;
                pixels[start..start + (width / 8 * 4) as usize]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|rgba| u32::from(rgba[0]))
                    .sum::<u32>()
                    / (width / 8)
            };
            let left = width / 4;
            let right = width * 3 / 4;
            assert!(brightness(&main, left) + 30 < brightness(&inset, left));
            assert!(brightness(&inset, right) + 30 < brightness(&main, right));
        }
    }
}

/// A face-down card is Vellum's frame around the middle of the card back, and the faces of a card
/// with ward and one without are pictures of their own.
#[test]
fn a_face_down_card_shows_the_card_backs_art_in_its_frame() {
    let down = |rules: Option<&str>| {
        let text = FaceText {
            type_line: "Creature".to_owned(),
            rules: rules.map(str::to_owned),
            ..FaceText::default()
        };
        let image = "https://backs.scryfall.io/large/0/a/0aeebaf5.jpg";
        MatchFace::from_image(image, "Face Down Card".to_owned(), vec![], text, None, None)
            .with_half(true)
    };
    let (ward, plain) = (down(Some("Ward {2}")), down(None));
    assert!(ward.is_face_down() && !face().with_half(true).is_face_down());
    assert_ne!(ward.key, plain.key);
    let pixels = inset_over(red_scan(), &ward, SIZE);
    assert_eq!(at(&pixels, (0.5, 0.3)), RED);
    assert_eq!(
        at(&pixels, (0.3, 0.07)),
        at(&frame(&ward, SIZE), (0.3, 0.07))
    );
}
