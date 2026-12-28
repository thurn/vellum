// Generated from the card store by `just card header`: notes go below the end marker.
//! Throat Slitter {4}{B}
//! Creature — Rat Ninja, 2/2
//!
//! Ninjutsu {2}{B} ({2}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, destroy target nonblack creature that
//! player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroatSlitter
    .abilities(&[
        Ability::ninjutsu(mana("{2}{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Colors(Colors::BLACK)),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&destroy(target())),
    ])
    .card();
