// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Carah, the Bold {3}{R}{R}
//! Legendary Creature — Human Knight, 3/3
//!
//! Whenever Syr Carah or an instant or sorcery spell you control deals damage to a player, exile
//! the top card of your library. You may play that card this turn.
//! {T}: Syr Carah deals 1 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SyrCarahTheBold
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::ThisOr(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Stack),
                ]),
                Filter::All(&[
                    Filter::Types(Types::SORCERY),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Stack),
                ]),
            ])),
            Dealing::Any,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARAH: &str = Card::SyrCarahTheBold;
    const THUNDER: &str = Card::ResoundingThunder;
    const LANDS: &[&str] = &[
        CARAH,
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Syr Carah triggers on damage from your instant spell")
            .interaction(&[THUNDER])
            .battlefield(P0, &[CARAH, Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[THUNDER])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(THUNDER),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                Resolve,
                ME.has_cards(Zone::Exile, 1),
            ]),
        Scenario::new("Syr Carah ignores damage from a cycled instant card, which is no spell")
            .interaction(&[THUNDER])
            .battlefield(P0, LANDS)
            .hand(P0, &[THUNDER])
            .library(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(THUNDER, 1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
                Resolve,
                ME.has_cards(Zone::Exile, 0),
            ]),
    ];
}
