// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurelia's Vindicator {2}{W}{W}
//! Creature — Angel, 4/2
//!
//! Flying, lifelink, ward {2}
//! Disguise {X}{3}{W}
//! When this creature is turned face up, exile up to X other target creatures from the battlefield
//! and/or creature cards from graveyards.
//! When this creature leaves the battlefield, return the exiled cards to their owners' hands.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AureliasVindicator
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(
                &TargetSpec::up_to_x(
                    TargetKind::PermanentOrGraveyardCard,
                    Filter::Types(Types::CREATURE),
                )
                .other(),
            )
            .effect(&exile_linked(target())),
        when_leaves(&return_to_hand(exiled_with_this())),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{X}{3}{W}")))])
    .card();
