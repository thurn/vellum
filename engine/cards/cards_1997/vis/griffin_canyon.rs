// Generated from the card store by `just card header`: notes go below the end marker.
//! Griffin Canyon
//! Land
//!
//! {T}: Add {C}.
//! {T}: Untap target Griffin. If it's a creature, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GriffinCanyon
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Griffin),
            ))
            .effect(&sequence(&[
                Effect::Untap(target()),
                if_then(
                    Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Types(Types::CREATURE),
                    ),
                    &modify(
                        target(),
                        &[Modification::ModifyPt(1, 1)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
