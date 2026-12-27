// Generated from the card store by `just card header`: notes go below the end marker.
//! Fraying Sanity {2}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of each end step, enchanted player mills X cards, where X is the number of
//! cards put into their graveyard from anywhere this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrayingSanity
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .where_x()
            .effect(&Effect::Mill {
                player: Players::Enchanted,
                count: Amount::Tally(
                    Players::Enchanted,
                    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                        &Filter::Not(&Filter::Token),
                        None,
                    )),
                    Span::ThisTurn,
                ),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Fraying Sanity counts the Disenchant that destroyed it in response")
                .interaction(&[Card::Disenchant])
                .battlefield(P0, &[Card::Island; 3])
                .battlefield(P1, &[Card::Plains; 2])
                .hand(P0, &[Card::FrayingSanity])
                .hand(P1, &[Card::Disenchant])
                .library(P1, &[Card::Forest; 2])
                .actions(&[
                    ME.casts(Card::FrayingSanity),
                    ME.targets_player(THEM),
                    Resolve,
                    advance_to(1, TurnStep::End),
                    ME.passes(),
                    THEM.casts(Card::Disenchant),
                    advance_to(2, TurnStep::Upkeep),
                    ME.has(Zone::Graveyard, Card::FrayingSanity, 1),
                    THEM.has(Zone::Graveyard, Card::Forest, 1),
                ]),
        ];
}
