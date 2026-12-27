// Generated from the card store by `just card header`: notes go below the end marker.
//! Venarian Glimmer {X}{U}
//! Instant
//!
//! Target player reveals their hand. You choose a nonland card with mana value X or less from it.
//! That player discards that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenarianGlimmer
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::All(&[nonland(), mana_value_at_most_x()]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
