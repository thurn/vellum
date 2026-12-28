// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Lighthouse
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Until end of turn, creatures your opponents control lose hexproof and shroud and can't
//! have hexproof or shroud.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneLighthouse
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[
                Modification::LoseKeywords(Keywords::HEXPROOF.union(Keywords::SHROUD)),
                Modification::CantHaveKeywords(Keywords::HEXPROOF.union(Keywords::SHROUD)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
