// Generated from the card store by `just card header`: notes go below the end marker.
//! Sergeant John Benton {1}{G}{W}
//! Legendary Creature — Human Soldier, 2/4
//!
//! Trample, haste
//! Share Intelligence — Whenever Sergeant John Benton deals combat damage to a player, you and that
//! player each draw that many cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SergeantJohnBenton
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Carried,
            },
            Effect::Draw {
                player: that_player(),
                count: Amount::Carried,
            },
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Share Intelligence")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BENTON: &str = Card::SergeantJohnBenton;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("you and only the player dealt damage draw that many cards")
                .seats(3)
                .battlefield(P0, &[BENTON])
                .library(P0, &[Prop::Vanilla; 4])
                .library(P1, &[Prop::Vanilla; 4])
                .library(P2, &[Prop::Vanilla; 4])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BENTON),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(18),
                    ME.has_cards(Zone::Hand, 2),
                    THEM.has_cards(Zone::Hand, 2),
                    Player(P2).has_cards(Zone::Hand, 0),
                ]),
        ];
}
