//! The scan of a Room, cut to show one of its halves, and the card drawn without its scan.

use kit_base::atlas::FaceSize;
use vellum_assets::{FaceText, MatchFace, RoomFace, RoomHalf, dimensions, door_over, frame};

const RED: [u8; 4] = [200, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 200, 255];

fn face(room: RoomFace) -> MatchFace {
    let name = "Grand Entryway".to_owned();
    MatchFace::from_image("", name, Vec::new(), FaceText::default(), None, None)
        .with_room(Some(room))
}

/// The color of `pixels` at the point `(x, y)`, in shares of the picture's sides.
fn at(pixels: &[u8], size: FaceSize, (x, y): (f32, f32)) -> [u8; 4] {
    let (width, height) = dimensions(size);
    let (column, row) = ((x * width as f32) as usize, (y * height as f32) as usize);
    let start = (row * width as usize + column) * 4;
    pixels[start..start + 4].try_into().expect("a pixel")
}

/// A scan prints the left half below the right one, each with its top at the scan's left. Cut
/// out, each half is upright.
#[test]
fn each_half_is_cut_from_its_place_on_the_scan_and_turned_upright() {
    let (width, height) = dimensions(FaceSize::Full);
    // The left half red and the right one blue, and a white band down the scan's left side.
    let scan: Vec<u8> = (0..height)
        .flat_map(|row| (0..width).map(move |column| (row, column)))
        .flat_map(
            |(row, column)| match (column < width / 4, row < height / 2 - 20) {
                (true, _) => [255; 4],
                (false, true) => BLUE,
                (false, false) => RED,
            },
        )
        .collect();
    let keys = [false, true].map(|right| {
        let half = face(RoomFace::Half { right });
        for size in [FaceSize::Board, FaceSize::Full] {
            let cut = door_over(&scan, &half, size);
            assert_eq!(at(&cut, size, (0.5, 0.7)), if right { BLUE } else { RED });
            assert_eq!(
                at(&cut, size, (0.5, 0.1)),
                [255; 4],
                "the band is at its top"
            );
        }
        half.key
    });
    assert_ne!(keys[0], keys[1], "each half is a picture of its own");
}

/// Without its scan the whole card is two frames on their side: the left half, here a red card,
/// below the right one, a blue card.
#[test]
fn a_room_without_its_scan_is_drawn_as_two_halves_on_their_side() {
    let half = |name: &str, color: &str| RoomHalf {
        name: name.to_owned(),
        colors: vec![color.to_owned()],
        text: FaceText::default(),
    };
    let whole = RoomFace::Whole(Box::new([half("Left", "R"), half("Right", "U")]));
    for size in [FaceSize::Board, FaceSize::Full] {
        let drawn = frame(&face(whole.clone()), size);
        let warmth = |(from, to): (f32, f32)| -> i32 {
            (0..60 * 60)
                .map(|step| ((step % 60) as f32 / 60.0, (step / 60) as f32 / 60.0))
                .map(|(x, y)| at(&drawn, size, (x, from + (to - from) * y)))
                .map(|[red, _, blue, _]| i32::from(red) - i32::from(blue))
                .sum()
        };
        let (left, right) = (warmth((0.5, 0.92)), warmth((0.04, 0.46)));
        assert!(left > right, "{size:?}: {left} below, {right} above");
    }
}
