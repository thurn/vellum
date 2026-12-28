// Generated from the card store by `just card header`: notes go below the end marker.
//! Helldozer {3}{B}{B}{B}
//! Creature — Zombie Giant, 6/5
//!
//! {B}{B}{B}, {T}: Destroy target land. If that land was nonbasic, untap this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Helldozer
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&if_else(
                Condition::Is(
                    target(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                    ]),
                ),
                &sequence(&[destroy(target()), Effect::Untap(this())]),
                &destroy(target()),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
