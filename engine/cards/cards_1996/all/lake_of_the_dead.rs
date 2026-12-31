// Generated from the card store by `just card header`: notes go below the end marker.
//! Lake of the Dead
//! Land
//!
//! If this land would enter, sacrifice a Swamp instead. If you do, put this land onto the
//! battlefield. If you don't, put it into its owner's graveyard.
//! {T}: Add {B}.
//! {T}, Sacrifice a Swamp: Add {B}{B}{B}{B}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LakeOfTheDead
    .abilities(&[
        Ability::replacing(&Replacement::enters_unless(&CostPart::sacrifice(
            Filter::Subtype(Subtype::Swamp),
        ))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Swamp)),
            ]),
            ManaSet::of(ManaColor::Black, 4),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
