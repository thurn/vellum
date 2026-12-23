//! The gift line of a spell on the stack whose gift was not promised.

use kit_base::atlas::FaceSize;
use vellum_assets::{FaceText, MatchFace, dimensions, frame, mode_over};

/// The darkest channel value in the rules box of `pixels`, in its upper and its lower half.
fn darkest(pixels: &[u8], width: usize) -> [u8; 2] {
    let height = pixels.len() / 4 / width;
    [(0.64, 0.75), (0.78, 0.89)].map(|(top, bottom): (f32, f32)| {
        let rows = (top * height as f32) as usize..(bottom * height as f32) as usize;
        rows.flat_map(|y| (width / 8..width * 7 / 8).map(move |x| (y * width + x) * 4))
            .map(|at| pixels[at..at + 3].iter().copied().max().unwrap_or(0))
            .min()
            .unwrap_or(0)
    })
}

/// Arena dims "Gift a Food" with its mana symbols and keeps the rest of the text dark (`yL8aHeztXdY 20:17.0`), over a
/// scan and on Vellum's own frame.
#[test]
fn the_line_of_a_gift_that_was_not_promised_is_dimmed() {
    let size = FaceSize::Full;
    let gift =
        "Gift a Food {2} {T} and as many more words as it takes to fill three lines of this box";
    let rest =
        "Destroy target creature. If the gift was not promised, you lose two life and so on.";
    let text = FaceText {
        rules: Some(format!("{gift}\n{rest}")),
        type_line: "Instant".to_owned(),
        ..FaceText::default()
    };
    let name = "Nocturnal Hunger".to_owned();
    let face = MatchFace::from_image("", name, Vec::new(), text, None, None)
        .with_mode(Some(rest.to_owned()));
    let (width, height) = dimensions(size);
    let scan = vec![255; (width * height * 4) as usize];
    for pixels in [mode_over(scan, &face, size), frame(&face, size)] {
        let [dimmed, dark] = darkest(&pixels, width as usize);
        assert!(dark < 100, "the rest of the text is dark: {dark}");
        assert!(
            dimmed > dark + 40,
            "the gift line is dimmed: {dimmed}, {dark}"
        );
    }
}
