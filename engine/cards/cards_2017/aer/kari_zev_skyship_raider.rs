// Generated from the card store by `just card header`: notes go below the end marker.
//! Kari Zev, Skyship Raider {1}{R}
//! Legendary Creature — Human Pirate, 1/3
//!
//! First strike, menace
//! Whenever Kari Zev attacks, create Ragavan, a legendary 2/1 red Monkey creature token. Ragavan
//! enters tapped and attacking. Exile that token at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kari Zev, Skyship Raider
static RAGAVAN: CardDef = Token::Ragavan.card();

pub static CARD: CardDef = Printed::KariZevSkyshipRaider
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::MENACE))
    .abilities(&[
        whenever_attacks(&sequence(&[
            create_attacking_tokens(you(), &RAGAVAN, 1, each_opponent()),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&RAGAVAN]);
