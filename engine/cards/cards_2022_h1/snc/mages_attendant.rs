// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage's Attendant {2}{W}
//! Creature — Cat Rogue, 3/2
//!
//! When this creature enters, create a 1/1 blue Wizard creature token with "{1}, Sacrifice this
//! token: Counter target noncreature spell unless its controller pays {1}."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::Spell, noncreature()))
            .effect(&unless_its_controller_pays(&counter(target()), mana("{1}"))),
    ])
    .card();

pub static CARD: CardDef = Printed::MagesAttendant
    .abilities(&[when_enters(&create_tokens(you(), &WIZARD, 1))])
    .card()
    .creating(&[&WIZARD]);
