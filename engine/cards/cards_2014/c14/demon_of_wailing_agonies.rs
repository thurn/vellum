// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon of Wailing Agonies {3}{B}{B}
//! Creature — Demon, 4/4
//!
//! Flying
//! Lieutenant — As long as you control your commander, this creature gets +2/+2 and has "Whenever
//! this creature deals combat damage to a player, that player sacrifices a creature of their
//! choice."
// End of the generated card header.
// Provisional (unread cd15b9450a5d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DemonOfWailingAgonies
        .keywords(Keywords::FLYING)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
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
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        })
        .lieutenant()])
        .grants(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
                &sacrifice_chosen(that_player(), Filter::Types(Types::CREATURE), 1),
            ),
        ])
        .card();
