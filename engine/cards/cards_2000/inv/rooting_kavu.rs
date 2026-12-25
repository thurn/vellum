// Generated from the card store by `just card header`: notes go below the end marker.
//! Rooting Kavu {2}{G}{G}
//! Creature — Kavu, 4/3
//!
//! When this creature dies, you may exile it. If you do, shuffle all creature cards from your
//! graveyard into your library.
// End of the generated card header.
// Provisional (unread 4ef4ac16172d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootingKavu
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
        if_then(
            Condition::Did,
            &shuffle_into(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
            ),
        ),
    ]))])
    .card();
