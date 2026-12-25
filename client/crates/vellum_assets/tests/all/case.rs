//! The "Solved" section of a Case that is not solved.

use kit_base::atlas::FaceSize;
use vellum_assets::{FaceText, MatchFace, dimensions, mode_over};

fn case() -> MatchFace {
    let held = "When this Case enters, draw a card.\nTo solve \u{2014} You have no cards in hand.";
    let text = FaceText {
        rules: Some(format!(
            "{held}\nSolved \u{2014} You have no maximum hand size."
        )),
        type_line: "Enchantment \u{2014} Case".to_owned(),
        ..FaceText::default()
    };
    MatchFace::from_image("", "Case".to_owned(), Vec::new(), text, None, None)
        .with_mode(Some(held.to_owned()))
}

/// A white scan with black art at its left and, at its right, lines of print from each of
/// `sections`' tops to its bottom, in shares of the card's height.
fn scan(sections: &[[f32; 2]], size: FaceSize) -> Vec<u8> {
    let (width, height) = dimensions(size);
    let mut pixels = Vec::new();
    for y in 0..height {
        let down = y as f32 / height as f32;
        let printed = sections
            .iter()
            .any(|[top, bottom]| (*top..*bottom).contains(&down));
        for x in 0..width {
            let across = x as f32 / width as f32;
            let dark = across < 0.5 || printed && (0.55..0.9).contains(&across) && x % 4 == 0;
            let ink = if dark { 0 } else { 255 };
            pixels.extend([ink, ink, ink, 255]);
        }
    }
    pixels
}

/// The darkest value at the right of `pixels` in the row `down` its height.
fn darkest(pixels: &[u8], size: FaceSize, down: f32) -> u8 {
    let (width, height) = dimensions(size);
    let row = (down * height as f32) as u32 * width;
    (width * 55 / 100..width * 9 / 10)
        .map(|x| pixels[((row + x) * 4) as usize])
        .min()
        .unwrap()
}

/// Arena grays the third section and turns it black as the Case is solved, with nothing moved
/// (`VBLoMG5n7uQ` 21:13), so the scan keeps its art and its first two sections to the pixel.
#[test]
fn an_unsolved_case_fades_the_last_section_of_its_scan() {
    for size in [FaceSize::Board, FaceSize::Full] {
        let scan = scan(&[[0.13, 0.3], [0.38, 0.58], [0.65, 0.8]], size);
        let dimmed = mode_over(scan.clone(), &case(), size);
        let (width, height) = dimensions(size);
        let kept = ((0.6 * height as f32) as u32 * width * 4) as usize;
        assert_eq!(dimmed[..kept], scan[..kept]);
        assert_eq!(darkest(&scan, size, 0.7), 0);
        let faded = darkest(&dimmed, size, 0.7);
        assert!((100..220).contains(&faded), "{faded}");
        let art = ((0.7 * height as f32) as u32 * width * 4) as usize;
        assert_eq!(dimmed[art], 0, "the art keeps its color");
    }
}

/// A scan with no sections to tell apart has the text printed again beside its art, the last
/// paragraph dimmed.
#[test]
fn a_case_scan_without_sections_keeps_its_art() {
    let size = FaceSize::Full;
    let scan = scan(&[[0.13, 0.8]], size);
    let dimmed = mode_over(scan.clone(), &case(), size);
    assert_ne!(dimmed, scan);
    let (width, _) = dimensions(size);
    for (row, before) in (dimmed.chunks(width as usize * 4)).zip(scan.chunks(width as usize * 4)) {
        let art = width as usize / 2 * 4;
        assert_eq!(row[..art], before[..art]);
    }
}
