// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncivil Unrest {4}{R}
//! Enchantment
//!
//! Nontoken creatures you control have riot. (They enter with your choice of a +1/+1 counter or
//! haste.)
//! If a creature you control with a +1/+1 counter on it would deal damage to a permanent or player,
//! it deals double that damage instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncivilUnrest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Not(&Filter::Token),
                creature(),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::replacing(&damage_times(
            &DamageMatch {
                source: Filter::All(&[
                    creature_you_control(),
                    Filter::WithCounter(Some(CounterKind::PlusOne)),
                ]),
                to: None,
                combat: None,
            },
            2,
        )),
    ])
    .grants(&[Ability::riot()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UNREST: &str = Card::UncivilUnrest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two of them give riot twice, so a creature gets both the counter and haste")
            .hand(P0, &[Prop::Vanilla])
            .battlefield(P0, &[UNREST, UNREST, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.yes(),
                ME.no(),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.attacks_with(Prop::Vanilla),
            ]),
        Scenario::new("creature tokens that enter have no riot")
            .interaction(&[Card::RaiseTheAlarm])
            .hand(P0, &[Card::RaiseTheAlarm])
            .battlefield(P0, &[UNREST, Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                ME.controls("Soldier Token", 2),
                ME.counters("Soldier Token", CounterKind::PlusOne, 0),
                stack(0),
            ]),
        Scenario::new(
            "a token with a +1/+1 counter deals double damage, and a creature without does not",
        )
        .interaction(&[Card::RaiseTheAlarm])
        .graveyard(P0, &[Card::RaiseTheAlarm])
        .battlefield(P0, &[UNREST, Prop::Flier])
        .permanents(
            P0,
            &[Permanent::token("Soldier Token").counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            ME.attacks_with("Soldier Token"),
            ME.attacks_with(Prop::Flier),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(13),
        ]),
    ];
}
