// Generated from the card store by `just card header`: notes go below the end marker.
//! Nicol Bolas, Planeswalker {4}{U}{B}{B}{R}
//! Legendary Planeswalker — Bolas, loyalty 5
//!
//! +3: Destroy target noncreature permanent.
//! −2: Gain control of target creature.
//! −9: Nicol Bolas deals 7 damage to target player or planeswalker. That player or that
//! planeswalker's controller discards seven cards, then sacrifices seven permanents of their
//! choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NicolBolasPlaneswalker
    .abilities(&[
        Ability::activated(Cost::loyalty(3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
        Ability::loyalty(-9)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&sequence(&[
                deal_damage_to_any_target(7),
                // Only one set contains a player, regardless of how much damage was dealt.
                discard(target_player(), 7),
                discard(its_controller(), 7),
                sacrifice_chosen(target_player(), Filter::Any, 7),
                sacrifice_chosen(its_controller(), Filter::Any, 7),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALKER: &str = Card::NicolBolasPlaneswalker;
    const READY: &[Permanent] = &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 9)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The targeted player's losses are limited by their hand and battlefield")
            .permanents(P0, READY)
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[Card::Swamp])
            .actions(&[
                ME.activates(WALKER, 2),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(13),
                THEM.has(Zone::Graveyard, Card::Swamp, 1),
                THEM.has(Zone::Graveyard, Card::Island, 1),
            ]),
        Scenario::new("The targeted planeswalker's controller discards and sacrifices")
            .permanents(P0, READY)
            .battlefield(P1, &[Prop::Planeswalker, Card::Forest])
            .hand(P1, &[Card::Mountain])
            .actions(&[
                ME.activates(WALKER, 2),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.life(20),
                THEM.has(Zone::Graveyard, Card::Mountain, 1),
                THEM.has(Zone::Graveyard, Card::Forest, 1),
                THEM.has(Zone::Graveyard, Prop::Planeswalker, 1),
            ]),
    ];
}
