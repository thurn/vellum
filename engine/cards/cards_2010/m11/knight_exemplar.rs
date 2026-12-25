// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight Exemplar {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Other Knight creatures you control get +1/+1 and have indestructible. (Damage and effects that
//! say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (unread dc4c1ad66ce9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightExemplar
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Knight),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
        ],
    })])
    .card();
