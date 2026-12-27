// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindmelter {1}{U}{B}
//! Creature — Eldrazi Drone, 2/2
//!
//! Devoid (This card has no color.)
//! This creature can't be blocked.
//! {3}{C}: Target opponent exiles a card from their hand. Activate only as a sorcery. ({C}
//! represents colorless mana.)
// End of the generated card header.
// Provisional (unread 52228559412d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindmelter
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{3}{C}")))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose(
                    target_player(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
            ])),
    ])
    .card();
