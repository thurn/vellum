// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion Tactics {4}{G}
//! Enchantment
//!
//! When this enchantment enters, creatures you control get +2/+2 until end of turn.
//! Whenever one or more Allies you control deal combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvasionTactics
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[Filter::Subtype(Subtype::Ally), yours()]),
            Players::EachPlayer,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
