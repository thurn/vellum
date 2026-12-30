// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Unbinding {6}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, that player reveals cards from the top of their
//! library until they reveal a creature card. Put that card onto the battlefield under your
//! control. That player puts the rest of the revealed cards into their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfUnbinding
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
            &reveal_until_then(
                Players::ThatPlayer,
                creature(),
                &Revealed::new(
                    PutTo::BattlefieldUnderYours { tapped: false },
                    LibraryRest::Graveyard,
                ),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfUnbinding;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the enchanted player's first creature card comes to your side")
                .hand(P0, &[CURSE])
                .battlefield(P0, &[Card::Island; 7])
                .library(P0, &[Card::Island; 2])
                .library(
                    P1,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::GrizzlyBears,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .actions(&[
                    ME.casts(CURSE),
                    ME.targets_player(THEM),
                    Resolve,
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    ME.controls(Card::GrizzlyBears, 1),
                    THEM.has(Zone::Graveyard, Card::Forest, 2),
                ]),
        ];
}
