// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Swords {1}{B}
//! Sorcery
//!
//! If you control a Swamp, you may sacrifice a creature rather than pay this spell's mana cost.
//! Each player exiles two cards from their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindSwords
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Swamp),
        ]))),
        ManaCost::NONE,
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    )])
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &choose_cards_among(that_player(), hand_of(&Players::ThatPlayer), 2),
        ),
        exile(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
