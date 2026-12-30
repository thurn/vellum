// Generated from the card store by `just card header`: notes go below the end marker.
//! Spoils of the Hunt {2}{G}
//! Instant
//!
//! Target creature you control gets +1/+0 until end of turn for each mana from a Treasure that was
//! spent to cast this spell. Then that creature deals damage equal to its power to target creature
//! an opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpoilsOfTheHunt
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Paid(PaidAmount::ManaSpentFrom {
                        objects: Objects::This,
                        from: Subtype::Treasure,
                    }),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
            damage_from(
                nth_target(0),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen]).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
