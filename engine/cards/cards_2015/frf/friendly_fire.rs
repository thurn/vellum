// Generated from the card store by `just card header`: notes go below the end marker.
//! Friendly Fire {3}{R}
//! Instant
//!
//! Target creature's controller reveals a card at random from their hand. Friendly Fire deals
//! damage to that creature and that player equal to the revealed card's mana value.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FriendlyFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            choose_at_random(hand_of(&Players::ControllerOf(target()))),
            reveal(those()),
            Effect::DealDamage {
                to: Recipients::Both(Players::ControllerOf(target()), target()),
                amount: Amount::ManaValue(those()),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The creature and its controller take the revealed card's mana value")
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::FriendlyFire])
            .hand(P1, &[Card::FireIce])
            .interaction(&[Card::FireIce])
            .actions(&[
                ME.casts(Card::FriendlyFire),
                Resolve,
                THEM.life(16),
                ME.life(20),
                THEM.has(Zone::Graveyard, BEAR, 1),
                THEM.has(Zone::Hand, Card::FireIce, 1),
            ]),
        Scenario::new("A revealed card with X in its cost counts X as zero")
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::FriendlyFire])
            .hand(P1, &[Card::Braingeyser])
            .interaction(&[Card::Braingeyser])
            .actions(&[ME.casts(Card::FriendlyFire), Resolve, THEM.life(18)]),
        Scenario::new("A revealed land deals no damage")
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::FriendlyFire])
            .hand(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::FriendlyFire),
                Resolve,
                THEM.life(20),
                THEM.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("An empty hand reveals nothing and deals no damage")
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::FriendlyFire])
            .actions(&[
                ME.casts(Card::FriendlyFire),
                Resolve,
                THEM.life(20),
                THEM.controls(BEAR, 1),
            ]),
        Scenario::new("One card of a larger hand is revealed, and the whole hand stays there")
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::FriendlyFire])
            .hand(
                P1,
                &[Card::Braingeyser, Card::Braingeyser, Card::Braingeyser],
            )
            .interaction(&[Card::Braingeyser])
            .actions(&[
                ME.casts(Card::FriendlyFire),
                Resolve,
                THEM.life(18),
                THEM.has(Zone::Hand, Card::Braingeyser, 3),
            ]),
        Scenario::new("The player who controls the creature now reveals and is dealt damage")
            .battlefield(P0, &[Card::Mountain; 7])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::Threaten, Card::FriendlyFire, Card::FireIce])
            .hand(P1, &[Card::Braingeyser])
            .interaction(&[Card::Threaten, Card::FireIce, Card::Braingeyser])
            .actions(&[
                ME.casts(Card::Threaten),
                Resolve,
                ME.casts(Card::FriendlyFire),
                Resolve,
                ME.life(16),
                THEM.life(20),
            ]),
    ];
}
