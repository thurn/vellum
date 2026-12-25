// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodmate Tyrant {4}{B}{R}{G}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters, create a 5/5 red Dragon creature token with flying.
//! Encore {5}{B}{R}{G}
// End of the generated card header.
// Provisional (unread 462bcb260d10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Broodmate Tyrant
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BroodmateTyrant
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &DRAGON, 1)),
        Ability::encore(
            mana("{5}{B}{R}{G}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card()
    .creating(&[&DRAGON]);
