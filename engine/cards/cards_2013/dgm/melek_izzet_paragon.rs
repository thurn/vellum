// Generated from the card store by `just card header`: notes go below the end marker.
//! Melek, Izzet Paragon {4}{U}{R}
//! Legendary Creature — Weird Wizard, 2/4
//!
//! Play with the top card of your library revealed.
//! You may cast instant and sorcery spells from the top of your library.
//! Whenever you cast an instant or sorcery spell from your library, copy it. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MelekIzzetParagon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: instant_or_sorcery(),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            Filter::All(&[instant_or_sorcery(), Filter::Owned(&Players::You)]),
            Zone::Library,
        ))
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
