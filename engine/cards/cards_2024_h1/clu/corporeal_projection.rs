// Generated from the card store by `just card header`: notes go below the end marker.
//! Corporeal Projection {U}{R}
//! Sorcery
//!
//! Target creature you control gains myriad until end of turn. (Whenever it attacks, for each
//! opponent other than defending player, you may create a token copy that's tapped and attacking
//! that player or a planeswalker they control. Exile the tokens at end of combat.)
//! Overload {3}{U}{U}{R}{R} (You may cast this spell for its overload cost. If you do, change
//! "target" in its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorporealProjection
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::myriad()])
    .casting(&[CastingOption::overload(mana("{3}{U}{U}{R}{R}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
