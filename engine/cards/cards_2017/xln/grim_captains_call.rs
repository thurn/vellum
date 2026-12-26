// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Captain's Call {2}{B}
//! Sorcery
//!
//! Return a Pirate card from your graveyard to your hand, then do the same for Vampire, Dinosaur,
//! and Merfolk.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimCaptainsCall
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Pirate)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Vampire)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Dinosaur)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Merfolk)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
    ]))])
    .card();
