// Generated from the card store by `just card header`: notes go below the end marker.
//! Madame Masque {4}{B}
//! Legendary Creature — Human Villain, 3/2
//!
//! When Madame Masque enters, she connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
//! Whenever you draw your second card each turn, create a 2/1 black Villain creature token with
//! menace. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft 9a985091be68: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Madame Masque
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef =
    Printed::MadameMasque
        .abilities(&[
            when_enters(&connives(this())),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &VILLAIN, 1)),
        ])
        .card()
        .creating(&[&VILLAIN]);
