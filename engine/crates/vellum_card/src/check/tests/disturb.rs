//! Disturb, or More Than Meets the Eye, is listed by both faces of a transforming card, with one cost.

use super::*;
use crate::FaceIx;
use crate::definition::Shape;

const NONE: &[CastingOption] = &[];
const TWO: &[CastingOption] = &[CastingOption::Disturb(mana("{1}{W}"))];
const THREE: &[CastingOption] = &[CastingOption::Disturb(mana("{2}{W}"))];
const HYBRID: &[CastingOption] = &[CastingOption::Disturb(mana("{1}{W/U}"))];
const OTHER_HYBRID: &[CastingOption] = &[CastingOption::Disturb(mana("{1}{W/B}"))];

/// What the check says of a transforming card whose faces list `front` and `back`.
fn transforming(front: &'static [CastingOption], back: &'static [CastingOption]) -> Checked {
    let face = |casting, ix| {
        Face::EMPTY
            .types(Types::CREATURE)
            .casting(casting)
            .for_shape(Shape::Transforming, ix)
    };
    CardDef {
        name: "Test",
        shape: Shape::Transforming,
        faces: Box::leak(Box::new([
            face(front, FaceIx::FRONT),
            face(back, FaceIx::BACK),
        ])),
        tokens: &[],
    }
    .check()
}

#[test]
fn both_faces_of_a_card_with_disturb_list_the_same_cost() {
    assert_eq!(transforming(NONE, NONE), Ok(()));
    assert_eq!(transforming(TWO, TWO), Ok(()));
    assert_eq!(transforming(HYBRID, HYBRID), Ok(()));
    for (front, back) in [
        (TWO, NONE),
        (NONE, TWO),
        (TWO, THREE),
        (HYBRID, OTHER_HYBRID),
    ] {
        assert_eq!(transforming(front, back), Err(Malformed::Disturb));
    }
}

#[test]
fn a_card_with_no_back_face_has_no_disturb() {
    let card = CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: Box::leak(Box::new([Face::EMPTY.casting(TWO)])),
        tokens: &[],
    };
    assert_eq!(card.check(), Err(Malformed::Disturb));
}

#[test]
fn both_faces_of_a_card_with_more_than_meets_the_eye_list_the_same_cost() {
    const W: &[CastingOption] = &[CastingOption::MoreThanMeetsTheEye(mana("{W}"))];
    const U: &[CastingOption] = &[CastingOption::MoreThanMeetsTheEye(mana("{U}"))];
    assert_eq!(transforming(W, W), Ok(()));
    for (front, back) in [(W, NONE), (NONE, W), (W, U)] {
        assert_eq!(
            transforming(front, back),
            Err(Malformed::MoreThanMeetsTheEye)
        );
    }
}
