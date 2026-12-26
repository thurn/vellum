// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimana Skitter-Sneak {3}{B}
//! Creature — Human Rogue, 3/4
//!
//! As long as an opponent has eight or more cards in their graveyard, this creature gets +1/+0 and
//! has menace. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 9cc13b0865e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimanaSkitterSneak
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&graveyard_of(&Players::You)),
            ),
            Comparison::AtLeast,
            Amount::Fixed(8),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::MENACE),
        ],
    })])
    .card();
