// Generated from the card store by `just card header`: notes go below the end marker.
//! Geistflame Reservoir {2}{R}
//! Artifact
//!
//! Whenever you cast an instant or sorcery spell, put a charge counter on this artifact.
//! {1}{R}, {T}, Remove any number of charge counters from this artifact: It deals that much damage
//! to any target.
//! {1}{R}, {T}: Exile the top card of your library. You may play that card this turn.
// End of the generated card header.
// Provisional (unread 0ff267c75e73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GeistflameReservoir
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Charge),
            ],
        ))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Paid(PaidAmount::CountersPaid),
        }),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP])).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Card))]),
    ])
    .card();
