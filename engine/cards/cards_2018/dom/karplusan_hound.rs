// Generated from the card store by `just card header`: notes go below the end marker.
//! Karplusan Hound {3}{R}
//! Creature — Dog, 3/3
//!
//! Whenever this creature attacks, if you control a Chandra planeswalker, this creature deals 2
//! damage to any target.
// End of the generated card header.
// Provisional (unread 9aeebe53cf8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarplusanHound
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Chandra),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
