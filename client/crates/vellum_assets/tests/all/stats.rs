//! The printed power and toughness of a creature card that is not a creature now.

use kit_base::atlas::FaceSize;
use vellum_assets::{FaceText, MatchFace, dimensions, frame, stats_over};

const SIZES: [FaceSize; 2] = [FaceSize::Board, FaceSize::Full];

/// A 2/2 whose type line now reads `now` and whose scan prints `printed`.
fn face(now: &str, printed: Option<&str>) -> MatchFace {
    MatchFace::from_image(
        "https://cards.scryfall.io/large/front/a/b/ab000000-0000-0000-0000-000000000001.jpg",
        "Hydro-Man, Fluid Felon".to_owned(),
        vec!["U".to_owned()],
        FaceText {
            type_line: now.to_owned(),
            power: Some("2".to_owned()),
            toughness: Some("2".to_owned()),
            ..FaceText::default()
        },
        None,
        None,
    )
    .with_printed_type_line(printed.map(str::to_owned))
}

const LAND: &str = "Legendary Land";
const CREATURE: &str = "Legendary Creature \u{2014} Elemental Villain";

#[test]
fn a_creature_card_that_is_a_land_shows_no_printed_stats_on_its_scan() {
    const PAPER: [u8; 4] = [0xd0, 0xe0, 0xf0, 0xff];
    const RIM: [u8; 4] = [0x10, 0x60, 0xc0, 0xff];
    const BOX: [u8; 4] = [0xff, 0x00, 0xff, 0xff];
    const FOOT: [u8; 4] = [0x10, 0x0e, 0x0c, 0xff];
    const COPYRIGHT: [u8; 4] = [0xe0, 0xe0, 0xe0, 0xff];
    for size in SIZES {
        let (width, height) = dimensions(size);
        // A pale card with a rim down both sides, a black foot whose copyright line fills most of
        // the width beside the box, and the box where a scan prints it.
        let picture = |stats: bool| -> Vec<u8> {
            (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .flat_map(|(x, y)| {
                    let across = (x as f32 + 0.5) / width as f32;
                    let down = (y as f32 + 0.5) / height as f32;
                    let boxed = (0.777..0.944).contains(&across) && (0.887..0.946).contains(&down);
                    if stats && boxed {
                        BOX
                    } else if down >= 0.925 {
                        if (0.935..0.946).contains(&down) && (0.6..0.72).contains(&across) {
                            COPYRIGHT
                        } else {
                            FOOT
                        }
                    } else if (0.07..0.93).contains(&across) {
                        PAPER
                    } else {
                        RIM
                    }
                })
                .collect()
        };
        let scan = picture(true);
        assert_eq!(
            stats_over(scan.clone(), &face(LAND, Some(CREATURE)), size),
            picture(false),
            "{size:?}: the frame continues where the box was"
        );
        for (now, printed) in [
            (CREATURE, None),
            ("Legendary Creature \u{2014} Bird", Some(CREATURE)),
            ("Artifact \u{2014} Vehicle", None),
            (
                "Legendary Artifact \u{2014} Vehicle",
                Some("Artifact \u{2014} Vehicle"),
            ),
        ] {
            assert_eq!(
                stats_over(scan.clone(), &face(now, printed), size),
                scan,
                "{size:?}: {now} keeps its printed stats"
            );
        }
    }
}

#[test]
fn a_creature_card_that_is_a_land_has_no_plaque_on_its_drawn_frame() {
    for size in SIZES {
        let mut without = face(LAND, Some(CREATURE));
        let shown = frame(&without, size);
        without.text.power = None;
        without.text.toughness = None;
        assert!(shown == frame(&without, size), "{size:?}");
        assert!(shown != frame(&face(LAND, None), size), "{size:?}");
    }
}

/// The compressed cache may hold the picture an older version made of the same type line, with
/// the stats on it.
#[test]
fn a_picture_without_its_stats_has_a_cache_key_of_its_own() {
    let hidden = face(LAND, Some(CREATURE)).key;
    assert_ne!(hidden, face(LAND, Some("Legendary Artifact")).key);
}
