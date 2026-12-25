// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle of Bones {2}{R}{R}
//! Creature — Minotaur Shaman, 3/1
//!
//! Haste
//! Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, you may cast an instant or sorcery spell from
//! your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OracleOfBones
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::tribute(2),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .effect(&may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &CastTerms::FREE.spells(&Filter::AnyOf(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Types(Types::SORCERY),
                ])),
            )),
    ])
    .card();
