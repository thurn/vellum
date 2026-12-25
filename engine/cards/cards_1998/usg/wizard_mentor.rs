// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizard Mentor {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! {T}: Return this creature and target creature you control to their owner's hand.
// End of the generated card header.
// Provisional (unread cf62204111b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizardMentor
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(Objects::And(&this(), &target())))])
    .card();
