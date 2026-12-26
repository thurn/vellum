// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut Your Losses {4}{U}{U}
//! Sorcery
//!
//! Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! Target player mills half their library, rounded down.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutYourLosses
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&for_each_player(
            target_player(),
            &Effect::Mill {
                player: that_player(),
                count: Amount::Half {
                    of: &Amount::Count(&library_of(&Players::ThatPlayer)),
                    round_up: false,
                },
            },
        ))])
    .casting(&[CastingOption::Casualty(2)])
    .card();
