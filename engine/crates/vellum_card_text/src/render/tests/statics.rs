//! Static abilities with a condition, and what several permanents are at once.

use crate::continuous::{Governed, LayerSpec, Modification, PermanentRule, RuleChange, When};
use crate::definition::{CardDef, Face, card};
use crate::effect::{Amount, Comparison, Condition, Objects, Players, Span, Tally};
use crate::ids::Zone;
use crate::render::{render, render_ability};
use crate::{Ability, Colors, CounterKind, Filter, Subtype, Types};

const fn at_least(amount: Amount, n: u8) -> Condition {
    Condition::Compare(amount, Comparison::AtLeast, Amount::Fixed(n))
}

#[test]
fn an_artifact_that_becomes_a_creature_says_both_types() {
    static BY_COUNTERS: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(at_least(
            Amount::Counters(Objects::This, CounterKind::Fire),
            3,
        )),
        modifications: &[Modification::AddTypes(Types::CREATURE)],
    };
    static BY_TURN: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(at_least(
            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            2,
        )),
        modifications: &[Modification::AddTypes(Types::CREATURE)],
    };
    static ARTIFACT: CardDef = card(
        "Test Engine",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::static_ability(&BY_COUNTERS),
            Ability::static_ability(&BY_TURN),
        ])],
    );
    assert_eq!(
        render(&ARTIFACT),
        "As long as this artifact has three or more fire counters on it, it's an artifact \
         creature.\n\
         As long as you've drawn two or more cards this turn, this artifact is an artifact \
         creature."
    );
}

#[test]
fn several_permanents_take_plural_types() {
    static LANDS: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::ARTIFACT),
        },
        condition: None,
        modifications: &[Modification::AddTypes(Types::LAND)],
    };
    static ELVES: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        },
        condition: None,
        modifications: &[Modification::AddSubtype(Subtype::Elf)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&LANDS)),
        "All artifacts are lands in addition to their other types."
    );
    assert_eq!(
        render_ability(&Ability::static_ability(&ELVES)),
        "All creatures are Elves in addition to their other types."
    );
}

/// A ban on attacking under [`Condition::IsExtraTurn`] says "during extra turns" after it, not "as
/// long as it's an extra turn" before it.
#[test]
fn a_ban_on_attacking_in_extra_turns_says_during() {
    static BANNED: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::IsExtraTurn);
    assert_eq!(
        render_ability(&BANNED),
        "This permanent can't attack during extra turns."
    );
}

/// Exquisite Firecraft's condition comes first, and Gaea's Revenge names the spells and the sources
/// of abilities apart.
#[test]
fn a_conditional_ban_on_countering_says_if_and_a_source_ban_names_spells_and_sources() {
    static UNCOUNTERABLE: Ability = Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Counter(Objects::This),
        when: When::Never,
    })
    .only_if(&vellum_card::prelude::spell_mastery());
    static NONGREEN: Ability = Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::TargetedBySource(
            Objects::This,
            Filter::Not(&Filter::Colors(Colors::GREEN)),
        ),
        when: When::Never,
    });
    assert_eq!(
        render_ability(&UNCOUNTERABLE),
        "If there are two or more instant and/or sorcery cards in your graveyard, this permanent \
         can't be countered."
    );
    assert_eq!(
        render_ability(&NONGREEN),
        "This permanent can't be the target of nongreen spells or abilities from nongreen sources."
    );
}

/// Gate Smasher names what it can be attached to.
#[test]
fn a_limit_on_what_an_equipment_can_be_attached_to_names_the_creatures() {
    static LIMITED: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: Objects::This,
            rule: PermanentRule::AttachedOnlyTo(&Filter::All(&[
                Filter::Types(Types::CREATURE),
                vellum_card::prelude::toughness_at_least(4),
            ])),
        },
        when: When::AsUsual,
    });
    assert_eq!(
        render_ability(&LIMITED),
        "This permanent can be attached only to a creature with toughness 4 or greater."
    );
}

