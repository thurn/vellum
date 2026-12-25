// Generated from the card store by `just card header`: notes go below the end marker.
//! March of Burgeoning Life {X}{G}
//! Instant
//!
//! As an additional cost to cast this spell, you may exile any number of green cards from your
//! hand. This spell costs {2} less to cast for each card exiled this way.
//! Choose target creature with mana value less than X. Search your library for a creature card with
//! the same name as that creature, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfBurgeoningLife
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(Stat::ManaValue, Comparison::LessThan, StatValue::X),
            ]),
        ))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::SameNameAs(&target()),
            ]),
            Found::OntoBattlefieldTapped,
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .casting(&[CastingOption::ReducingExileFromHand {
        filter: Filter::Colors(Colors::GREEN),
        less: 2,
    }])
    .card();
