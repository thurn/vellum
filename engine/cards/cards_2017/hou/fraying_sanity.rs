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
