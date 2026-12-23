// Generated from the card store by `just card header`: notes go below the end marker.
//! Midgar, City of Mako
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {B}.
//!
//! Reactor Raid {2}{B}
//! Sorcery — Adventure
//!
//! You may sacrifice an artifact or creature. If you do, draw two cards. (Then exile this card. You
//! may play the land later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MidgarCityOfMako,
    PrintedShape::MidgarCityOfMako,
    &[
        Printed::MidgarCityOfMako.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
        Printed::ReactorRaid.abilities(&[Ability::spell().effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    1,
                ),
            ),
            if_then(if_you_do(), &draw(you(), 2)),
        ]))]),
    ],
);
