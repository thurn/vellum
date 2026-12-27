// Generated from the card store by `just card header`: notes go below the end marker.
//! March from the Tomb {3}{W}{B}
//! Sorcery
//!
//! Return any number of target Ally creature cards with total mana value 8 or less from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchFromTheTomb
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Ally),
                    Filter::Owned(&Players::You),
                ]),
            )
            .total_at_most(Stat::ManaValue, &Amount::Fixed(8)),
        )
        .effect(&return_to_battlefield(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
