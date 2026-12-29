//! Parts of one effect that Oracle text says together, and the words around them, each as a card
//! prints them.

use super::one_face;
use crate::ChosenKind;
use crate::continuous::{BlockedBy, LayerSpec, Modification, Replacement, RuleChange, When};
use crate::definition::{CardDef, Face, card};
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::phrases::{blocked_by, when_enters, when_leaves};
use crate::prelude::{
    Ability, Duration, change_rule, controller_of, create_tokens, creature, deal_damage_to, draw,
    gain_life, modify, permanents, sequence, target, this, you, yours,
};
use crate::render::render;
use crate::target::TargetSpec;
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{
    Colors, CounterKind, Filter, Governed, Keywords, ManaColor, ManaSet, Subtype, Subtypes,
    Supertypes, TurnStep, Types,
};

/// The rules text of a face of `types` with `abilities`, and one mana ability to grant.
fn text(types: Types, abilities: &'static [Ability]) -> String {
    static GRANTS: [Ability; 1] = [Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))];
    let face = Box::leak(Box::new([Face::EMPTY
        .types(types)
        .abilities(abilities)
        .grants(&GRANTS)]));
    render(Box::leak(Box::new(one_face("Test Card", face))))
}

const ONE: Amount = Amount::Fixed(1);
const SPIDER_HERO: [Modification; 3] = [
    Modification::AddSupertypes(Supertypes::LEGENDARY),
    Modification::AddSubtype(Subtype::Spider),
    Modification::AddSubtype(Subtype::Hero),
];

/// Living Brain, Mechanical Marvel.
#[test]
fn an_artifact_creature_with_base_power_keeps_its_types_without_saying_so() {
    static ABILITIES: [Ability; 1] = [Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::EndOfTurn,
        ))];
    assert_eq!(
        text(Types::INSTANT, &ABILITIES),
        "Target artifact becomes an artifact creature with base power and toughness 3/3 until \
         end of turn."
    );
}

/// Spider-Suit, the second chapter of Origin of Spider-Man, and the same of several creatures.
#[test]
fn several_added_types_are_one_phrase() {
    static SUIT: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2), SPIDER_HERO[1], SPIDER_HERO[2]],
    })];
    static ORIGIN: [Ability; 1] = [Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(target(), &SPIDER_HERO, Duration::Indefinite))];
    static TEAM: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: None,
        modifications: &SPIDER_HERO,
    })];
    assert_eq!(
        text(Types::CREATURE, &SUIT),
        "This creature gets +2/+2 and is a Spider Hero in addition to its other types."
    );
    assert_eq!(
        text(Types::SORCERY, &ORIGIN),
        "Target creature becomes a legendary Spider Hero in addition to its other types."
    );
    assert_eq!(
        text(Types::ENCHANTMENT, &TEAM),
        "Creatures you control are legendary Spider Heroes in addition to their other types."
    );
}

/// Spider-Man No More.
#[test]
fn a_set_type_with_base_power_is_followed_by_the_abilities_it_leaves() {
    static ABILITIES: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::SetSubtype(Subtype::Citizen),
            Modification::SetBasePt(&ONE, &ONE),
            Modification::LoseAllAbilities,
            Modification::AddKeywords(Keywords::DEFENDER),
        ],
    })];
    let said = text(Types::ENCHANTMENT, &ABILITIES);
    let (_, predicate) = said.split_once(" is ").expect("a subject and a verb");
    assert_eq!(
        predicate,
        "a Citizen with base power and toughness 1/1. It has defender and loses all other \
         abilities."
    );
}

/// Hydro-Man, Fluid Felon.
#[test]
fn a_duration_leads_a_quoted_ability_and_a_named_creature_is_it() {
    static ABILITIES: [Ability; 2] = [
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .only_if(&Condition::Is(
                Objects::This,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::Untap(this()),
            modify(
                this(),
                &[Modification::SetTypes(Types::LAND), Modification::grant(0)],
                Duration::UntilYourNextTurn,
            ),
        ])),
    ];
    assert_eq!(
        text(Types::CREATURE, &ABILITIES),
        "Whenever you cast a blue spell, if this creature is a creature, it gets +1/+1 until \
         end of turn.\nAt the beginning of your end step, untap this creature. Until your next \
         turn, it becomes a land and gains \"{T}: Add {U}.\""
    );
}

