// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporary Insanity {3}{R}
//! Instant
//!
//! Untap target creature with power less than the number of cards in your graveyard and gain
//! control of it until end of turn. That creature gains haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporaryInsanity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::Stat {
                    stat: Stat::Power,
                    cmp: Comparison::LessThan,
                    value: StatValue::Amount(&Amount::Count(&graveyard_of(&Players::You))),
                },
            ]),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
