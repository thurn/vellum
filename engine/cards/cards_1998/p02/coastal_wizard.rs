// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Wizard {2}{U}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Return this creature and another target creature to their owners' hands. Activate only
//! during your turn, before attackers are declared.
// End of the generated card header.
// Provisional (unread 1e2640a64799, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalWizard
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&return_to_hand(Objects::And(&this(), &target())))])
    .card();
