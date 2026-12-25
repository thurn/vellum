// Generated from the card store by `just card header`: notes go below the end marker.
//! Teething Wurmlet {G}
//! Creature — Wurm, 1/1
//!
//! This creature has deathtouch as long as you control three or more artifacts.
//! Whenever an artifact you control enters, you gain 1 life. If this is the first time this ability
//! has resolved this turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 5bc350210029, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TeethingWurmlet
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            gain_life(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(1),
                ),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
    ])
    .card();
