//! Draws from the bottom of a library, and a trigger on a creature or its soulbond partner.

use crate::effect::build::{draw, you};
use crate::render::render_ability;
use crate::{Ability, Players, Replacement, Subject, Trigger};

#[test]
fn draws_from_the_bottom_name_whose_library_it_is() {
    static YOURS: Ability = Ability::replacing(&Replacement::draws_from_bottom(Players::You));
    static THEIRS: Ability =
        Ability::replacing(&Replacement::draws_from_bottom(Players::EachOpponent));
    assert_eq!(
        render_ability(&YOURS),
        "You draw cards from the bottom of your library rather than the top."
    );
    assert_eq!(
        render_ability(&THEIRS),
        "An opponent draws cards from the bottom of their library rather than the top."
    );
}

#[test]
fn damage_to_either_of_a_pair_names_both() {
    static ABILITY: Ability =
        Ability::triggered(&Trigger::is_dealt_damage(Subject::THIS_OR_PARTNER, false))
            .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever this permanent or a creature it's paired with is dealt damage, draw a card."
    );
}
