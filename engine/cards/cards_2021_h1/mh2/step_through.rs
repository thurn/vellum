// Generated from the card store by `just card header`: notes go below the end marker.
//! Step Through {3}{U}{U}
//! Sorcery
//!
//! Return two target creatures to their owners' hands.
//! Wizardcycling {2} ({2}, Discard this card: Search your library for a Wizard card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StepThrough
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target())),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Wizard)),
        ),
    ])
    .card();
