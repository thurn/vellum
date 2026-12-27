// Generated from the card store by `just card header`: notes go below the end marker.
//! Conundrum Sphinx {2}{U}{U}
//! Creature — Sphinx, 4/4
//!
//! Flying
//! Whenever this creature attacks, each player chooses a card name. Then each player reveals the
//! top card of their library. If the card a player revealed has the name they chose, that player
//! puts it into their hand. If it doesn't, that player puts it on the bottom of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConundrumSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        choose_value(Players::EachPlayer, ChosenKind::CardName),
        reveal(top_of_library(&Players::EachPlayer, 1)),
        return_to_hand(Objects::RevealedAsNamed),
        put_into_library(
            Objects::RevealedBy(&Players::EachPlayer),
            LibraryPosition::Bottom,
        ),
    ]))])
    .card();
