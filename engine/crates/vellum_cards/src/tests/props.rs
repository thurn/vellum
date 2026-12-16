//! Every card's scenarios keep the rule of [`crate::scenario_names`], and every prop card keeps
//! its contract.

use vellum_engine::card::CardDef;

use crate::{CARDS, props, scenario_names};

fn card(name: &str) -> &'static CardDef {
    CARDS
        .get(name)
        .unwrap_or_else(|| panic!("{name} is not a card"))
}

#[test]
fn scenarios_name_only_their_card_its_tokens_basic_lands_and_props() {
    let generated = crate::derive::all().iter().copied();
    let failures: Vec<String> = crate::scenarios()
        .iter()
        .copied()
        .chain(crate::library::by_card())
        .chain(generated)
        .flat_map(|(name, scenarios)| scenario_names::problems(name, scenarios))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Two scenarios of one card with the same name collide: the `oracle` listing and the release
/// train key each scenario by card and name, so a copy (for example one in the card's own file
/// and one in a shared library file) shows up as a duplicate check, and a copy with different
/// inputs would block a train.
#[test]
fn no_card_has_two_scenarios_with_one_name() {
    use std::collections::BTreeMap;

    let generated = crate::derive::all().iter().copied();
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (card, scenarios) in crate::scenarios()
        .iter()
        .copied()
        .chain(crate::library::by_card())
        .chain(generated)
    {
        for scenario in scenarios {
            *counts.entry((card, scenario.name)).or_default() += 1;
        }
    }
    let failures: Vec<String> = counts
        .into_iter()
        .filter(|&(_, n)| n > 1)
        .map(|((card, name), n)| {
            format!(
                "{card}: {n} scenarios are named \"{name}\". Keep the one in the card's own \
                 file and delete the others, or rename them."
            )
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Each prop's card has exactly what its contract says, so a scenario can rely on the contract
/// and a reader never needs to know which card fills the role. A contract that says `""` for
/// its text is held to a card with no rules text beyond its keywords.
#[test]
fn every_prop_card_keeps_its_contract() {
    use vellum_card::SubtypeWords;

    use crate::props::Stats;

    let mut failures = Vec::new();
    for prop in props::ALL {
        let face = card(prop.card).front();
        let stats = match (face.power, face.toughness, face.loyalty) {
            (Some(power), Some(toughness), _) => Stats::Creature { power, toughness },
            (_, _, Some(loyalty)) => Stats::Planeswalker { loyalty },
            _ => Stats::None,
        };
        let textless = face.abilities.is_empty()
            && face.casting.is_empty()
            && face.additional_cost.is_empty()
            && face.grants.is_empty();
        let checks = [
            ("cost", face.cost == prop.cost),
            ("types", face.types == prop.types),
            (
                "subtypes",
                face.subtypes == SubtypeWords::new(prop.subtypes),
            ),
            ("stats", stats == prop.stats),
            ("keywords", face.keywords == prop.keywords),
            ("text", textless == prop.text.is_empty()),
        ];
        for (what, kept) in checks {
            if !kept {
                failures.push(format!(
                    "{}: its {what} differs from its contract: {face:?}",
                    prop.card
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
