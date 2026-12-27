// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Apocalypse {3}{B}{B}{B}
//! Sorcery
//!
//! Return all Zombie creature cards from your graveyard to the battlefield tapped, then destroy all
//! Humans.
// End of the generated card header.
// Provisional (unread a87c10b9db94, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ZombieApocalypse
    .abilities(&[Ability::spell().effect(&sequence(&[
        put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Zombie),
                ]),
            ))
        }),
        destroy(permanents(Filter::Subtype(Subtype::Human))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
