// Generated from the card store by `just card header`: notes go below the end marker.
//! Alms of the Vein {2}{B}
//! Sorcery
//!
//! Target opponent loses 3 life and you gain 3 life.
//! Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread b5a9aacec53e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlmsOfTheVein
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 3),
                gain_life(you(), 3),
            ])),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{B}"))])
    .card();
