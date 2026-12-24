// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonsnare Specialist {3}{U}
//! Creature — Human Ninja, 2/2
//!
//! Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! When this creature enters, return up to one target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread c17cf7e5cf94, rulings, ui): `just set debt` says what is left to settle.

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
