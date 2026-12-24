// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Snatcher {4}{B}{B}
//! Creature — Spirit, 6/5
//!
//! Ward—Discard a card. (Whenever this creature becomes the target of a spell or ability an
//! opponent controls, counter it unless that player discards a card.)
//! Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralSnatcher
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
    ])
    .card();
