//! The sacrifices of card types in an order that a player chooses
//! ([`crate::ChoiceEffect::SacrificeInChosenOrder`]).

use super::words::list;
use crate::Types;

/// "Choose an order for artifacts, creatures, and lands. Each player sacrifices one permanent
/// of their choice of the first type, ...".
pub(super) fn sacrifices_in_order(players: &str, types: Types) -> String {
    let named: Vec<String> = [
        (Types::ARTIFACT, "artifacts"),
        (Types::CREATURE, "creatures"),
        (Types::ENCHANTMENT, "enchantments"),
        (Types::LAND, "lands"),
        (Types::PLANESWALKER, "planeswalkers"),
        (Types::BATTLE, "battles"),
    ]
    .into_iter()
    .filter(|&(each, _)| types.intersects(each))
    .map(|(_, name)| name.to_owned())
    .collect();
    let steps: Vec<String> = [
        ("one permanent", "first"),
        ("two", "second"),
        ("three", "third"),
        ("four", "fourth"),
        ("five", "fifth"),
        ("six", "sixth"),
    ]
    .into_iter()
    .take(named.len())
    .map(|(count, nth)| format!("sacrifices {count} of their choice of the {nth} type"))
    .collect();
    let (last, before) = steps.split_last().expect("at least two types");
    format!(
        "choose an order for {}. {players} {}, then {last}",
        list(&named, "and"),
        before.join(", ")
    )
}
