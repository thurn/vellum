//! "Two or more basic lands", which says no "other", prevention by and to an enchanted
//! creature, some of the damage to an equipped one, and damage that is greater for a turn.

use super::one_face;
use crate::characteristics::{Subtype, Subtypes, Supertypes, Types};
use crate::continuous::{DamageMatch, Duration, Replaced, Replacement, Rewrite};
use crate::definition::{CardDef, Face};
use crate::effect::{Effect, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::render::render;
use crate::{Ability, Amount, Zone};

#[test]
fn a_count_of_basic_lands_does_not_say_other() {
    static BASIC: [Filter; 2] = [
        Filter::Types(Types::LAND),
        Filter::Supertypes(Supertypes::BASIC),
    ];
    static LAND: CardDef = one_face(
        "Canopy Vista",
        &[Face::EMPTY
            .types(Types::LAND)
            .abilities(&[Ability::replacing(
                &Replacement::enters_tapped_unless_you_control(2, &Filter::All(&BASIC)),
            )])],
    );
    assert_eq!(
        render(&LAND),
        "This land enters tapped unless you control two or more basic lands."
    );
}

#[test]
fn prevention_of_the_damage_the_enchanted_creature_deals() {
    static BY: Replacement = Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::OneOf(&Objects::AttachedTo),
            to: None,
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    };
    static TO: Replacement = Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::AttachedTo)),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    };
    static MUZZLE: CardDef = one_face(
        "Muzzle",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::replacing(&BY)])],
    );
    static LIGHT: CardDef = one_face(
        "Heart of Light",
        &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
            Ability::replacing(&TO),
            Ability::replacing(&BY).in_paragraph_before(),
        ])],
    );
    // Neither face is an Aura here, which the renderer says in full.
    assert_eq!(
        render(&MUZZLE),
        "Prevent all damage that would be dealt by the permanent it's attached to."
    );
    assert_eq!(
        render(&LIGHT),
        "Prevent all damage that would be dealt to and dealt by the permanent it's attached to."
    );
}

#[test]
fn some_of_the_damage_to_the_equipped_creature_is_prevented() {
    static TO: Replacement = Replacement::prevents_some_damage(
        &DamageMatch {
            to: Some(Recipients::Permanents(Objects::AttachedTo)),
            ..DamageMatch::ANY
        },
        2,
    );
    static SHIELD: CardDef = one_face(
        "Shield of the Realm",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .subtypes(Subtypes::of(&[Subtype::Equipment]))
            .abilities(&[Ability::replacing(&TO)])],
    );
    assert_eq!(
        render(&SHIELD),
        "If a source would deal damage to equipped creature, prevent 2 of that damage."
    );
}

#[test]
fn a_counted_amount_of_the_damage_to_the_equipped_creature_is_prevented() {
    static YOURS: Objects = Objects::All {
        zone: crate::Zone::Battlefield,
        filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    };
    static TO: Replacement = Replacement::prevents_counted_damage(
        &DamageMatch {
            to: Some(Recipients::Permanents(Objects::AttachedTo)),
            ..DamageMatch::ANY
        },
        &Amount::Count(&YOURS),
    );
    static SHIELD: CardDef = one_face(
        "Counting Shield",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .subtypes(Subtypes::of(&[Subtype::Equipment]))
            .abilities(&[Ability::replacing(&TO)])],
    );
    assert_eq!(
        render(&SHIELD),
        "If a source would deal damage to equipped creature, prevent X of that damage, where X is \
         the number of creatures you control."
    );
}

/// "That much damage plus 2" names the recipient again, as "that much damage plus X" does not.
#[test]
fn a_fixed_addition_for_a_turn_names_the_recipient_again() {
    const fn more(rewrite: Rewrite) -> Effect {
        Effect::ReplaceDamage {
            matching: &DamageMatch::ANY,
            rewrite,
            duration: Duration::EndOfTurn,
        }
    }
    static TWO: CardDef = one_face(
        "Two More",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&more(Rewrite::Plus(2)))])],
    );
    static X: CardDef = one_face(
        "X More",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&more(Rewrite::PlusAmount(&Amount::X)))])],
    );
    assert_eq!(
        render(&TWO),
        "If a source would deal damage to a permanent or player this turn, it deals that much \
         damage plus 2 to that permanent or player instead."
    );
    assert_eq!(
        render(&X),
        "If a source would deal damage to a permanent or player this turn, it deals that much \
         damage plus X instead."
    );
}

#[test]
fn damage_to_a_chosen_player_names_their_permanents_after_them() {
    static DOUBLED: Replacement = Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Both(
                Players::Chosen,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::Chosen),
                },
            )),
            combat: None,
        }),
        rewrite: Rewrite::Multiply(2),
    };
    static NEMESIS: CardDef = one_face(
        "Nemesis",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::replacing(&DOUBLED)])],
    );
    assert_eq!(
        render(&NEMESIS),
        "If a source would deal damage to the chosen player or a permanent they control, it deals \
         double that damage instead."
    );
}
