//! Phrases that Oracle text words as one, beside near misses whose instructions differ and so
//! must not take the same words.

use crate::definition::{CardDef, Face, card};
use crate::effect::build::dig_looking;
use crate::filter::stat::mana_value_at_most;
use crate::prelude::{
    Ability, Amount, Choose, Effect, Filter, LibraryRest, PreventSide, Prevention, PutTo,
    Recipients, Subtype, Supertypes, Taken, TargetSpec, Types, create_tokens, destroy, if_else,
    permanents, prevent_damage, return_to_hand, you,
};
use crate::render::render_ability;
use crate::{Condition, cost::CastingKind};

static CLUE: CardDef = card(
    "Clue Token",
    &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
);

static FOOD: CardDef = card(
    "Food Token",
    &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
);

fn spell(effect: &'static Effect) -> String {
    render_ability(&Ability::spell().effect(effect))
}

/// Healing Grace's shield of three damage from one chosen source, and the same shield against
/// every source.
#[test]
fn a_shield_names_a_chosen_source_only_when_it_has_one() {
    static TARGET: TargetSpec = TargetSpec::any_target();
    const fn shield(from: Option<&'static Filter>) -> Effect {
        prevent_damage(
            Recipients::target(crate::SpecIx::new(0)),
            Prevention::Next(3),
            from,
            PreventSide::To,
            false,
        )
    }
    static CHOSEN: Effect = shield(Some(&Filter::Any));
    static EVERY: Effect = shield(None);
    let said = |effect| render_ability(&Ability::spell().target(&TARGET).effect(effect));
    assert_eq!(
        said(&CHOSEN),
        "Prevent the next 3 damage that would be dealt to any target this turn by a source of \
         your choice."
    );
    assert_eq!(
        said(&EVERY),
        "Prevent the next 3 damage that would be dealt to any target this turn."
    );
}

/// "Except for" lists every subtype left out of all creatures, when there are three or more.
/// Two are said as adjectives.
#[test]
fn creatures_are_excepted_only_from_all_creatures_and_three_or_more_subtypes() {
    static TWO: Effect = return_to_hand(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Merfolk)),
        Filter::Not(&Filter::Subtype(Subtype::Kraken)),
    ])));
    static THREE: Effect = return_to_hand(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Merfolk)),
        Filter::Not(&Filter::Subtype(Subtype::Kraken)),
        Filter::Not(&Filter::Subtype(Subtype::Serpent)),
    ])));
    let three = spell(&THREE);
    assert!(
        three.contains("except for Merfolk, Krakens, and Serpents"),
        "{three}"
    );
    let two = spell(&TWO);
    assert!(two.contains("non-Merfolk"), "{two}");
    assert!(!two.contains("except"), "{two}");
}

/// Kamahl's Druidic Vow lets its player put any number, and either kind or both. A pick that
/// must take them all gives no choice, and a "mana value 3 or less" keeps its own "or".
#[test]
fn an_optional_pick_of_either_kind_says_you_may_and_and_or() {
    const fn pick(up_to: bool) -> Choose {
        static SMALL: Filter =
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]);
        static EITHER: [Filter; 2] = [SMALL, Filter::Types(Types::LAND)];
        Choose {
            count: u8::MAX,
            up_to,
            filter: Filter::AnyOf(&EITHER),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        }
    }
    static MAY: Choose = pick(true);
    static MUST: Choose = pick(false);
    static DIG: Effect = dig_looking(
        you(),
        Amount::X,
        Taken::Choose(&MAY),
        LibraryRest::Graveyard,
    );
    static FORCED: Effect = dig_looking(
        you(),
        Amount::X,
        Taken::Choose(&MUST),
        LibraryRest::Graveyard,
    );
    let may = spell(&DIG);
    assert!(may.contains("You may put any number of"), "{may}");
    assert!(may.contains("3 or less and/or land cards"), "{may}");
    let forced = spell(&FORCED);
    assert!(!forced.contains("may"), "{forced}");
}

/// Urza's Ruinous Blast spares legendary permanents and lands. Without the land exception the
/// legendary one is said alone.
#[test]
fn nonland_permanents_that_are_not_legendary_keep_both_exceptions() {
    static BOTH: Effect = destroy(permanents(Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    ])));
    static LANDS: Effect = destroy(permanents(Filter::Not(&Filter::Types(Types::LAND))));
    assert_eq!(
        spell(&BOTH),
        "Destroy all nonland permanents that aren't legendary."
    );
    assert_eq!(spell(&LANDS), "Destroy all nonland permanents.");
}

/// "Those tokens" are the tokens of the instruction before. A kicked branch that makes others
/// describes them.
#[test]
fn a_kicked_branch_says_those_tokens_only_of_the_same_token() {
    static TWO: Effect = create_tokens(you(), &CLUE, 2);
    static FOUR: Effect = create_tokens(you(), &CLUE, 4);
    static OTHER: Effect = create_tokens(you(), &FOOD, 4);
    static SAME: Effect = if_else(Condition::Paid(CastingKind::Kicker), &FOUR, &TWO);
    static DIFFERENT: Effect = if_else(Condition::Paid(CastingKind::Kicker), &OTHER, &TWO);
    let same = spell(&SAME);
    assert!(
        same.ends_with("create four of those tokens instead."),
        "{same}"
    );
    let different = spell(&DIFFERENT);
    assert!(!different.contains("those tokens"), "{different}");
}
