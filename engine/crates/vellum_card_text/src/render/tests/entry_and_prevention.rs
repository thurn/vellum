//! "Two or more basic lands", which says no "other", and prevention by and to an enchanted
//! creature.

use super::one_face;
use crate::Ability;
use crate::characteristics::{Supertypes, Types};
use crate::continuous::{DamageMatch, Replaced, Replacement, Rewrite};
use crate::definition::{CardDef, Face};
use crate::effect::{Objects, Recipients};
use crate::filter::Filter;
use crate::render::render;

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
