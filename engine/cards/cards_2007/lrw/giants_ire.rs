// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant's Ire {3}{R}
//! Kindred Sorcery — Giant
//!
//! Giant's Ire deals 4 damage to target player or planeswalker. If you control a Giant, draw a
//! card.
// End of the generated card header.
// Provisional (unread 5099132cd1a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantsIre
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Giant),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();
