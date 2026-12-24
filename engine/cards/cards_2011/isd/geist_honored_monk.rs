// Generated from the card store by `just card header`: notes go below the end marker.
//! Geist-Honored Monk {3}{W}{W}
//! Creature — Human Monk, */*
//!
//! Vigilance
//! Geist-Honored Monk's power and toughness are each equal to the number of creatures you control.
//! When this creature enters, create two 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Provisional (unread 30f99d689a7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Geist-Honored Monk
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GeistHonoredMonk
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        when_enters(&create_tokens(you(), &SPIRIT, 2)),
    ])
    .card()
    .creating(&[&SPIRIT]);
