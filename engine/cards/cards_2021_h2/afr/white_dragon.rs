// Generated from the card store by `just card header`: notes go below the end marker.
//! White Dragon {4}{W}{W}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Cold Breath — When this creature enters, tap target creature an opponent controls. That creature
//! doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 8491d5dd6c97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Cold Breath")])
    .card();
