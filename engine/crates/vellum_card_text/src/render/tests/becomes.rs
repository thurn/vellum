//! What a permanent becomes, has and gains, worded as cards print it.

use super::one_face;
use crate::continuous::{LayerSpec, Modification, RuleChange, When};
use crate::definition::Face;
use crate::effect::{Objects, Players};
use crate::prelude::{Ability, Duration, modify, sequence, target};
use crate::render::render;
use crate::target::TargetSpec;
use crate::{Amount, Filter, Governed, Keywords, Types};

fn text(types: Types, abilities: &'static [Ability]) -> String {
    let face = Box::leak(Box::new([Face::EMPTY.types(types).abilities(abilities)]));
    render(Box::leak(Box::new(one_face("Test Card", face))))
}

const THREE: Amount = Amount::Fixed(3);
const BASE: Modification = Modification::SetBasePt(&THREE, &THREE);

/// Animate Land and Vivify.
#[test]
fn a_target_land_that_becomes_a_creature_is_still_a_land() {
    static ALONE: [Ability; 1] = [Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
        .effect(&modify(
            target(),
            &[BASE, Modification::AddTypes(Types::CREATURE)],
            Duration::EndOfTurn,
        ))];
    static FOLLOWED: [Ability; 1] = [Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
        .effect(&sequence(&[
            modify(
                target(),
                &[BASE, Modification::AddTypes(Types::CREATURE)],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
        ]))];
    assert_eq!(
        text(Types::INSTANT, &ALONE),
        "Target land becomes a 3/3 creature that's still a land until end of turn."
    );
    assert_eq!(
        text(Types::INSTANT, &FOLLOWED),
        "Target land becomes a 3/3 creature until end of turn. It's still a land."
    );
}

/// Whispersilk Cloak and Inkfathom Infiltrator.
#[test]
fn two_halves_of_a_sentence_name_the_object_once() {
    static CLOAK: [Ability; 2] = [
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        })
        .in_paragraph_before(),
    ];
    assert_eq!(
        text(Types::ARTIFACT, &CLOAK),
        "The permanent it's attached to can't be blocked and has shroud."
    );
}

/// Chariot of Victory.
#[test]
fn keywords_given_one_by_one_are_one_list_in_their_order() {
    static ABILITIES: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })];
    assert_eq!(
        text(Types::ARTIFACT, &ABILITIES),
        "The permanent it's attached to has first strike, trample, and haste."
    );
}

/// Shay Cormac: consecutive keyword, protection, and ward losses share one verb in order.
#[test]
fn losing_keywords_protection_and_ward_are_one_list_in_order() {
    static ABILITIES: [Ability; 1] =
        [
            Ability::activated(vellum_card::Cost::NONE).effect(
                &vellum_card::effect::build::modify(
                    vellum_card::effect::build::permanents(vellum_card::Filter::Whose(
                        &vellum_card::Players::EachOpponent,
                    )),
                    &[
                        Modification::LoseKeywords(
                            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                        ),
                        Modification::LoseProtection,
                        Modification::LoseKeywords(Keywords::SHROUD),
                        Modification::LoseWard,
                    ],
                    vellum_card::Duration::EndOfTurn,
                ),
            ),
        ];
    assert_eq!(
        text(Types::CREATURE, &ABILITIES),
        "{0}: Permanents your opponents control lose hexproof, indestructible, protection, shroud, and ward until end of turn."
    );
}
