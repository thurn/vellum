// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Vengeance {B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player casts a spell, put a spite counter on this Aura.
//! When enchanted player loses the game, you gain X life and draw X cards, where X is the number of
//! spite counters on this Aura.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPITE: Amount = Amount::Counters(Objects::This, CounterKind::Spite);

pub static CARD: CardDef =
    Printed::CurseOfVengeance
        .abilities(&[
            Ability::spell().target(&TargetSpec::player()),
            Ability::triggered(&Trigger::casts(Players::Enchanted, Filter::Any))
                .effect(&add_counters(this(), CounterKind::Spite, 1)),
            Ability::triggered(&Trigger::player_loses(Players::Enchanted)).effect(&sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: SPITE,
                },
                Effect::Draw {
                    player: you(),
                    count: SPITE,
                },
            ])),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfVengeance;
    const BOLT: &str = Card::LightningBolt;
    const THIRD: Player = Player(P2);

    const POD: Scenario = Scenario::setup()
        .seats(3)
        .life(P1, 3)
        .battlefield(P0, &[Card::Swamp, Card::Mountain])
        .battlefield(P1, &[Card::Mountain])
        .hand(P0, &[CURSE, BOLT])
        .hand(P1, &[BOLT])
        .library(P0, &[Card::Swamp; 3]);
    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("The counters last known on it are gained and drawn once the player has lost")
            .interaction(&[BOLT])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(THIRD),
                Resolve,
                ME.counters(CURSE, CounterKind::Spite, 1),
                Resolve,
                THIRD.life(17),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Graveyard, CURSE, 1),
                Resolve,
                ME.life(21),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
        POD.titled("Another player losing does nothing")
            .interaction(&[BOLT])
            .life(P2, 3)
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THIRD),
                Resolve,
                stack(0),
                ME.controls(CURSE, 1),
                ME.life(20),
            ]),
    ];
}
