// Generated from the card store by `just card header`: notes go below the end marker.
//! Pick Your Poison {G}
//! Sorcery
//!
//! Choose one —
//! • Each opponent sacrifices an artifact of their choice.
//! • Each opponent sacrifices an enchantment of their choice.
//! • Each opponent sacrifices a creature with flying of their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PickYourPoison
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sacrifice_chosen(each_opponent(), Filter::Types(Types::ARTIFACT), 1),
            &[],
        ),
        Mode::new(
            &sacrifice_chosen(each_opponent(), Filter::Types(Types::ENCHANTMENT), 1),
            &[],
        ),
        Mode::new(
            &sacrifice_chosen(
                each_opponent(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
                1,
            ),
            &[],
        ),
    ]))])
    .card();
