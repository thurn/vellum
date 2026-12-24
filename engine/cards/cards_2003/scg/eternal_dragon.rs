// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Dragon {5}{W}{W}
//! Creature — Dragon Spirit, 5/5
//!
//! Flying
//! {3}{W}{W}: Return this card from your graveyard to your hand. Activate only during your upkeep.
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 985522af4668, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}{W}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .in_graveyard()
            .effect(&return_to_hand(this())),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card();
