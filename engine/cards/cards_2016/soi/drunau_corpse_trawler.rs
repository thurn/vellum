// Generated from the card store by `just card header`: notes go below the end marker.
//! Drunau Corpse Trawler {3}{U}
//! Creature — Zombie, 1/1
//!
//! When this creature enters, create a 2/2 black Zombie creature token.
//! {2}{B}: Target Zombie gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 2413dfaa6353: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Drunau Corpse Trawler
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::DrunauCorpseTrawler
    .abilities(&[
        when_enters(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::activated(Cost::mana(mana("{2}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Zombie),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&ZOMBIE]);
