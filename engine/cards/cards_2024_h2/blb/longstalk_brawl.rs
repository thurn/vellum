// Generated from the card store by `just card header`: notes go below the end marker.
//! Longstalk Brawl {G}
//! Sorcery
//!
//! Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they
//! create a tapped 1/1 blue Fish creature token before its other effects.)
//! Choose target creature you control and target creature you don't control. Put a +1/+1 counter on
//! the creature you control if the gift was promised. Then those creatures fight each other.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, GIFT_A_TAPPED_FISH};

pub static CARD: CardDef = Printed::LongstalkBrawl
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_TAPPED_FISH),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
            Effect::Fight(target(), nth_target(1)),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FISH]);
