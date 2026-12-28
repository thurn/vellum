//! The generated scenarios of a card with a keyword's cost pay that cost. The generator leaves out
//! without a word an opening that its position can't play, so a keyword whose condition no
//! position meets would be tested by nothing.

use vellum_cards::{CARDS, derive, names};
use vellum_engine::card::{Castings, CostKeyword};
use vellum_scenario::{Action, P0};

/// A card that prints `keyword`.
const fn card_with(keyword: CostKeyword) -> &'static str {
    match keyword {
        CostKeyword::Spectacle => names::SKEWER_THE_CRITICS,
        CostKeyword::Surge => names::CRUSH_OF_TENTACLES,
        CostKeyword::WebSlinging => names::SPIDER_MAN_WEB_SLINGER,
        CostKeyword::Sneak => names::DONATELLOS_TECHNIQUE,
        CostKeyword::JumpStart => names::RADICAL_IDEA,
        CostKeyword::Mayhem => names::ELECTROS_BOLT,
        CostKeyword::Freerunning => names::EAGLE_VISION,
        CostKeyword::Prowl => names::LATCHKEY_FAERIE,
        CostKeyword::BeamMeUp { .. } => names::OPEN_COMMUNICATIONS,
    }
}

#[test]
fn a_generated_scenario_pays_each_keywords_cost() {
    for wanted in CostKeyword::ALL {
        let def = CARDS.get(card_with(wanted)).unwrap();
        let option = (def.front().casting.iter())
            .position(|option| option.cost_keyword() == Some(wanted))
            .unwrap_or_else(|| panic!("{} prints {wanted:?}", def.name));
        let paid = Castings::only(u8::try_from(option).unwrap());
        let generated = derive::for_card(def);
        assert!(generated.failures.is_empty(), "{:?}", generated.failures);
        let pays = generated.scenarios.iter().any(|scenario| {
            scenario.actions.iter().any(|action| {
                matches!(action, Action::Cast { player: P0, card, costs, .. }
                    if *card == def.name && *costs == paid)
            })
        });
        assert!(
            pays,
            "no generated scenario casts {} for {wanted:?}",
            def.name
        );
    }
}
