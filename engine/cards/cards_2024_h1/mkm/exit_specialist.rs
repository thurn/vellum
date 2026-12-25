// Generated from the card store by `just card header`: notes go below the end marker.
//! Exit Specialist {1}{U}
//! Creature — Human Detective, 2/1
//!
//! This creature can't be blocked by creatures with power 3 or greater.
//! Disguise {1}{U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature is turned face up, return another target creature to its owner's hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExitSpecialist
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_least(3)),
        )),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&return_to_hand(target())),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{U}")))])
    .card();
