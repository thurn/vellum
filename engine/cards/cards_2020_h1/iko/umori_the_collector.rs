// Generated from the card store by `just card header`: notes go below the end marker.
//! Umori, the Collector {2}{B/G}{B/G}
//! Legendary Creature — Ooze, 4/5
//!
//! Companion — Each nonland card in your starting deck shares a card type. (If this card is your
//! chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
//! As Umori enters, choose a card type.
//! Spells you cast of the chosen type cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UmoriTheCollector
    .abilities(&[
        Ability::companion_rule(&DeckRule::SharedCardType(Filter::Not(&Filter::Types(
            Types::LAND,
        )))),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardType)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Chosen(ChosenKind::CardType),
            SpellCost::Less(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
