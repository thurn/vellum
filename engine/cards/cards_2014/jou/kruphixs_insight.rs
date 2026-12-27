// Generated from the card store by `just card header`: notes go below the end marker.
//! Kruphix's Insight {2}{G}
//! Sorcery
//!
//! Reveal the top six cards of your library. Put up to three enchantment cards from among them into
//! your hand and the rest of the revealed cards into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KruphixsInsight
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(6),
        take: Taken::ChooseRevealed(&Choose {
            count: 3,
            up_to: true,
            filter: Filter::Types(Types::ENCHANTMENT),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