/// Wall Crawl.
#[test]
fn a_bonus_and_a_rule_about_the_same_creatures_are_one_sentence() {
    static TOKEN: CardDef = card(
        "Spider Token",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .subtypes(Subtypes::of(&[Subtype::Spider]))
            .colors(Colors::GREEN)
            .power_toughness(1, 1)],
    );
    const SPIDERS: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Spider), yours()]));
    static ABILITIES: [Ability; 3] = [
        when_enters(&sequence(&[
            create_tokens(you(), &TOKEN, 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&SPIDERS),
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: SPIDERS,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&blocked_by(
            SPIDERS,
            BlockedBy::Matching(&Filter::Keywords(Keywords::DEFENDER)),
        ))
        .in_paragraph_before(),
    ];
    assert_eq!(
        text(Types::ENCHANTMENT, &ABILITIES),
        "When this enchantment enters, create a 1/1 green Spider creature token, then you gain 1 life for each Spider \
         you control.\nSpiders you control get +1/+1 and can't be blocked by creatures with \
         defender."
    );
}

/// Madame Web, Clairvoyant, and the last ability of Spider-Ham, Peter Porker.
#[test]
fn every_kind_that_a_static_ability_is_about_is_joined_with_and() {
    static ABILITIES: [Ability; 2] = [
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Spider),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Spider),
                    Filter::Subtype(Subtype::Mouse),
                    Filter::Subtype(Subtype::Wolf),
                ]),
                yours(),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ];
    assert_eq!(
        text(Types::CREATURE, &ABILITIES),
        "You may cast Spider spells and noncreature spells from the top of your library.\nOther \
         Spiders, Mice, and Wolves you control get +1/+1."
    );
}

/// Shriek, Treblemaker and Cheering Crowd, whose main phase is each player's.
#[test]
fn a_precombat_main_phase_is_the_first_main_phase() {
    static ABILITIES: [Ability; 2] = [
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::EachPlayer))
            .effect(&draw(Players::ThatPlayer, 1)),
    ];
    assert_eq!(
        text(Types::CREATURE, &ABILITIES),
        "At the beginning of your first main phase, draw a card.\nAt the beginning of each \
         player's first main phase, that player draws a card."
    );
}

/// The rest of Shriek, Treblemaker: a creature that can't block, and the player whose creature
/// died. The controller of a creature that may be anyone's stays "its controller".
#[test]
fn a_dead_creatures_controller_is_that_player_only_when_the_trigger_names_a_player() {
    static ABILITIES: [Ability; 3] = [
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ))
        .effect(&deal_damage_to(controller_of(Objects::TriggeredOn), 1)),
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, Subject::A(creature())))
            .effect(&gain_life(controller_of(Objects::TriggeredOn), 1)),
    ];
    assert_eq!(
        text(Types::CREATURE, &ABILITIES),
        "When this creature enters, target creature can't block this turn.\nWhenever a creature \
         an opponent controls dies, this creature deals 1 damage to that player.\nWhenever a \
         creature dies, its controller gains 1 life."
    );
}

/// Multiversal Passage.
#[test]
fn a_choice_and_a_payment_as_a_land_enters_are_one_paragraph() {
    static ABILITIES: [Ability; 2] = [
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)).in_paragraph_before(),
    ];
    assert_eq!(
        text(Types::LAND, &ABILITIES),
        "As this land enters, choose a basic land type. Then you may pay 2 life. If you don't, \
         it enters tapped."
    );
}

/// Selfless Police Captain.
#[test]
fn a_permanent_that_left_puts_its_counters_on_a_target() {
    static ABILITIES: [Ability; 1] = [when_leaves(&Effect::AddCounters {
        objects: target(),
        kind: CounterKind::PlusOne,
        count: Amount::Counters(Objects::This, CounterKind::PlusOne),
    })
    .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))];
    assert_eq!(
        text(Types::CREATURE, &ABILITIES),
        "When this creature leaves the battlefield, put its +1/+1 counters on target creature \
         you control."
    );
}

