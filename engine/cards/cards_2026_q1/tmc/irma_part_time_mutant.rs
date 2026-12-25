// Generated from the card store by `just card header`: notes go below the end marker.
//! Irma, Part-Time Mutant {2}{U}
//! Legendary Creature — Human Mutant Shapeshifter, 1/1
//!
//! At the beginning of combat on your turn, Irma becomes a copy of up to one other target creature
//! you control, except her name is Irma, Part-Time Mutant and she has this ability. Then put a
//! +1/+1 counter on her.
// End of the generated card header.
// Provisional (unread 5c16cfe66bba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrmaPartTimeMutant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                become_copy_except(this(), target(), ExceptIx::new(0)),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen]).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
        (4, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Irma, Part-Time Mutant"),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                become_copy_except(this(), target(), ExceptIx::new(0)),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .card();
