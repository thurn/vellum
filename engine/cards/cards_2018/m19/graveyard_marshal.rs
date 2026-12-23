// Generated from the card store by `just card header`: notes go below the end marker.
//! Graveyard Marshal {B}{B}
//! Creature — Zombie Soldier, 3/2
//!
//! {2}{B}, Exile a creature card from your graveyard: Create a tapped 2/2 black Zombie creature
//! token.
// End of the generated card header.
// Phase draft 1339de4e5668: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Graveyard Marshal
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::GraveyardMarshal
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .effect(&create_tapped_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
