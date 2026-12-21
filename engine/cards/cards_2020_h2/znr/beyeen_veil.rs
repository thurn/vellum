// Generated from the card store by `just card header`: notes go below the end marker.
//! Beyeen Veil {1}{U}
//! Instant
//!
//! Creatures your opponents control get -2/-0 until end of turn.
//!
//! Beyeen Coast
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft a46928e12a5f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BeyeenVeil,
    PrintedShape::BeyeenVeil,
    &[
        Printed::BeyeenVeil.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))]),
        Printed::BeyeenCoast.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ]),
    ],
);
