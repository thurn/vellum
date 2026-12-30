// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Angel {2}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! When this creature dies, exile it and each other player creates a 3/3 black Angel creature token
//! with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HauntedAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        create_tokens(each_player_other_than(&Players::You), &ANGEL, 1),
    ]))])
    .card()
    .creating(&[&ANGEL]);
