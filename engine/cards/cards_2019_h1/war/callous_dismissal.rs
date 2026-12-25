// Generated from the card store by `just card header`: notes go below the end marker.
//! Callous Dismissal {1}{U}
//! Sorcery
//!
//! Return target nonland permanent to its owner's hand.
//! Amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't
//! control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread 969deb0999aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallousDismissal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            amass(crate::tokens::ZOMBIES, 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
