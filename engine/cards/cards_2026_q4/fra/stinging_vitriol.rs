// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Vitriol {B}{R}
//! Sorcery
//!
//! Stinging Vitriol deals 2 damage to target opponent. That player reveals their hand. You choose a
//! nonland card from it. They discard that card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingingVitriol
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            deal_damage_to(target_player(), 2),
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .card();
