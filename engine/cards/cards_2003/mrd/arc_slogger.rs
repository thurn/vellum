// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc-Slogger {3}{R}{R}
//! Creature — Beast, 4/5
//!
//! {R}, Exile the top ten cards of your library: This creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcSlogger
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::ExileTop(10)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Ten of the twelve cards are exiled, none of them milled, for 2 damage.
        Scenario::new("Arc-Slogger exiles ten cards of its controller's library to deal 2 damage")
            .battlefield(P0, &[Card::ArcSlogger, Card::Mountain])
            .library(P0, &[Card::Island; 12])
            .actions(&[
                ME.activates(Card::ArcSlogger, 0),
                ME.targets_player(THEM),
                ME.has_cards(Zone::Library, 2),
                ME.has_cards(Zone::Exile, 10),
                Resolve,
                THEM.life(18),
                ME.life(20),
            ]),
        Scenario::new("Arc-Slogger deals its 2 damage to a creature")
            .battlefield(P0, &[Card::ArcSlogger, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island; 10])
            .actions(&[
                ME.activates(Card::ArcSlogger, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        // A cost can't be paid in part (see CR 118.3).
        Scenario::new("Arc-Slogger's ability needs ten cards in the library")
            .battlefield(P0, &[Card::ArcSlogger, Card::Mountain])
            .library(P0, &[Card::Island; 9])
            // A land to play, so that the player is given priority.
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(Card::ArcSlogger, false)]),
    ];
}
