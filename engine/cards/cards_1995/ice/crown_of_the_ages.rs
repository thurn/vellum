// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of the Ages {2}
//! Artifact
//!
//! {4}, {T}: Attach target Aura attached to a creature to another creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrownOfTheAges
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&permanents(Filter::Types(Types::CREATURE))),
            ])))
            .effect(&sequence(&[
                choose(
                    you(),
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::OneOf(&Objects::AttachedToOf(&target()))),
                        enchantable_by_all(&target()),
                    ])),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                attach(target(), those()),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
