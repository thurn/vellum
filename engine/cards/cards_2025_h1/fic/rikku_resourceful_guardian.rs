// Generated from the card store by `just card header`: notes go below the end marker.
//! Rikku, Resourceful Guardian {2}{U}
//! Legendary Creature — Human Artificer, 2/3
//!
//! Whenever you put one or more counters on a creature, until end of turn, that creature can't be
//! blocked by creatures your opponents control.
//! Steal — {1}, {T}: Move a counter from target creature an opponent controls onto target creature
//! you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS_PUT_ON_CREATURE: Trigger =
    Trigger::counters_put(None, vellum_card::Subject::A(Filter::Types(Types::CREATURE)))
        .batched()
        .whose(Players::You);

pub static CARD: CardDef = Printed::RikkuResourcefulGuardian
    .abilities(&[
        Ability::triggered(&COUNTERS_PUT_ON_CREATURE).effect(&change_rule(
            &blocked_by(
                Objects::TriggeredOn,
                BlockedBy::Matching(&Filter::Whose(&Players::EachOpponent)),
            ),
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                TargetSpec::permanent(creature_you_control()),
            ])
            .effect(&move_any_counter(target(), nth_target(1))),
    ])
    .flavor_words(&[FlavorWord::new(1, "Steal")])
    .card();

