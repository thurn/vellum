// Generated from the card store by `just card header`: notes go below the end marker.
//! Singularity Rupture {3}{U}{B}{B}
//! Sorcery
//!
//! Destroy all creatures, then any number of target players each mill half their library, rounded
//! down.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SingularityRupture
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player().range(0, u8::MAX))
        .effect(&sequence(&[
            destroy(permanents(creature())),
            for_each_player(
                Players::Target(SpecIx::new(0)),
                &Effect::Mill {
                    player: that_player(),
                    count: Amount::Half {
                        of: &Amount::Count(&library_of(&Players::ThatPlayer)),
                        round_up: false,
                    },
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
