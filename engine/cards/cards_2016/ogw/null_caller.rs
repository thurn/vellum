// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Caller {3}{B}
//! Creature — Vampire Shaman, 2/4
//!
//! {3}{B}, Exile a creature card from your graveyard: Create a tapped 2/2 black Zombie creature
//! token.
// End of the generated card header.
// Phase draft 59f49b910a9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Null Caller
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::NullCaller
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}"),
        &[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .effect(&create_tapped_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
