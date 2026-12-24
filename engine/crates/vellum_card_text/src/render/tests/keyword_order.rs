//! The order of keywords, colors and the keyword line.

use crate::characteristics::Keywords;
use crate::definition::{CardDef, Face, card};
use crate::effect::Players;
use crate::filter::Filter;
use crate::mana::mana;
use crate::render::words::keywords;
use crate::render::{mana_text, render};
use crate::{Ability, RuleChange, SpellCost, Types};

static CHEAPER: CardDef = card(
    "Test Reaver",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(2),
        keywords: Keywords::FLYING,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()],
        ..Face::EMPTY
    }],
);

#[test]
fn the_keyword_line_follows_what_changes_the_cost() {
    assert_eq!(
        render(&CHEAPER),
        "This spell costs {1} less to cast.\nFlying"
    );
}

#[test]
fn keyword_pairs_read_in_oracle_order() {
    for (set, expected) in [
        (
            Keywords::HASTE.union(Keywords::TRAMPLE),
            ["trample", "haste"],
        ),
        (
            Keywords::MENACE.union(Keywords::HEXPROOF),
            ["hexproof", "menace"],
        ),
        (
            Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
            ["deathtouch", "lifelink"],
        ),
    ] {
        assert_eq!(keywords(set), expected);
    }
}

#[test]
fn costs_print_colorless_first_and_colors_in_printed_order() {
    for text in ["{5}{R}{G}{W}", "{C}{W}{U}{B}{R}{G}", "{R}{W}"] {
        assert_eq!(mana_text(mana(text)), text);
    }
}
