// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Trinketeer {2}{W}
//! Creature — Dwarf Artificer, 3/2
//!
//! Servos and Thopters you control get +1/+1.
//! {3}{W}: Create a 1/1 colorless Servo artifact creature token.
// End of the generated card header.
// Provisional (unread db2992b002e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Master Trinketeer
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::MasterTrinketeer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Servo),
                    Filter::Subtype(Subtype::Thopter),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&create_tokens(you(), &SERVO, 1)),
    ])
    .card()
    .creating(&[&SERVO]);
