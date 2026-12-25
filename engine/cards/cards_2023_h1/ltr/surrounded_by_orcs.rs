// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrounded by Orcs {3}{U}
//! Sorcery
//!
//! Amass Orcs 3, then target player mills X cards, where X is the amassed Army's power. (To amass
//! Orcs 3, put three +1/+1 counters on an Army you control. It's also an Orc. If you don't control
//! an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurroundedByOrcs
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            amass(crate::tokens::ORCS, 3),
            Effect::Mill {
                player: target_player(),
                count: Amount::Power(those()),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
