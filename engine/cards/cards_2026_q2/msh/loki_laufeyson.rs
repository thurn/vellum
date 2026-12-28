// Generated from the card store by `just card header`: notes go below the end marker.
//! Loki Laufeyson {1}{R}
//! Legendary Creature — God Sorcerer Villain, 2/1
//!
//! {1}, {T}: When you next cast an instant or sorcery spell with mana value less than or equal to
//! Loki's power this turn, copy that spell. You may choose new targets for the copy.
//! Power-up — {4}{R}: Put two +1/+1 counters on Loki. (Activate each power-up ability only once.
//! Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An instant or sorcery spell with mana value less than or equal to Loki's power". Loki's
/// power is read as the spell is cast (see CR 603.2).
const WITHIN_LOKIS_POWER: Filter = Filter::All(&[
    instant_or_sorcery(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Power(this())),
    ),
]);

pub static CARD: CardDef = Printed::LokiLaufeyson
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&delay(2)),
        Ability::activated(Cost::mana(mana("{4}{R}")))
            .power_up()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
        Ability::triggered(
            &const { Trigger::casts(Players::You, WITHIN_LOKIS_POWER).next_this_turn() },
        )
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[
        Wording::of(0).short_name().says_that_spell(),
        Wording::of(1).short_name(),
        Wording::of(2).says_that_spell(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOKI: &str = Card::LokiLaufeyson;

    const fn loki(title: &'static str) -> Scenario {
        Scenario::new(title)
            .interaction(&[Card::OpenFire])
            .battlefield(
                P0,
                &[
                    LOKI,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::OpenFire])
    }

    pub const SCENARIOS: &[Scenario] = &[
        loki("a spell with mana value above Loki's power is not copied").actions(&[
            ME.activates(LOKI, 0),
            Resolve,
            ME.casts(Card::OpenFire),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
        // Loki's power is 2 as the ability resolves and 4 as the spell is cast.
        loki("Loki's power is read as the spell is cast").actions(&[
            ME.activates(LOKI, 0),
            Resolve,
            ME.activates(LOKI, 1),
            Resolve,
            ME.casts(Card::OpenFire),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
        // Loki is sacrificed with power 4, so its last known power still covers mana value 3.
        Scenario::new("Loki's last known power is read once it has left")
            .interaction(&[Card::OpenFire, Card::VisceraSeer])
            .battlefield(
                P0,
                &[
                    LOKI,
                    Card::VisceraSeer,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::OpenFire])
            .actions(&[
                ME.activates(LOKI, 0),
                Resolve,
                ME.activates(LOKI, 1),
                Resolve,
                ME.activates(Card::VisceraSeer, 0),
                ME.picks(LOKI),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, LOKI, 1),
                ME.casts(Card::OpenFire),
                ME.targets_player(THEM),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
            ]),
    ];
}
