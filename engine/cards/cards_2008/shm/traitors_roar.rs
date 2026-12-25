// Generated from the card store by `just card header`: notes go below the end marker.
//! Traitor's Roar {4}{B/R}
//! Sorcery
//!
//! Tap target untapped creature. It deals damage equal to its power to its controller.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Provisional (unread 5fe35b6820fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraitorsRoar
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            damage_from(
                nth_target(0),
                &Recipients::Players(controller_of(target())),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Conspire])
    .card();
