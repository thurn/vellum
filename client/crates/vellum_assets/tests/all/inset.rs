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
