// Generated from the card store by `just card header`: notes go below the end marker.
//! Jinnie Fay, Jetmir's Second {R/G}{G}{G/W}
//! Legendary Creature — Elf Druid, 3/3
//!
//! If you would create one or more tokens, you may instead create that many 2/2 green Cat creature
//! tokens with haste or that many 3/1 green Dog creature tokens with vigilance.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::AddedToken;

static CAT: CardDef = Token::CatToken.keywords(Keywords::HASTE).card();
static DOG: CardDef = Token::DogToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::JinnieFayJetmirsSecond
    .abilities(&[Ability::replacing(&Replacement::may_create_instead(&[
        AddedToken(&CAT),
        AddedToken(&DOG),
    ]))])
    .card()
    .creating(&[&CAT, &DOG]);