/// Azorius Keyrune, and Awakener Druid's effect on a target Forest.
#[test]
fn a_permanent_that_becomes_a_new_creature_type_is_one_sentence() {
    static KEYRUNE: [Ability; 1] = [Ability::spell().effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::SetColors(Colors::WHITE.union(Colors::BLUE)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            Modification::SetSubtype(Subtype::Bird),
        ],
        Duration::EndOfTurn,
    ))];
    static DRUID: [Ability; 1] = [Ability::spell()
        .target(&TargetSpec::permanent(Filter::Subtype(Subtype::Forest)))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(5)),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Treefolk),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
        ]))];
    assert_eq!(
        text(Types::ARTIFACT, &KEYRUNE),
        "This artifact becomes a 2/2 white and blue Bird artifact creature with flying until \
         end of turn."
    );
    assert_eq!(
        text(Types::INSTANT, &DRUID),
        "Target Forest becomes a 4/5 Treefolk creature until end of turn. It's still a land."
    );
}

/// Starting Town.
#[test]
fn a_land_says_on_which_turns_it_enters_untapped() {
    static ABILITIES: [Ability; 1] = [Ability::replacing(&Replacement::ENTERS_TAPPED)
        .only_if(&Condition::NOT_IN_YOUR_FIRST_THREE_TURNS)];
    assert_eq!(
        text(Types::LAND, &ABILITIES),
        "This land enters tapped unless it's your first, second, or third turn of the game."
    );
}

/// Keranos, God of Storms.
#[test]
fn compulsory_first_draw_branches_merge_into_one_paragraph() {
    use crate::prelude::{deal_damage_to_any_target, land, nonland};
    static ABILITIES: [Ability; 2] = [
        Ability::triggered(&Trigger::of(
            TriggerEvent::RevealFirstDrawOnYourTurn,
            Subject::A(land()),
        ))
        .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::RevealFirstDrawOnYourTurn,
            Subject::A(nonland()),
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3)),
    ];
    assert_eq!(
        text(Types::ENCHANTMENT, &ABILITIES),
        "Reveal the first card you draw on each of your turns. Whenever you reveal a land card \
         this way, draw a card. Whenever you reveal a nonland card this way, this enchantment \
         deals 3 damage to any target."
    );
}

#[test]
fn noncreature_artifact_self_animation_says_pt_inline_and_creature_keeps_base_pt() {
    static ABILITIES: [Ability; 1] =
        [
            Ability::activated(crate::Cost::mana(crate::mana::mana("{4}"))).effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::EndOfTurn,
            )),
        ];
    assert_eq!(
        text(Types::ARTIFACT, &ABILITIES),
        "{4}: This artifact becomes a 4/4 artifact creature until end of turn."
    );
    assert_eq!(
        text(Types::ARTIFACT.union(Types::CREATURE), &ABILITIES),
        "{4}: This creature becomes an artifact creature with base power and toughness 4/4 until \
         end of turn."
    );
}

#[test]
fn plural_noncreature_artifact_animation_drops_each_and_joins_granted_keyword_with_keywords() {
    use crate::prelude::{
        Filter, Keywords, LayerSpec, Players, TargetKind, TargetSpec, permanents,
    };
    static MANY_TARGETS: TargetSpec = TargetSpec::up_to(
        u8::MAX,
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Whose(&Players::You),
        ]),
    );
    static ANIMATE_ABILITIES: [Ability; 2] = [
        Ability::triggered(&Trigger::ENTERS)
            .target(&MANY_TARGETS)
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::Indefinite,
            )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::grant(0),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
            ],
        }),
    ];
    static GRANTS: [Ability; 1] = [Ability::MELEE];
    static FACES: [Face; 1] = [Face::EMPTY
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .abilities(&ANIMATE_ABILITIES)
        .grants(&GRANTS)];
    let rendered = render(&super::one_face("Test Titan", &FACES));
    assert!(
        rendered.contains(
            "any number of target noncreature artifacts you control become 3/3 artifact creatures."
        ),
        "{rendered}"
    );
    assert!(
        rendered.contains("Artifact creatures you control have melee, trample, and haste."),
        "{rendered}"
    );
}
