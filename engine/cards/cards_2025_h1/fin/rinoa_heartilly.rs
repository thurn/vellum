// Generated from the card store by `just card header`: notes go below the end marker.
//! Rinoa Heartilly {3}{G}{W}
//! Legendary Creature — Human Rebel Warlock, 4/4
//!
//! When Rinoa Heartilly enters, create Angelo, a legendary 1/1 green and white Dog creature token.
//! Angelo Cannon — Whenever Rinoa Heartilly attacks, another target creature you control gets +1/+1
//! until end of turn for each creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGELO: CardDef = Token::Angelo.card();

pub static CARD: CardDef = Printed::RinoaHeartilly
    .abilities(&[
        when_enters(&create_tokens(you(), &ANGELO, 1)),
        whenever_attacks(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(creature_you_control())),
                &Amount::Count(&permanents(creature_you_control())),
            )],
            Duration::EndOfTurn,
        ))
        .target(&TargetSpec::permanent(creature_you_control()).other()),
    ])
    .flavor_words(&[FlavorWord::new(1, "Angelo Cannon")])
    .card()
    .creating(&[&ANGELO]);
