// Generated from the card store by `just card header`: notes go below the end marker.
//! House Cartographer {1}{G}
//! Creature — Human Scout Survivor, 2/2
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, reveal cards
//! from the top of your library until you reveal a land card. Put that card into your hand and the
//! rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HouseCartographer
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&reveal_until_then(
                you(),
                Filter::Types(Types::LAND),
                &Revealed {
                    found: PutTo::Hand { reveal: false },
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                    matches: 1,
                },
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
