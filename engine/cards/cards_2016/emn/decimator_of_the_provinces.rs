// Generated from the card store by `just card header`: notes go below the end marker.
//! Decimator of the Provinces {10}
//! Creature — Eldrazi Boar, 7/7
//!
//! Emerge {6}{G}{G}{G} (You may cast this spell by sacrificing a creature and paying the emerge
//! cost reduced by that creature's mana value.)
//! When you cast this spell, creatures you control get +2/+2 and gain trample until end of turn.
//! Trample, haste
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecimatorOfTheProvinces
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::emerge(
        mana("{6}{G}{G}{G}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
