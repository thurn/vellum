// Generated from the card store by `just card header`: notes go below the end marker.
//! Festival of Embers {4}{R}
//! Enchantment
//!
//! During your turn, you may cast instant and sorcery spells from your graveyard by paying 1 life
//! in addition to their other costs.
//! If a card or token would be put into your graveyard from anywhere, exile it instead.
//! {1}{R}: Sacrifice this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FROM_GRAVEYARD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastFromGraveyard {
        spells: instant_or_sorcery(),
        parts: &[CostPart::Life(1)],
        enters_with: None,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::FestivalOfEmbers
    .abilities(&[
        Ability::rule_change(&FROM_GRAVEYARD).only_if(&Condition::TurnOf(Players::You)),
        Ability::replacing(&Replacement::put_into(
            &Filter::Owned(&Players::You),
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
