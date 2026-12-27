// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurmcoil Engine {6}
//! Artifact Creature — Phyrexian Wurm, 6/6
//!
//! Deathtouch, lifelink
//! When this creature dies, create a 3/3 colorless Phyrexian Wurm artifact creature token with
//! deathtouch and a 3/3 colorless Phyrexian Wurm artifact creature token with lifelink.
// End of the generated card header.
// Provisional (unread 4bca86cb9464, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PHYREXIAN_WURM: CardDef = unprinted_token(
    "Phyrexian Wurm Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Phyrexian, Subtype::Wurm]),
    Colors::NONE,
    Some((3, 3)),
)
.keywords(Keywords::DEATHTOUCH)
.card();
static PHYREXIAN_WURM_2: CardDef = unprinted_token(
    "Phyrexian Wurm Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Phyrexian, Subtype::Wurm]),
    Colors::NONE,
    Some((3, 3)),
)
.keywords(Keywords::LIFELINK)
.card();

pub static CARD: CardDef = Printed::WurmcoilEngine
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_together(
            you(),
            &[(&PHYREXIAN_WURM, 1), (&PHYREXIAN_WURM_2, 1)],
        )),
    ])
    .card()
    .creating(&[&PHYREXIAN_WURM, &PHYREXIAN_WURM_2]);
