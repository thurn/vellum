// Generated from the card store by `just card header`: notes go below the end marker.
//! Rohirrim Chargers {2}{R}{W}
//! Creature — Human Knight, 4/4
//!
//! You may exert this creature as it attacks. (It won't untap during your next untap step.)
//! Whenever you exert a creature, reveal cards from the top of your library until you reveal an
//! Equipment card. Put that card onto the battlefield attached to that creature, then put the rest
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RohirrimChargers
    .abilities(&[
        Ability::exert(None),
        Ability::triggered(&Trigger::exerts(Players::You)).effect(&reveal_until_then(
            you(),
            Filter::Subtype(Subtype::Equipment),
            &Revealed {
                found: PutTo::BattlefieldAttachedTo(&Objects::TriggeredOn),
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        )),
    ])
    .card();
