// Generated from the card store by `just card header`: notes go below the end marker.
//! Show of Confidence {1}{W}
//! Instant
//!
//! When you cast this spell, copy it for each other instant and sorcery spell you've cast this
//! turn. You may choose new targets for the copies.
//! Put a +1/+1 counter on target creature. It gains vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShowOfConfidence
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_times(
                Objects::TriggeredOn,
                Amount::YourInstantsAndSorceriesCastBefore,
            )),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Stop])
            .refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
