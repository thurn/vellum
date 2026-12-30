// Generated from the card store by `just card header`: notes go below the end marker.
//! Tsabo's Decree {5}{B}
//! Instant
//!
//! Choose a creature type. Target player reveals their hand and discards all creature cards of that
//! type. Then destroy all creatures of that type that player controls. They can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TsabosDecree
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            reveal(hand_of(&target_player())),
            discard_cards(cards_in(
                Zone::Hand,
                &target_player(),
                Filter::CREATURE_OF_THE_CHOSEN_TYPE,
            )),
            destroy_without_regeneration(permanents_controlled_by(
                &target_player(),
                Filter::CREATURE_OF_THE_CHOSEN_TYPE,
            )),
        ]))])
    .card();
