// Generated from the card store by `just card header`: notes go below the end marker.
//! Flay {3}{B}
//! Sorcery
//!
//! Target player discards a card at random. Then that player discards another card at random unless
//! they pay {1}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard_at_random(target_player(), Amount::Fixed(1)),
            unless_pays(
                &discard_at_random(target_player(), Amount::Fixed(1)),
                target_player(),
                mana("{1}"),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
