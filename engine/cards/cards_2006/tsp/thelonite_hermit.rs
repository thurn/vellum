// Generated from the card store by `just card header`: notes go below the end marker.
//! Thelonite Hermit {3}{G}
//! Creature — Elf Shaman, 1/1
//!
//! All Saprolings get +1/+1.
//! Morph {3}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, create four 1/1 green Saproling creature tokens.
// End of the generated card header.
// Provisional (unread aae067c436fa, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thelonite Hermit
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::TheloniteHermit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Saproling)),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&create_tokens(you(), &SAPROLING, 4)),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{G}{G}")))])
    .card()
    .creating(&[&SAPROLING]);
