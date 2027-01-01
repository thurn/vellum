// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Recording {2}{R}{R}
//! Artifact
//!
//! Whenever you cast an instant or sorcery spell, put a time counter on this artifact. Then if
//! there are seven or more time counters on it, remove those counters and it deals 20 damage to
//! you.
//! {T}: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose
//! new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedRecording
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                add_counters(this(), CounterKind::Time, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Time),
                        Comparison::AtLeast,
                        Amount::Fixed(7),
                    ),
                    &sequence(&[
                        Effect::Counters(CounterEffect::RemoveCounters {
                            objects: Objects::This,
                            kind: Some(CounterKind::Time),
                            count: Amount::Counters(Objects::This, CounterKind::Time),
                            up_to: false,
                        }),
                        deal_damage_to(you(), 20),
                    ]),
                ),
            ],
        )),
        Ability::activated(Cost::TAP).effect(&delay(2)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
