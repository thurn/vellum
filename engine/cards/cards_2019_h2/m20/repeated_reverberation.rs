// Generated from the card store by `just card header`: notes go below the end marker.
//! Repeated Reverberation {2}{R}{R}
//! Instant
//!
//! When you next cast an instant spell, cast a sorcery spell, or activate a loyalty ability this
//! turn, copy that spell or ability twice. You may choose new targets for the copies.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Activate a loyalty ability", the event joined to the casting of an instant or sorcery.
static LOYALTY: Trigger = Trigger::activates_loyalty(Players::You, Filter::Any).next_this_turn();

pub static CARD: CardDef = Printed::RepeatedReverberation
    .abilities(&[
        Ability::spell().effect(&delay(1)),
        Ability::triggered(
            &Trigger::casts(Players::You, instant_or_sorcery())
                .next_this_turn()
                .also(&LOYALTY),
        )
        .effect(&copy_spell_times(Objects::TriggeredOn, Amount::Fixed(2))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANDRA: &str = Card::ChandraNovicePyromancer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Repeated Reverberation copies the next instant twice, and only that one")
            .interaction(&[Card::LightningBolt])
            .hand(
                P0,
                &[
                    Card::RepeatedReverberation,
                    Card::LightningBolt,
                    Card::LightningBolt,
                ],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::RepeatedReverberation),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                THEM.life(11),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                THEM.life(8),
            ]),
        Scenario::new("Repeated Reverberation copies a loyalty ability twice")
            .interaction(&[CHANDRA])
            .hand(P0, &[Card::RepeatedReverberation])
            .battlefield(
                P0,
                &[
                    CHANDRA,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::RepeatedReverberation),
                Resolve,
                ME.activates(CHANDRA, 2),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                THEM.life(14),
            ]),
    ];
}
