// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Calculations {2}{U}
//! Sorcery
//!
//! Draw X cards, where X is the number of cards that were put into target player's graveyard from
//! their library this turn.
// End of the generated card header.
// Provisional (unread 33003e060636, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelCalculations
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Tally(
                target_player(),
                Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                    &Filter::Not(&Filter::Token),
                    Some(Zone::Library),
                )),
                Span::ThisTurn,
            ),
        })])
    .card();
