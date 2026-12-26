//! What may be asked of [`Objects::Those`] after they have moved.

use super::*;
use crate::effect::LibraryPosition;
use crate::effect::build::{
    destroy, look_at, put_into_library, return_to_hand, sacrifice, sequence, those, top_of_library,
};

#[test]
fn looked_at_cards_need_a_preceding_look() {
    const BOTTOM: Effect = put_into_library(Objects::LookedAt, LibraryPosition::BottomRandom);
    const WITHOUT_LOOK: &[Ability] = &[Ability::spell().effect(&BOTTOM)];
    const WITH_LOOK: &[Ability] = &[Ability::spell().effect(&sequence(&[
        look_at(you(), top_of_library(&Players::You, 1)),
        BOTTOM,
    ]))];
    assert_eq!(checked(WITHOUT_LOOK), Err(Malformed::LookedAt));
    assert_eq!(checked(WITH_LOOK), Ok(()));
}

/// A card in a hand or a graveyard is never tapped or attacking, so asking it of what has left
/// the battlefield is always false (CR 400.7).
#[test]
fn a_status_of_those_that_left_the_battlefield_is_refused() {
    const fn spell(effect: &'static Effect) -> [Ability; 1] {
        [Ability::spell().targeting(&[A_CREATURE]).effect(effect)]
    }
    const DRAW_IF_TAPPED: Effect = if_then(Condition::Is(those(), Filter::Tapped), &draw(you(), 1));
    const RETURNED: &[Ability] = &spell(&sequence(&[return_to_hand(target()), DRAW_IF_TAPPED]));
    const DESTROYED: &[Ability] = &spell(&sequence(&[destroy(target()), DRAW_IF_TAPPED]));
    const SACRIFICED: &[Ability] = &spell(&sequence(&[sacrifice(target()), DRAW_IF_TAPPED]));
    const NOT_ATTACKING: &[Ability] = &spell(&sequence(&[
        destroy(target()),
        if_then(
            Condition::Is(those(), Filter::Not(&Filter::Attacking)),
            &draw(you(), 1),
        ),
    ]));
    // A permanent that has not left keeps its status.
    const TAPPED_FIRST: &[Ability] = &spell(&sequence(&[Effect::Tap(target()), DRAW_IF_TAPPED]));
    for refused in [RETURNED, DESTROYED, SACRIFICED, NOT_ATTACKING] {
        assert_eq!(checked(refused), Err(Malformed::LastKnown));
    }
    assert_eq!(checked(TAPPED_FIRST), Ok(()));
}
