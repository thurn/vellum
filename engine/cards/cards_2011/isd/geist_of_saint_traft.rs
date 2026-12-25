// Generated from the card store by `just card header`: notes go below the end marker.
//! Geist of Saint Traft {1}{W}{U}
//! Legendary Creature — Spirit Cleric, 2/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Whenever Geist of Saint Traft attacks, create a 4/4 white Angel creature token with flying
//! that's tapped and attacking. Exile that token at end of combat.
// End of the generated card header.
// Provisional (unread b49670baf2ba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Geist of Saint Traft
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GeistOfSaintTraft
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        whenever_attacks(&sequence(&[
            create_attacking_tokens(you(), &ANGEL, 1, each_opponent()),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&ANGEL]);
