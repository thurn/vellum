// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyrs of Korlis {3}{W}{W}
//! Creature — Human, 1/6
//!
//! As long as this creature is untapped, all damage that would be dealt to you by artifacts is
//! dealt to this creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACTS_TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Types(Types::ARTIFACT),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::MartyrsOfKorlis
    .abilities(
        &[Ability::replacing(&Replacement::redirects_damage_matching(
            &ARTIFACTS_TO_YOU,
            Objects::This,
        ))
        .only_if(&Condition::Not(&Condition::Is(this(), Filter::Tapped)))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
