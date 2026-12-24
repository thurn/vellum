// Generated from the card store by `just card header`: notes go below the end marker.
//! Seshiro the Anointed {4}{G}{G}
//! Legendary Creature — Snake Monk, 3/4
//!
//! Other Snake creatures you control get +2/+2.
//! Whenever a Snake you control deals combat damage to a player, you may draw a card.
// End of the generated card header.
// Provisional (unread 42b72fecb14b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SeshiroTheAnointed
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Snake),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Snake),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
