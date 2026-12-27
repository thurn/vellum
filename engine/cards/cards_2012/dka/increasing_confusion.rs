// Generated from the card store by `just card header`: notes go below the end marker.
//! Increasing Confusion {X}{U}
//! Sorcery
//!
//! Target player mills X cards. If this spell was cast from a graveyard, that player mills twice
//! that many cards instead.
//! Flashback {X}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncreasingConfusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::CastFrom(Objects::This, Zone::Graveyard),
            &Effect::Mill {
                player: target_player(),
                count: Amount::Times(2, &Amount::X),
            },
            &Effect::Mill {
                player: target_player(),
                count: Amount::X,
            },
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{X}{U}"),
        parts: &[],
    }])
    .card();
