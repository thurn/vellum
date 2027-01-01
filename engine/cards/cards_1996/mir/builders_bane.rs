// Generated from the card store by `just card header`: notes go below the end marker.
//! Builder's Bane {X}{X}{R}
//! Sorcery
//!
//! Destroy X target artifacts. Builder's Bane deals damage to each player equal to the number of
//! artifacts they controlled that were put into a graveyard this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BURIED: Objects = matching(&those(), Filter::InZone(Zone::Graveyard));

pub static CARD: CardDef = Printed::BuildersBane
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[(
                    Recipients::Players(each_player()),
                    // Of those buried, the ones that player controlled: all of them less the
                    // ones they didn't.
                    Amount::Difference(
                        &Amount::Count(&BURIED),
                        &Amount::Count(&Objects::ExceptThoseOf(&BURIED, &Players::ThatPlayer)),
                    ),
                )],
            }),
        ]))
        .recipient_first()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
