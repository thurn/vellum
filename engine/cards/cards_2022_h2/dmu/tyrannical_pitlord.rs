// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrannical Pitlord {4}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying, trample
//! As this creature enters, choose another creature you control.
//! The chosen creature gets +3/+3 and has flying.
//! When this creature leaves the battlefield, sacrifice the chosen creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The chosen creature gets +3/+3 and has flying."
static CHOSEN: LayerSpec = LayerSpec {
    affected: Objects::ChosenPermanent,
    condition: None,
    modifications: &[
        Modification::ModifyPt(3, 3),
        Modification::AddKeywords(Keywords::FLYING),
    ],
};

pub static CARD: CardDef = Printed::TyrannicalPitlord
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::choose_permanent_as_enters(
            &creature_you_control(),
        )),
        Ability::static_ability(&CHOSEN),
        when_leaves(&sacrifice(Objects::ChosenPermanent)),
    ])
    .card();
