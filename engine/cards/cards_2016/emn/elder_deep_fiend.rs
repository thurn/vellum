// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Deep-Fiend {8}
//! Creature — Eldrazi Octopus, 5/6
//!
//! Flash
//! Emerge {5}{U}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, tap up to four target permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderDeepFiend
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::up_to(4, TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Tap(target()))])
    .casting(&[CastingOption::emerge(
        mana("{5}{U}{U}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
