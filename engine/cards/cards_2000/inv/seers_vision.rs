// Generated from the card store by `just card header`: notes go below the end marker.
//! Seer's Vision {2}{U}{B}
//! Enchantment
//!
//! Your opponents play with their hands revealed.
//! Sacrifice this enchantment: Look at target player's hand and choose a card from it. That player
//! discards that card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeersVision
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::HAND_REVEALED),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                look_at(you(), hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
    ])
    .card();
