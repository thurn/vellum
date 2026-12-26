// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Sands
//! Land — Desert
//!
//! {T}: Add {C}.
//! {2}, {T}: Exile target creature you control.
//! {4}, {T}, Sacrifice this land: Return each creature card exiled with this land to the
//! battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessSands
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &return_to_battlefield(matching(
                &exiled_with_this(),
                Filter::Types(Types::CREATURE),
            )),
        ),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
