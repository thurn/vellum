// Generated from the card store by `just card header`: notes go below the end marker.
//! Wreck Hunter {B}{B}
//! Creature — Human Artificer, 2/2
//!
//! Flash
//! When this creature enters, choose target player. You create a tapped Powerstone token for each
//! nonland card in that player's graveyard that was put there from the battlefield this turn. (It's
//! an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

/// "Each nonland card in that player's graveyard that was put there from the battlefield this turn".
const WRECKS: Objects = cards_in(
    Zone::Graveyard,
    &target_player(),
    Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::PutIntoGraveyardThisTurn {
            from: Some(Zone::Battlefield),
        },
    ]),
);

pub static CARD: CardDef = Printed::WreckHunter
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&create_tokens_arriving(
            you(),
            &POWERSTONE,
            Amount::Count(&WRECKS),
            Arrival::TAPPED,
        ))])
    .card()
    .creating(&[&POWERSTONE]);
