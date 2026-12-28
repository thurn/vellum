// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyfire Kirin {2}{R}{R}
//! Legendary Creature — Kirin Spirit, 3/3
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, you may gain control of target creature with that
//! spell's mana value until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyfireKirin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
            ),
        ]),
    ))
    .effect(&may(
        you(),
        &modify(target(), &[Modification::Control], Duration::EndOfTurn),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
