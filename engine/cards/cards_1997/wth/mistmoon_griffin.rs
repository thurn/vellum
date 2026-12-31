// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistmoon Griffin {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! When this creature dies, exile it, then return the top creature card of your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistmoonGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        return_to_battlefield(Objects::GraveyardTop {
            players: &Players::You,
            filter: Filter::Types(Types::CREATURE),
        }),
    ]))])
    .card();
