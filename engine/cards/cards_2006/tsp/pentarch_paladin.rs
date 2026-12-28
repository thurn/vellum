// Generated from the card store by `just card header`: notes go below the end marker.
//! Pentarch Paladin {2}{W}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! As this creature enters, choose a color.
//! {W}{W}, {T}: Destroy target permanent of the chosen color.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PentarchPaladin
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Chosen(ChosenKind::Color),
            ))
            .effect(&destroy(target())),
        Ability::flanking(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
