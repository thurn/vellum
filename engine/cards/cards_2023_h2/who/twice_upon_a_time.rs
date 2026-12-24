// Generated from the card store by `just card header`: notes go below the end marker.
//! Twice Upon a Time {4}{U}{U}
//! Sorcery
//!
//! Cast this spell only if you control two or more Doctors.
//! Take an extra turn after this one. Exile Twice Upon a Time.
//!
//! Unlikely Meeting {2}{U}
//! Sorcery — Adventure
//!
//! Search your library for a Doctor card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 50226ac51c31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TwiceUponATime,
    PrintedShape::TwiceUponATime,
    &[
        Printed::TwiceUponATime
            .cast_only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Doctor),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .abilities(&[Ability::spell().effect(&sequence(&[extra_turn(you()), exile(this())]))]),
        Printed::UnlikelyMeeting.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::Subtype(Subtype::Doctor),
            Found::RevealToHand,
        ))]),
    ],
);
