// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadhorde Arcanist {1}{R}
//! Creature — Zombie Wizard, 1/3
//!
//! Trample
//! Whenever this creature attacks, you may cast target instant or sorcery card with mana value less
//! than or equal to this creature's power from your graveyard without paying its mana cost. If that
//! spell would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadhordeArcanist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
            Filter::Whose(&Players::You),
        ])))
        .effect(&may_cast_on(
            you(),
            target(),
            &const { CastTerms::FREE.exiled_instead() },
        ))])
    .card();
