// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Mentor {G}
//! Creature — Elf Spellshaper, 1/1
//!
//! {G}, {T}, Discard a card: Create a 1/1 green Elf Druid creature token named Llanowar Elves. It
//! has "{T}: Add {G}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Llanowar Mentor
static LLANOWAR_ELVES: CardDef = Token::LlanowarElves
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

pub static CARD: CardDef = Printed::LlanowarMentor
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &LLANOWAR_ELVES, 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&LLANOWAR_ELVES]);
