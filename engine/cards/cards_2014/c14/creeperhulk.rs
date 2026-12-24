// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeperhulk {3}{G}{G}
//! Creature — Plant Elemental, 5/5
//!
//! Trample
//! {1}{G}: Until end of turn, target creature you control has base power and toughness 5/5 and
//! gains trample.
// End of the generated card header.
// Provisional (unread ea60cee51d1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Creeperhulk
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
