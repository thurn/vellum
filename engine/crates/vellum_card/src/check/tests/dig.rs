//! The checks of a look at the top of a library, and of a permission that lasts until its source
//! exiles another card.

use super::*;
use crate::effect::Taken;
use crate::effect::build::change_rule;
use crate::{Amount, SpellCost};

/// A look at another player's library does nothing but exile cards face down, and one or more.
#[test]
fn a_look_at_another_library_only_exiles_face_down() {
    const fn look(take: Taken, rest: LibraryRest) -> Effect {
        Effect::Dig {
            player: you(),
            library: Some(&Players::EachOpponent),
            look: Amount::Fixed(3),
            take,
            top: 0,
            top_optional: false,
            rest,
        }
    }
    const RANDOM: LibraryRest = LibraryRest::Bottom(LibraryOrder::Random);
    const TWO: &[Ability] = &[Ability::spell().effect(&look(Taken::FaceDown(2), RANDOM))];
    const NONE: &[Ability] = &[Ability::spell().effect(&look(Taken::FaceDown(0), RANDOM))];
    const TO_HAND: &[Ability] = &[Ability::spell().effect(&look(taken_into_hand(1), RANDOM))];
    const ON_TOP: &[Ability] =
        &[Ability::spell().effect(&look(Taken::FaceDown(2), LibraryRest::Top))];
    assert_eq!(checked(TWO), Ok(()));
    for refused in [NONE, TO_HAND, ON_TOP] {
        assert_eq!(checked(refused), Err(Malformed::Dig));
    }
}

/// "Until you exile another card with this creature" is a permission's duration alone.
#[test]
fn only_a_permission_lasts_until_another_card_is_exiled() {
    const RULE: &[Ability] = &[Ability::spell().effect(&change_rule(
        &RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(1)),
        Duration::UntilAnotherExiledWithThis,
    ))];
    assert_eq!(checked(RULE), Err(Malformed::UntilAnotherExiled));
}
