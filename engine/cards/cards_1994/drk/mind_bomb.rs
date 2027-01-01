// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Bomb {U}
//! Sorcery
//!
//! Each player may discard up to three cards. Mind Bomb deals damage to each player equal to 3
//! minus the number of cards they discarded this way.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindBomb
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_up_to(each_player(), 3),
        Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_player()),
                Amount::Difference(
                    &Amount::Fixed(3),
                    &Amount::DiscardedThisWayBy(Players::ThatPlayer),
                ),
            )],
        }),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each card a player discards takes one from their damage")
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[Card::MindBomb, Card::Plains, Card::Plains])
            .hand(
                P1,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                ME.casts(Card::MindBomb),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.done_picking(),
                THEM.picks_up_to(Card::Plains),
                THEM.picks_up_to(Card::Plains),
                THEM.picks_up_to(Card::Plains),
                ME.life(18),
                THEM.life(20),
                THEM.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("A player who discards nothing takes 3 damage")
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[Card::MindBomb, Card::Plains])
            .hand(P1, &[Card::Plains])
            .actions(&[
                ME.casts(Card::MindBomb),
                Resolve,
                ME.done_picking(),
                THEM.done_picking(),
                ME.life(17),
                THEM.life(17),
                THEM.has_cards(Zone::Hand, 1),
            ]),
    ];
}
