// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyhunter Strike Force {2}{W}
//! Creature — Cat Knight, 2/2
//!
//! Flying
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! Lieutenant — As long as you control your commander, other creatures you control have melee.
// End of the generated card header.
// Provisional (unread 5c5bf29bd18b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyhunterStrikeForce
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::MELEE,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Commander,
                        Filter::Owned(&Players::You),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::grant(0)],
        })
        .lieutenant(),
    ])
    .grants(&[Ability::MELEE])
    .card();
