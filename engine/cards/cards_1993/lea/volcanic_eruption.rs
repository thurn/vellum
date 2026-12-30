// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Eruption {X}{U}{U}{U}
//! Sorcery
//!
//! Destroy X target Mountains. Volcanic Eruption deals damage to each creature and each player
//! equal to the number of Mountains put into a graveyard this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicEruption
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Mountain),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Count(&matching(&those(), Filter::InZone(Zone::Graveyard))),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
