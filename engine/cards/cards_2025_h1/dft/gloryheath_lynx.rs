// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloryheath Lynx {1}{W}
//! Creature — Cat Mount, 2/3
//!
//! Lifelink
//! Whenever this creature attacks while saddled, search your library for a basic Plains card,
//! reveal it, put it into your hand, then shuffle.
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloryheathLynx
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&search(
                you(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            )),
        Ability::saddle(2),
    ])
    .card();
