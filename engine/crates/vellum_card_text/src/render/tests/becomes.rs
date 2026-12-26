//! What a permanent becomes, has and gains, worded as cards print it.

use super::one_face;
use crate::continuous::{LayerSpec, Modification, RuleChange, When};
use crate::definition::Face;
use crate::effect::{Objects, Players};
use crate::prelude::{Ability, Duration, modify, permanents, sequence, target, whenever_attacks};
use crate::render::render;
use crate::target::TargetSpec;
use crate::{Amount, Colors, Filter, Governed, Keywords, Subtype, Types};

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

/// Harmonious Emergence.
#[test]
fn an_enchanted_land_that_replaces_its_destruction() {
    use crate::continuous::Replacement;
    use crate::effect::build::{sacrifice, that_card, this};
    use crate::{Colors, Subtype, Subtypes};
    static AURA: [Ability; 3] = [
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                BASE,
                Modification::SetColors(Colors::GREEN),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
            ],
        }),
        Ability::replacing(&Replacement::if_destroyed(Objects::AttachedTo)).effect(&sequence(&[
            sacrifice(this()),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ];
    let face = Box::leak(Box::new([Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&AURA)]));
    assert_eq!(
        render(Box::leak(Box::new(one_face("Test Card", face)))),
        "Enchant land\nEnchanted land is a 3/3 green Spirit creature with vigilance and haste. It's still a land.\n\
         If enchanted land would be destroyed, instead sacrifice this Aura and that land gains indestructible until end of turn."
    );
}

/// Tezzeret, Cruel Machinist.
#[test]
fn a_target_artifact_becomes_a_creature_too_and_cards_are_put_face_down() {
    static FIVE: Amount = Amount::Fixed(5);
    static ABILITIES: [Ability; 2] = [
        Ability::activated(crate::Cost::loyalty(0))
            .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&FIVE, &FIVE),
                    Modification::AddTypes(Types::CREATURE),
                ],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(crate::Cost::loyalty(-7)).effect(&sequence(&[
            crate::prelude::may_choose_hidden(
                Players::You,
                crate::prelude::cards_in(crate::Zone::Hand, &Players::You, Filter::Any),
                crate::Prompt::new(crate::Purpose::Look).any_number(),
            ),
            crate::Effect::put_face_down_as_artifacts(Objects::Those),
        ])),
    ];
    assert_eq!(
        text(Types::PLANESWALKER, &ABILITIES),
        "0: Until your next turn, target artifact becomes a 5/5 creature in addition to its other \
         types.\n−7: Put any number of cards from your hand onto the battlefield face down. \
         They're 5/5 artifact creatures."
    );
}

/// Frogify, listing its changes in the order a drafted definition does.
#[test]
fn an_attached_creature_is_said_once_however_its_changes_are_listed() {
    static FROG: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::LoseAllAbilities,
            Modification::SetTypes(Types::CREATURE),
            Modification::SetColors(Colors::BLUE),
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::SetSubtype(Subtype::Frog),
        ],
    })];
    assert_eq!(
        text(Types::ENCHANTMENT, &FROG),
        "The permanent it's attached to loses all abilities and is a blue Frog creature with \
         base power and toughness 1/1."
    );
}

/// Ferocity of the Wilds and Belle of the Brawl.
#[test]
fn attackers_and_the_others_of_an_attacker_are_named_as_cards_name_them() {
    static WILDS: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Human)),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })];
    static BELLE: [Ability; 1] = [whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Knight),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))];
    assert_eq!(
        text(Types::ENCHANTMENT, &WILDS),
        "Attacking non-Human creatures you control get +1/+0."
    );
    assert_eq!(
        text(Types::CREATURE, &BELLE),
        "Whenever this creature attacks, other Knights you control get +1/+0 until end of turn."
    );
}
