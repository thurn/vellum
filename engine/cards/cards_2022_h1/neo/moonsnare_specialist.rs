// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonsnare Specialist {3}{U}
//! Creature — Human Ninja, 2/2
//!
//! Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! When this creature enters, return up to one target creature to its owner's hand.
// End of the generated card header.
// Phase draft c17cf7e5cf94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonsnareSpecialist
    .abilities(&[
        Ability::ninjutsu(mana("{2}{U}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
