// Generated from the card store by `just card header`: notes go below the end marker.
//! Reversal of Fortune {4}{R}{R}
//! Sorcery
//!
//! Target opponent reveals their hand. You may copy an instant or sorcery card in it. If you do,
//! you may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReversalOfFortune
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            may_cast_copy_free(Players::You, those()),
        ]))])
    .card();
