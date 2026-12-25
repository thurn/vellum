// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadwaters {3}{U}
//! Sorcery
//!
//! Target player mills X cards, where X is the number of lands you control.
// End of the generated card header.
// Provisional (unread de6cc2595bd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dreadwaters
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
