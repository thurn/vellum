// Generated from the card store by `just card header`: notes go below the end marker.
//! Tahngarth's Glare {R}
//! Sorcery
//!
//! Look at the top three cards of target opponent's library, then put them back in any order. That
//! player looks at the top three cards of your library, then puts them back in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TahngarthsGlare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Dig {
                player: you(),
                library: Some(&target_player()),
                look: Amount::Fixed(3),
                take: Taken::None,
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            },
            Effect::Dig {
                player: target_player(),
                library: Some(&Players::You),
                look: Amount::Fixed(3),
                take: Taken::None,
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            },
        ]))])
    .card();
