// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichneumon Druid {1}{G}{G}
//! Creature — Human Druid, 1/1
//!
//! Whenever an opponent casts an instant spell other than the first instant spell that player casts
//! each turn, this creature deals 4 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchneumonDruid
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(Players::EachOpponent, Filter::Types(Types::INSTANT))
                .numbered(CastNumber::ByCasterMatchingAtLeast(2))
        },
    )
    .effect(&deal_damage_to(that_player(), 4))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRUID: &str = Card::IchneumonDruid;
    const RITUAL: &str = Card::DarkRitual;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each opponent's instants after their first cost them 4, counted apart")
            .interaction(&[RITUAL])
            .seats(3)
            .battlefield(P0, &[DRUID])
            .battlefield(P1, &[Card::Swamp; 2])
            .battlefield(P2, &[Card::Swamp; 2])
            .hand(P1, &[RITUAL; 2])
            .hand(P2, &[RITUAL; 2])
            .actions(&[
                THEM.casts(RITUAL),
                stack(1),
                Resolve,
                ME.passes(),
                THEM.passes(),
                Player(P2).casts(RITUAL),
                stack(1),
                Resolve,
                THEM.life(20),
                Player(P2).life(20),
                ME.passes(),
                THEM.casts(RITUAL),
                stack(2),
                Resolve,
                THEM.life(16),
                Player(P2).life(20),
                Resolve,
                ME.passes(),
                Player(P2).casts(RITUAL),
                Player(P2).life(16),
                THEM.life(16),
            ]),
        Scenario::new("An instant cast before the Druid came counts")
            .interaction(&[RITUAL])
            .battlefield(P0, &[Card::Forest; 3])
            .battlefield(P1, &[Card::Swamp; 2])
            .hand(P0, &[DRUID])
            .hand(P1, &[RITUAL; 2])
            .actions(&[
                ME.passes(),
                THEM.casts(RITUAL),
                Resolve,
                ME.casts(DRUID),
                Resolve,
                ME.passes(),
                THEM.casts(RITUAL),
                THEM.life(16),
            ]),
        Scenario::new("A countered instant counts, and its caster's own instants never do")
            .interaction(&[RITUAL])
            .battlefield(
                P0,
                &[DRUID, Card::Island, Card::Island, Card::Swamp, Card::Swamp],
            )
            .battlefield(P1, &[Card::Swamp; 2])
            .hand(P0, &[Card::Counterspell, RITUAL, RITUAL])
            .hand(P1, &[RITUAL; 2])
            .actions(&[
                ME.casts(RITUAL),
                Resolve,
                ME.casts(RITUAL),
                Resolve,
                ME.life(20),
                ME.passes(),
                THEM.casts(RITUAL),
                THEM.passes(),
                ME.casts(Card::Counterspell),
                Resolve,
                ME.passes(),
                THEM.casts(RITUAL),
                THEM.life(16),
            ]),
    ];
}
