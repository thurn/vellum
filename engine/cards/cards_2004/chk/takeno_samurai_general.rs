// Generated from the card store by `just card header`: notes go below the end marker.
//! Takeno, Samurai General {5}{W}
//! Legendary Creature — Human Samurai, 3/3
//!
//! Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
//! Each other Samurai creature you control gets +1/+1 for each point of bushido it has.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each point of bushido it has", of each creature the ability affects.
const POINTS: Amount = Amount::BushidoPoints(&Objects::Those);

pub static CARD: CardDef = Printed::TakenoSamuraiGeneral
    .abilities(&[
        Ability::bushido(2),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Samurai),
            ]))),
            condition: None,
            modifications: &[Modification::plus_pt_by(&POINTS, &POINTS)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
