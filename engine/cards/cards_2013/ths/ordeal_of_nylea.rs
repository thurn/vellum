// Generated from the card store by `just card header`: notes go below the end marker.
//! Ordeal of Nylea {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, put a +1/+1 counter on it. Then if it has three or more
//! +1/+1 counters on it, sacrifice this Aura.
//! When you sacrifice this Aura, search your library for up to two basic land cards, put them onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::OrdealOfNylea
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo)).effect(
            &sequence(&[
                add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::TriggeredOn, CounterKind::PlusOne),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &sacrifice(this()),
                ),
            ]),
        ),
        Ability::triggered(&Trigger::sacrifices(Players::You, Subject::This)).effect(
            &Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Fixed(2),
                found: Found::OntoBattlefieldTapped,
            },
        ),
    ])
    .card();
