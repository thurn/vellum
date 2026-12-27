// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromancer's Swath {2}{R}
//! Enchantment
//!
//! If an instant or sorcery source you control would deal damage to a permanent or player, it deals
//! that much damage plus 2 to that permanent or player instead.
//! At the beginning of each end step, discard your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyromancersSwath
    .abilities(&[
        Ability::replacing(&damage_plus(
            &DamageMatch {
                source: Filter::All(&[
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    Filter::Whose(&Players::You),
                ]),
                to: None,
                combat: None,
            },
            2,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
        ),
    ])
    .card();
