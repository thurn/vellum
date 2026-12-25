// Generated from the card store by `just card header`: notes go below the end marker.
//! Briarbridge Tracker {2}{G}
//! Creature — Human Scout, 2/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! As long as you control a token, this creature gets +2/+0.
// End of the generated card header.
// Provisional (unread 55427009698f, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::BriarbridgeTracker
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&investigate()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Token,
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
