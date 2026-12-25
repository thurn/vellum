// Generated from the card store by `just card header`: notes go below the end marker.
//! The Stasis Coffin {3}
//! Legendary Artifact
//!
//! {2}, {T}, Exile The Stasis Coffin: You gain protection from everything until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheStasisCoffin
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::EXILE])).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Player(PlayerRules::PROTECTION_FROM_EVERYTHING),
                    when: When::AsUsual,
                },
                Duration::UntilYourNextTurn,
            ),
        ),
    ])
    .card();
