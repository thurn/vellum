//! What a permanent becomes, has and gains, worded as cards print it.

use super::one_face;
use crate::continuous::{LayerSpec, Modification, RuleChange, When};
use crate::definition::Face;
use crate::effect::Effect;
use crate::effect::{Objects, Players};
use crate::prelude::{
    Ability, Duration, attach, modify, permanents, sequence, target, this, those, when_enters,
};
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

/// Ferocity of the Wilds, whose filter names the excluded subtype first.
#[test]
fn an_excluded_subtype_follows_attacking() {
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
    assert_eq!(
        text(Types::ENCHANTMENT, &WILDS),
        "Attacking non-Human creatures you control get +1/+0."
    );
}

/// Cloudform and Rageform, whose static ability speaks of an enchanted creature though the card
/// is no Aura.
#[test]
fn an_enchantment_becomes_an_aura_with_the_enchant_ability_it_grants_itself() {
    static FORM: [Ability; 2] = [
        when_enters(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Aura),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
            Effect::manifest_top(&Players::You, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ];
    static ENCHANT: [Ability; 1] = [Ability::spell().target(&TargetSpec::creature())];
    let face = Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&FORM)
        .grants(&ENCHANT);
    let faces = Box::leak(Box::new([face]));
    let text = render(Box::leak(Box::new(one_face("Test Form", faces))));
    assert!(
        text.contains("it becomes an Aura with enchant creature. Manifest the top card of your"),
        "{text}"
    );
    assert!(
        text.contains("Enchanted creature has double strike."),
        "{text}"
    );
}

#[test]
fn a_creature_that_loses_the_ability_and_becomes_an_aura_says_so_of_this_ability() {
    static LEECH: [Ability; 1] = [
        Ability::activated(crate::Cost::mana(crate::mana::mana("{1}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    this(),
                    crate::phrases::LOSES_THIS_AND_BECOMES_AURA,
                    Duration::Indefinite,
                ),
                attach(this(), target()),
                Effect::Keyword(&crate::KeywordEffect::MayPayToEnd(
                    &crate::RuleChange::ended_for(crate::mana::mana("{2}")),
                )),
            ])),
    ];
    static ENCHANT: [Ability; 1] = [Ability::spell().target(&TargetSpec::creature())];
    let face = Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&LEECH)
        .grants(&ENCHANT);
    let faces = Box::leak(Box::new([face]));
    let text = render(Box::leak(Box::new(one_face("Test Leech", faces))));
    assert!(
        text.contains(
            "This creature loses this ability and becomes an Aura enchantment with enchant \
             creature. Attach it to target creature. You may pay {2} to end this effect."
        ),
        "{text}"
    );
}

/// Dance of the Skywise.
#[test]
fn a_creature_that_becomes_two_other_types_keeps_its_color_and_size_in_one_phrase() {
    static FOUR: Amount = Amount::Fixed(4);
    static ABILITIES: [Ability; 1] =
        [
            Ability::activated(crate::Cost::mana(crate::mana::mana("{1}")))
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[
                        Modification::SetColors(Colors::BLUE),
                        Modification::SetSubtype(Subtype::Dragon),
                        Modification::AddSubtype(Subtype::Illusion),
                        Modification::LoseAllAbilities,
                        Modification::SetBasePt(&FOUR, &FOUR),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                )),
        ];
    let said = text(Types::CREATURE, &ABILITIES);
    assert!(
        said.ends_with(
            "Until end of turn, target creature becomes a blue Dragon Illusion with base power \
             and toughness 4/4, loses all abilities, and gains flying."
        ),
        "{said}"
    );
}

/// Myth Realized.
#[test]
fn an_enchantment_that_becomes_a_creature_gains_its_size_last() {
    use crate::CounterKind;
    static LORE: Amount = Amount::Counters(Objects::This, CounterKind::Lore);
    static ABILITIES: [Ability; 1] =
        [
            Ability::activated(crate::Cost::mana(crate::mana::mana("{1}"))).effect(&modify(
                this(),
                &[
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Monk),
                    Modification::AddSubtype(Subtype::Avatar),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            )),
        ];
    static SIZE: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetBasePt(&LORE, &LORE)],
    })];
    let face = Box::leak(Box::new([Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&ABILITIES)
        .grants(&SIZE)]));
    let said = render(Box::leak(Box::new(one_face("Test Card", face))));
    assert!(
        said.ends_with(
            "Until end of turn, this enchantment becomes a Monk Avatar creature in addition to \
             its other types and gains \"This creature's power and toughness are each equal to \
             the number of lore counters on it.\""
        ),
        "{said}"
    );
}

/// Corrupted Zendikon: the land it makes a creature is still a land, and it "dies".
#[test]
fn an_aura_that_makes_its_land_a_creature_says_so_and_the_land_dies() {
    use crate::effect::build::{return_to_hand, that_card};
    use crate::{Colors, Subject, Subtype, Subtypes, Trigger, TriggerEvent};
    static DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::AttachedTo);
    static AURA: [Ability; 3] = [
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                BASE,
                Modification::SetColors(Colors::BLACK),
                Modification::AddSubtype(Subtype::Ooze),
            ],
        }),
        Ability::triggered(&DIES).effect(&return_to_hand(that_card())),
    ];
    let face = Box::leak(Box::new([Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&AURA)]));
    let said = render(Box::leak(Box::new(one_face("Test Card", face))));
    assert!(
        said.starts_with(
            "Enchant land\nEnchanted land is a 3/3 black Ooze creature. It's still a land.\n\
             When enchanted land dies, "
        ),
        "{said}"
    );
}

/// Tezzeret's Touch: an artifact made a creature is still "put into a graveyard".
#[test]
fn an_artifact_made_a_creature_is_still_put_into_a_graveyard() {
    use crate::effect::build::{return_to_hand, that_card};
    use crate::{Subject, Subtype, Subtypes, Trigger, TriggerEvent};
    static DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::AttachedTo);
    static AURA: [Ability; 3] = [
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddTypes(Types::CREATURE), BASE],
        }),
        Ability::triggered(&DIES).effect(&return_to_hand(that_card())),
    ];
    let face = Box::leak(Box::new([Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&AURA)]));
    let said = render(Box::leak(Box::new(one_face("Test Card", face))));
    assert!(
        said.contains("When enchanted artifact is put into a graveyard, "),
        "{said}"
    );
}
