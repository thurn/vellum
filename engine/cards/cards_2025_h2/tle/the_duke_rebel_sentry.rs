// Generated from the card store by `just card header`: notes go below the end marker.
//! The Duke, Rebel Sentry {W}
//! Legendary Creature — Human Rebel Ally, 0/1
//!
//! The Duke enters with a +1/+1 counter on him.
//! {T}, Remove a counter from The Duke: Put a +1/+1 counter on another target creature you control.
//! It gains hexproof until end of turn. (It can't be the target of spells or abilities your
//! opponents control.)
// End of the generated card header.
// Provisional (unread 046ef5b7c149, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDukeRebelSentry
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::remove_any()]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HEXPROOF)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
