// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstoppable Slasher {2}{B}
//! Creature — Zombie Assassin, 2/3
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, they lose half their life, rounded up.
//! When this creature dies, if it had no counters on it, return it to the battlefield tapped under
//! its owner's control with two stun counters on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HALF_THEIR_LIFE: Effect = Effect::LoseLife {
    player: Players::ThatPlayer,
    amount: Amount::Half {
        of: &Amount::Life(Players::ThatPlayer),
        round_up: true,
    },
};
const RETURN_STUNNED: Effect = put_onto_battlefield(&PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: None,
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::Stun, Amount::Fixed(2))],
    changed: &[],
    attacking_if: None,
    counters_if: None,
});

pub static CARD: CardDef = Printed::UnstoppableSlasher
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&HALF_THEIR_LIFE),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Not(&Condition::Is(
                that_card(),
                with_any_counter(),
            )))
            .effect(&RETURN_STUNNED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLASHER: &str = Card::UnstoppableSlasher;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("dies with no counters and returns tapped with two stun counters")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[SLASHER, Card::Mountain])
                .hand(P0, &[Card::LightningBolt])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets(SLASHER),
                    Resolve,
                    Resolve,
                    ME.controls(SLASHER, 1),
                    ME.counters(SLASHER, CounterKind::Stun, 2),
                ]),
        ];
}
