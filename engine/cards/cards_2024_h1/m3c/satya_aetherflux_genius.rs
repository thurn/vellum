// Generated from the card store by `just card header`: notes go below the end marker.
//! Satya, Aetherflux Genius {1}{U}{R}{W}
//! Legendary Creature — Human Artificer, 3/5
//!
//! Menace, haste
//! Whenever Satya attacks, create a tapped and attacking token that's a copy of up to one other
//! target nontoken creature you control. You get {E}{E} (two energy counters). At the beginning of
//! the next end step, sacrifice that token unless you pay an amount of {E} equal to its mana value.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKING: Arrival = Arrival::attacking(Players::EachOpponent);

pub static CARD: CardDef = Printed::SatyaAetherfluxGenius
    .keywords(Keywords::HASTE.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Not(&Filter::Token),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[
                create_copies_arriving(you(), target(), Amount::Fixed(1), None, &ATTACKING),
                add_player_counters(you(), CounterKind::Energy, 2),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &unless(
                &sacrifice(carried_objects_you_control()),
                you(),
                Cost::part(&CostPart::PayCountersFor(
                    CounterKind::Energy,
                    &Amount::ManaValue(carried_object()),
                )),
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Token))])])
    .card();
