// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepway Navigator {W}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Flash
//! When this creature enters, untap each other Merfolk you control.
//! As long as you attacked with three or more Merfolk this turn, Merfolk you control get +1/+0.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MERFOLK: Filter = Filter::Subtype(Subtype::Merfolk);

const YOUR_MERFOLK: Objects = permanents(Filter::All(&[MERFOLK, Filter::Whose(&Players::You)]));

pub static CARD: CardDef = Printed::DeepwayNavigator
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&Effect::Untap(Objects::Other(&YOUR_MERFOLK))),
        Ability::static_ability(&LayerSpec {
            affected: YOUR_MERFOLK,
            condition: Some(Condition::AttackedWithAtLeast(Players::You, &MERFOLK, 3)),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .card();
