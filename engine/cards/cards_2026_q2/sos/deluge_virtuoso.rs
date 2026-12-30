// Generated from the card store by `just card header`: notes go below the end marker.
//! Deluge Virtuoso {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, tap target creature an opponent controls and put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of
//! turn. If five or more mana was spent to cast that spell, this creature gets +2/+2 until end of
//! turn instead.
// End of the generated card header.
// Provisional (unread 983c22cce8f5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DelugeVirtuoso
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&if_else(
            Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(1, "Opus")])
    .card();
