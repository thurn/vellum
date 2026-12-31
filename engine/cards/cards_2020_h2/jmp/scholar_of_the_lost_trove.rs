// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholar of the Lost Trove {5}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying
//! When this creature enters, you may cast target instant, sorcery, or artifact card from your
//! graveyard without paying its mana cost. If an instant or sorcery spell cast this way would be
//! put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

pub static CARD: CardDef = Printed::ScholarOfTheLostTrove
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
                Filter::Types(Types::ARTIFACT),
            ]),
            Filter::Whose(&Players::You),
        ])))
        .effect(&may_cast_on(
            you(),
            target(),
            &const { CastTerms::FREE.exiled_instead_if(&INSTANT_OR_SORCERY) },
        ))])
    .card();
