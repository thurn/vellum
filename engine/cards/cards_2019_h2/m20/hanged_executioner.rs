// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanged Executioner {2}{W}
//! Creature — Spirit, 1/1
//!
//! Flying
//! When this creature enters, create a 1/1 white Spirit creature token with flying.
//! {3}{W}, Exile this creature: Exile target creature.
// End of the generated card header.
// Phase draft c61fae4a094f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hanged Executioner
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HangedExecutioner
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &SPIRIT, 1)),
        Ability::activated(Cost::of(
            mana("{3}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .target(&TargetSpec::creature())
        .effect(&exile(target())),
    ])
    .card()
    .creating(&[&SPIRIT]);
