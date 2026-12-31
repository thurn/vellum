// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Specter {3}{B}
//! Creature — Specter, 2/2
//!
//! Flying
//! {1}{B}{B}, {T}: Target player discards a card unless they put a card from their hand on top of
//! their library. If that player discards a card this way, this creature deals 1 damage to each
//! creature and each player. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                unless(
                    &discard(target_player(), 1),
                    target_player(),
                    Cost::of_parts(&[CostPart::put_on_top(Filter::Any)]),
                ),
                // Nothing is discarded when a card went on top, or the hand was empty.
                if_then(
                    Condition::Is(Objects::Discarded, Filter::Any),
                    &Effect::DealDamage {
                        to: Recipients::Both(
                            each_player(),
                            permanents(Filter::Types(Types::CREATURE)),
                        ),
                        amount: Amount::Fixed(1),
                    },
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a card put on top is not discarded, and no damage is dealt")
            .battlefield(
                P0,
                &[Card::TaintedSpecter, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .hand(P1, &[Card::Island, Card::Forest])
            .actions(&[
                ME.activates(Card::TaintedSpecter, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.yes(),
                THEM.picks(Card::Island),
                THEM.library_top(&[Card::Island]),
                ME.life(20),
                THEM.life(20),
            ]),
        Scenario::new("a player who declines discards, and the damage is dealt")
            .battlefield(
                P0,
                &[Card::TaintedSpecter, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .hand(P1, &[Card::Island, Card::Forest])
            .actions(&[
                ME.activates(Card::TaintedSpecter, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.no(),
                THEM.picks(Card::Forest),
                ME.life(19),
                THEM.life(19),
            ]),
        Scenario::new("an empty hand discards nothing, and no damage is dealt")
            .battlefield(
                P0,
                &[Card::TaintedSpecter, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .hand(P1, &[])
            .actions(&[
                ME.activates(Card::TaintedSpecter, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.life(20),
                THEM.life(20),
            ]),
    ];
}
