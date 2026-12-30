// Generated from the card store by `just card header`: notes go below the end marker.
//! Sealed Fate {X}{U}{B}
//! Sorcery
//!
//! Look at the top X cards of target opponent's library. Exile one of those cards and put the rest
//! back on top of that player's library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_ONE: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::SealedFate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Dig {
            player: you(),
            library: Some(&target_player()),
            look: Amount::X,
            take: Taken::Choose(&EXILE_ONE),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Top,
        })])
    .card();
