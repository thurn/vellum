//! The interface checks see the ability as one texture. Only its pixels tell us
//! whether the cost has its own badge below the effect.

use kit_base::atlas::{FaceId, FaceSize};
use vellum_assets::{FaceText, MatchFace, Plate, PlateKind, dimensions, frame, plate_over};

fn ability(cost: &str, choice: bool) -> MatchFace {
    MatchFace::from_image(
        "https://cards.scryfall.io/large/front/a/b/ab000000-0000-0000-0000-000000000001.jpg",
        "Walker".to_owned(),
        vec!["U".to_owned()],
        FaceText::default(),
        Some(Plate {
            source: FaceId(1),
            kind: PlateKind::Activated,
            choice,
            scroll: false,
            rules_size: 74,
            rules: format!("{cost}: Draw a card."),
            title: None,
            numeral: None,
        }),
        None,
    )
}

#[test]
fn only_the_badge_changes_when_the_loyalty_cost_changes() {
    for choice in [false, true] {
        assert!(!ability("{0}", choice).key.contains("-loyalty"));
        for size in [FaceSize::Board, FaceSize::Full] {
            let (width, height) = dimensions(size);
            for scan in [false, true] {
                let picture = |cost| {
                    let face = ability(cost, choice);
                    assert!(face.key.contains("-loyalty"));
                    if scan {
                        plate_over(vec![255; (width * height * 4) as usize], &face, size)
                    } else {
                        frame(&face, size)
                    }
                };
                let split = (height * 84 / 100 * width * 4) as usize;
                let first = picture("+1");
                for cost in ["0", "−3", "−X", "−10"] {
                    let other = picture(cost);
                    assert!(
                        first[..split] == other[..split],
                        "{cost} changed the effect"
                    );
                    assert!(first[split..] != other[split..], "{cost} lost its badge");
                }
            }
        }
    }
}
