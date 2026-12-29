// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyretic Charge {4}{R}
//! Sorcery
//!
//! Discard your hand, then draw four cards. For each card discarded this way, creatures you control
//! get +1/+0 until end of turn.
//! Plot {3}{R} (You may pay {3}{R} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreticCharge
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 4),
            modify(
                permanents(creature_you_control()),
                &[Modification::plus_pt_by(
                    &Amount::DiscardedThisWayBy(Players::You),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::plot(mana("{3}{R}")),
    ])
    .card();
