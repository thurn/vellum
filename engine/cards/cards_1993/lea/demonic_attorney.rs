// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Attorney {1}{B}{B}
//! Sorcery
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! Each player antes the top card of their library.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicAttorney
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::spell().effect(&Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(
            top_of_library(&Players::EachPlayer, 1),
        )))),
    ])
    .card();
