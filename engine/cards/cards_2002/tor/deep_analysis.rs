// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Analysis {3}{U}
//! Sorcery
//!
//! Target player draws two cards.
//! Flashback—{1}{U}, Pay 3 life. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepAnalysis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}"),
        parts: &[CostPart::Life(3)],
    }])
    .card();
