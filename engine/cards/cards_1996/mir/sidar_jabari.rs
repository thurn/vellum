// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidar Jabari {3}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! Whenever Sidar Jabari attacks, tap target creature defending player controls.
// End of the generated card header.
// Provisional (unread 70f111de93f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SidarJabari
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&Effect::Tap(target())),
        Ability::flanking(),
    ])
    .card();
