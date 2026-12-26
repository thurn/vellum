// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Surveillance {4}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, any number of target players other than that
//! player each draw cards equal to the number of Curses attached to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CURSES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Curse),
    Filter::AttachedToPlayer(&Players::ThatPlayer),
]));

pub static CARD: CardDef = Printed::CurseOfSurveillance
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted))
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Player,
                Filter::Whose(&Players::EachOther(&Players::ThatPlayer)),
            ))
            .effect(&Effect::Draw {
                player: target_player(),
                count: Amount::Count(&THEIR_CURSES),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfSurveillance;
    const OTHER: &str = Card::CurseOfShakenFaith;
    const LANDS: &[&str] = &[
        Card::Mountain,
        Card::Mountain,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // It counts the Curses on the enchanted player, not those on whoever draws.
        Scenario::new("Curse of Surveillance draws its controller a card for each Curse on them")
            .interaction(&[OTHER])
            .battlefield(P0, LANDS)
            .hand(P0, &[CURSE, OTHER])
            .library(P0, &[Card::Forest; 4])
            .actions(&[
                ME.casts(OTHER),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(1, TurnStep::End),
                ME.passes(),
                // The only legal target is chosen without a question.
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 2),
            ]),
        // "That player" stays the player whose upkeep it is, whom the other Curse still enchants.
        Scenario::new("Curse of Surveillance destroyed in response counts the Curses left")
            .interaction(&[OTHER, Card::Disenchant])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P0, &[CURSE, OTHER])
            .hand(P1, &[Card::Disenchant])
            .library(P0, &[Card::Forest; 4])
            .actions(&[
                ME.casts(OTHER),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(1, TurnStep::End),
                ME.passes(),
                THEM.passes(),
                // The only legal target is chosen without a question.
                ME.target_count(1),
                THEM.casts(Card::Disenchant),
                THEM.targets(CURSE),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, CURSE, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
