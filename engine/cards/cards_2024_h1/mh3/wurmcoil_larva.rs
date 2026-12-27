// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurmcoil Larva {3}{B}{B}
//! Artifact Creature — Phyrexian Wurm, 3/3
//!
//! Deathtouch, lifelink
//! When this creature dies, create a 1/2 black Phyrexian Wurm artifact creature token with
//! deathtouch and a 2/1 black Phyrexian Wurm artifact creature token with lifelink.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Wurmcoil Larva
static DEATHTOUCH_WURM: CardDef = Token::PhyrexianWurmTokenB12
    .keywords(Keywords::DEATHTOUCH)
    .card();
static LIFELINK_WURM: CardDef = Token::PhyrexianWurmTokenB21
    .keywords(Keywords::LIFELINK)
    .card();

pub static CARD: CardDef = Printed::WurmcoilLarva
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_together(
            you(),
            &[(&DEATHTOUCH_WURM, 1), (&LIFELINK_WURM, 1)],
        )),
    ])
    .card()
    .creating(&[&DEATHTOUCH_WURM, &LIFELINK_WURM]);