/// Ward of Bones: the bans for further card types are one sentence, and the ban on lands is a
/// paragraph of its own.
#[test]
fn bans_for_further_types_say_that_the_same_is_true() {
    const fn ban(types: Types, what: Governed) -> RuleChange {
        RuleChange {
            players: Players::OpponentsControllingMore(types),
            what,
            when: When::Never,
        }
    }
    const fn spells(types: Types) -> RuleChange {
        ban(types, Governed::CastSpells(Filter::Types(types)))
    }
    static FACES: &[Face] = &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::rule_change(&const { spells(Types::CREATURE) }),
        Ability::rule_change(&const { spells(Types::ARTIFACT) }),
        Ability::rule_change(&const { spells(Types::ENCHANTMENT) }),
        Ability::rule_change(&const { ban(Types::LAND, Governed::PlayLands) }),
    ])];
    assert_eq!(
        render(&card("Test", FACES)),
        "Each opponent who controls more creatures than you can't cast creature spells. The same is \
         true for artifacts and enchantments.\nEach opponent who controls more lands than you can't \
         play lands."
    );
}

/// Species 8472's ban names the sources of the abilities, and Quark's is about what you control.
#[test]
fn bans_on_abilities_of_some_sources_and_on_sacrifices_say_whose() {
    static SHIELD: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedByOpponentsAbilities {
            objects: Objects::This,
            sources: Filter::Types(Types::ARTIFACT),
        },
        when: When::Never,
    });
    static KEPT: Ability =
        Ability::rule_change(&vellum_card::prelude::you_cant_sacrifice(Filter::All(&[
            Filter::Subtype(Subtype::Treasure),
            Filter::Token,
            Filter::Whose(&Players::You),
        ])));
    assert_eq!(
        render_ability(&SHIELD),
        "This permanent can't be the target of abilities from artifact sources your opponents \
         control."
    );
    assert_eq!(
        render_ability(&KEPT),
        "You can't sacrifice Treasure tokens."
    );
}

#[test]
fn what_becomes_an_equipment_gives_its_bonus_to_the_equipped_creature() {
    static TREASURES: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Subtype(Subtype::Treasure),
        },
        condition: None,
        modifications: &[
            Modification::AddSubtype(Subtype::Equipment),
            Modification::grant(0),
        ],
    };
    static BONUS: LayerSpec = LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    };
    static CARD: CardDef = card(
        "Test Gemcutter",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::static_ability(&TREASURES)])
            .grants(&[Ability::static_ability(&BONUS)])],
    );
    let said = render(&CARD);
    assert!(said.contains("\"Equipped creature gets +2/+0.\""), "{said}");
}

#[test]
fn granted_unleash_is_one_keyword() {
    static DOGS: LayerSpec = LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Subtype(Subtype::Dog),
        },
        condition: None,
        modifications: &[Modification::grant(0), Modification::grant(1)],
    };
    static CARD: CardDef = card(
        "Test Hound",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::static_ability(&DOGS)])
            .grants(&Ability::UNLEASH)],
    );
    let said = render(&CARD);
    assert!(said.ends_with("have unleash."), "{said}");
}

/// The last clause of The Master, Multiplied.
#[test]
fn tokens_are_kept_from_their_controllers_triggers() {
    static KEPT: CardDef = card(
        "Test Keeper",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::ProtectTokensFromOwnTriggers,
                when: When::AsUsual,
            })])],
    );
    assert_eq!(
        render(&KEPT),
        "Triggered abilities you control can't cause you to sacrifice or exile creature tokens \
         you control."
    );
}

/// Artifact Ward's ban stops everyone's abilities, and Undertow names one landwalk.
#[test]
fn bans_on_everyones_abilities_and_an_ignored_landwalk_say_so() {
    static WARD: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedByAbilities {
            objects: Objects::AttachedTo,
            sources: &Filter::Types(Types::ARTIFACT),
        },
        when: When::Never,
    });
    static UNDERTOW: Ability = Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(vellum_card::Keywords::ISLANDWALK),
        when: When::AsUsual,
    });
    assert_eq!(
        render_ability(&WARD),
        "The permanent it's attached to can't be the target of abilities from artifact sources."
    );
    assert_eq!(
        render_ability(&UNDERTOW),
        "Creatures with islandwalk can be blocked as though they didn't have islandwalk."
    );
}
