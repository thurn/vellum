// Generated from the card store by `just card header`: notes go below the end marker.
//! Smuggler's Buggy {4}
//! Artifact — Vehicle, 5/5
//!
//! Hideaway 4 (When this artifact enters, look at the top four cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! Whenever this Vehicle deals combat damage to a player, you may cast the exiled card without
//! paying its mana cost. If you do, return this Vehicle to its owner's hand.
//! Crew 2
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmugglersBuggy
    .abilities(&[
        Ability::hideaway(4),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_cast_free(you(), exiled_with_this()),
            if_then(if_you_do(), &return_to_hand(this())),
        ])),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BUGGY: &str = Card::SmugglersBuggy;

    /// The Buggy hides the top card of its controller's library and connects on turn 3.
    const fn connects(title: &'static str, hidden: &'static [&'static str]) -> Scenario {
        Scenario::new(title)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[BUGGY])
            .library(P0, hidden)
            .library(P1, &[Card::Island; 5])
    }

    pub const SCENARIOS: &[Scenario] = &[
        connects(
            "Smuggler's Buggy returns to its owner's hand once the hidden card is cast",
            &[
                Prop::Equipment,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .actions(&[
            ME.casts(BUGGY),
            Resolve,
            Resolve,
            ME.picks(Prop::Equipment),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(BUGGY, 2),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BUGGY),
            advance_to(3, TurnStep::CombatDamage),
            THEM.life(15),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, Prop::Equipment),
            ME.has(Zone::Hand, BUGGY, 1),
            Resolve,
            ME.controls(Prop::Equipment, 1),
        ]),
        // Nothing was cast, so the Buggy stays and can offer the card again.
        connects(
            "Smuggler's Buggy stays when its controller declines the cast",
            &[
                Prop::Equipment,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .actions(&[
            ME.casts(BUGGY),
            Resolve,
            Resolve,
            ME.picks(Prop::Equipment),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(BUGGY, 2),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BUGGY),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.controls(BUGGY, 1),
            ME.has(Zone::Exile, Prop::Equipment, 1),
        ]),
    ];
}
