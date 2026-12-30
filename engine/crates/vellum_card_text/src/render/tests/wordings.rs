//! Amounts an ability calls X, and small clauses, in Oracle wording.

use crate::SpecIx;
use crate::definition::Face;
use crate::prelude::{
    Ability, Amount, CounterKind, Effect, Filter, Governed, LayerSpec, Modification, Objects,
    PlayerRules, Players, Recipients, RuleChange, SpellCost, Subtype, TargetSpec, Trigger, Types,
    When, Wording, Zone, move_counter, sacrifice, sacrifice_chosen, target_player, this,
};
use crate::render::tests::one_face;
use crate::render::{render, render_ability, render_card_filter, render_divided_recipients};

static CREATURES: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
});

/// Essence Harvest says what X is once, after both instructions that read it.
#[test]
fn an_ability_that_calls_its_amount_x_says_what_x_is() {
    static HARVEST: Effect = Effect::Sequence(&[
        Effect::LoseLife {
            player: Players::You,
            amount: CREATURES,
        },
        Effect::GainLife {
            player: Players::You,
            amount: CREATURES,
        },
    ]);
    assert_eq!(
        render_ability(&Ability::spell().where_x().effect(&HARVEST)),
        "You lose X life and you gain X life, where X is the number of creatures you control."
    );
}

/// Akiri, Line-Slinger counts "for each" where power alone rises, unless the card calls it X.
#[test]
fn one_rising_side_counts_for_each() {
    static SLINGER: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(&CREATURES, &Amount::Fixed(0))],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&SLINGER)),
        "This permanent gets +1/+0 for each creature you control."
    );
    assert_eq!(
        render_ability(&Ability::static_ability(&SLINGER).where_x()),
        "This permanent gets +X/+0, where X is the number of creatures you control."
    );
}

/// Seismic Strike's text names what is dealt damage before "equal to".
#[test]
fn counted_damage_names_its_recipient_first() {
    static STRIKE: Effect = Effect::DealDamage {
        to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
        amount: CREATURES,
    };
    static TARGETS: [TargetSpec; 1] = [TargetSpec::creature()];
    let spell = Ability::spell()
        .recipient_first()
        .targeting(&TARGETS)
        .effect(&STRIKE);
    assert_eq!(
        render_ability(&spell),
        "This spell deals damage to target creature equal to the number of creatures you control."
    );
}

/// Ballyrush Banneret names both kinds of spell with "and".
#[test]
fn two_kinds_of_spell_are_joined_with_and() {
    static BANNERET: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Kithkin),
            Filter::Subtype(Subtype::Soldier),
        ]),
        SpellCost::Less(1),
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&BANNERET)),
        "Kithkin spells and Soldier spells you cast cost {1} less to cast."
    );
}

/// Jackalope Herd returns itself, so its trigger happens once.
#[test]
fn an_ability_that_removes_its_source_says_when() {
    static TRIGGER: Trigger = Trigger::casts(Players::You, Filter::Any);
    static LEAVE: Effect = sacrifice(this());
    assert_eq!(
        render_ability(&Ability::triggered(&TRIGGER).effect(&LEAVE)),
        "When you cast a spell, sacrifice this permanent."
    );
}

/// Undercity Upheaval and Lukka, Bound to Ruin divide a total counted as the division is announced,
/// and say so. A triggered ability, like Ureni's, does not.
#[test]
fn a_counted_total_is_read_as_the_division_is_announced() {
    static COUNTERS: Effect = Effect::AddCounters {
        objects: Objects::Target(SpecIx::new(0)),
        kind: crate::CounterKind::PlusOne,
        count: Amount::Divided {
            spec: SpecIx::new(0),
            total: crate::DividedTotal::Of(&CREATURES),
        },
    };
    static TARGETS: TargetSpec = TargetSpec::creature().range(0, u8::MAX);
    let said = "istribute X +1/+1 counters among any number of target creatures, where X is the \
                number of creatures you control";
    for (ability, text) in [
        (Ability::spell(), format!("D{said} as you cast this spell.")),
        (
            Ability::activated(crate::Cost::TAP),
            format!("{{T}}: D{said} as you activate this ability."),
        ),
        (
            Ability::triggered(&Trigger::ENTERS),
            format!("When this permanent enters, d{said}."),
        ),
    ] {
        assert_eq!(
            render_ability(&ability.target(&TARGETS).effect(&COUNTERS)),
            text
        );
    }
}

/// Sole-source combat-damage replacement names the source directly and says "to that player",
/// while a set of sources keeps "a source among".
#[test]
fn damage_replacement_names_sole_source_and_preserves_sets() {
    use crate::prelude::{DamageMatch, Recipients, damage_times};

    static SOLE: Ability = Ability::replacing(&damage_times(
        &const {
            DamageMatch {
                source: Filter::OneOf(&Objects::This),
                to: Some(Recipients::Players(Players::EachPlayer)),
                combat: Some(true),
            }
        },
        2,
    ));
    static CHOSEN_SET: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    };
    static SET_REPLACE: Ability = Ability::replacing(&damage_times(
        &const {
            DamageMatch {
                source: Filter::OneOf(&CHOSEN_SET),
                to: Some(Recipients::Players(Players::EachPlayer)),
                combat: Some(true),
            }
        },
        2,
    ));
    assert_eq!(
        render_ability(&SOLE),
        "If this permanent would deal combat damage to a player, it deals double that damage to that player instead."
    );
    assert_eq!(
        render_ability(&SET_REPLACE),
        "If a source among all creatures you control would deal combat damage to a player, it deals double that damage to that player instead."
    );
}

/// Zero declared attackers says "didn't attack with a creature this turn", while a nonzero
/// count keeps "attacked with ... creatures".
#[test]
fn zero_declared_attackers_says_with_a_creature() {
    use crate::prelude::{Comparison, Condition, Span, Tally, TurnStep, if_then, sacrifice};

    static ZERO: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&sacrifice(this()));
    static TWO: Ability =
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_then(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &sacrifice(this()),
        ));
    assert_eq!(
        render_ability(&ZERO),
        "At the beginning of your end step, if you didn't attack with a creature this turn, sacrifice this permanent."
    );
    assert_eq!(
        render_ability(&TWO),
        "At the beginning of your end step, sacrifice this permanent if you attacked with two or more creatures this turn."
    );
}

/// Golden Demise states the all-creatures modification first and "instead only creatures your
/// opponents control" for the city's blessing; a differing modification keeps ordinary if/else.
#[test]
fn blessed_opponent_only_modify_renders_instead_only() {
    use crate::prelude::{
        Condition, Duration, PlayerDesignation, if_else, modify, permanents, you,
    };

    static BLESSED: Ability = Ability::spell().effect(&if_else(
        Condition::Holds(you(), PlayerDesignation::CitysBlessing),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
        &modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ));
    static DIFFERING: Ability = Ability::spell().effect(&if_else(
        Condition::Holds(you(), PlayerDesignation::CitysBlessing),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ),
        &modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ));
    assert_eq!(
        render_ability(&BLESSED),
        "All creatures get -2/-2 until end of turn. If you have the city's blessing, instead only creatures your opponents control get -2/-2 until end of turn."
    );
    assert_eq!(
        render_ability(&DIFFERING),
        "If you have the city's blessing, creatures your opponents control get -3/-3 until end of turn. Otherwise, all creatures get -2/-2 until end of turn."
    );
}

/// Losing life equal to the number of creatures you control says "1 life for each creature you
/// control", while other counts keep "life equal to the number of ...".
#[test]
fn lose_life_for_creatures_you_control_says_one_life_for_each() {
    use crate::prelude::each_opponent;

    static CREATURES_LOSS: Effect = Effect::LoseLife {
        player: each_opponent(),
        amount: CREATURES,
    };
    static GRAVEYARD_COUNT: Amount = Amount::Count(&Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::You,
        filter: Filter::Types(Types::CREATURE),
    });
    static GRAVEYARD_LOSS: Effect = Effect::LoseLife {
        player: each_opponent(),
        amount: GRAVEYARD_COUNT,
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&CREATURES_LOSS)),
        "Each opponent loses 1 life for each creature you control."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&GRAVEYARD_LOSS)),
        "Each opponent loses life equal to the number of creature cards in your graveyard."
    );
}

/// Kumena's Awakening says "instead only you draw a card" when replacing each player's draw,
/// while a blessed draw replacing your own draw omits "instead only you".
#[test]
fn blessed_draw_replacing_each_player_says_instead_only_you() {
    use crate::prelude::{Condition, PlayerDesignation, TurnStep, draw, if_else, you};

    static AWAKENING: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
        .effect(&if_else(
            Condition::Holds(you(), PlayerDesignation::CitysBlessing),
            &draw(you(), 1),
            &draw(Players::EachPlayer, 1),
        ));
    static OWN_UPGRADE: Ability =
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Holds(you(), PlayerDesignation::CitysBlessing),
            &draw(you(), 2),
            &draw(you(), 1),
        ));
    assert_eq!(
        render_ability(&AWAKENING),
        "At the beginning of your upkeep, each player draws a card. If you have the city's blessing, instead only you draw a card."
    );
    assert_eq!(
        render_ability(&OWN_UPGRADE),
        "At the beginning of your upkeep, draw a card. If you have the city's blessing, draw two cards instead."
    );
}

#[test]
fn lose_life_for_subtype_keeps_equal_to_number_of() {
    use crate::prelude::{Subtype, permanents, target_player};

    static YOUR_SPIDERS: Amount = Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Spider),
        Filter::Whose(&Players::You),
    ])));
    static THEIR_SPIDERS: Amount = Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Spider),
        Filter::Whose(&Players::EachOpponent),
    ])));
    static YOUR_LOSS: Ability = Ability::spell()
        .target(&crate::TargetSpec::opponent())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: YOUR_SPIDERS,
        });
    static THEIR_LOSS: Ability = Ability::spell()
        .target(&crate::TargetSpec::opponent())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: THEIR_SPIDERS,
        });
    assert_eq!(
        render_ability(&YOUR_LOSS),
        "Target opponent loses life equal to the number of Spiders you control."
    );
    assert_eq!(
        render_ability(&THEIR_LOSS),
        "Target opponent loses life equal to the number of Spiders your opponents control."
    );
}

#[test]
fn each_other_creature_with_subtype_union_uses_that_is() {
    use crate::prelude::{Duration, Modification, Subtype, modify, permanents, when_enters};

    static UNION: Ability = when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Wolf),
                Filter::Subtype(Subtype::Werewolf),
            ]),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(0, 3)],
        Duration::EndOfTurn,
    ));
    assert_eq!(
        render_ability(&UNION),
        "When this permanent enters, each other creature you control that's a Wolf or a Werewolf gets +0/+3 until end of turn."
    );
}

#[test]
fn enter_tapped_factors_shared_controller_with_nonbasic_land() {
    use crate::prelude::{Replacement, Supertypes};

    static SHARED: Ability = Ability::replacing(&Replacement::enter_tapped(&Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::EachOpponent),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ]),
    ])));
    static MIXED: Ability = Ability::replacing(&Replacement::enter_tapped(&Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::EachOpponent),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ]),
    ])));
    assert_eq!(
        render_ability(&SHARED),
        "Creatures and nonbasic lands your opponents control enter tapped."
    );
    let mixed = render_ability(&MIXED);
    assert!(
        mixed.contains("you control") && mixed.contains("an opponent controls"),
        "expected separate controllers, got: {mixed}"
    );
}

#[test]
fn exiled_instead_after_damage_names_damaged_creature() {
    use crate::prelude::{
        creature, deal_damage_to_any_target, exile_instead_if_dies_this_turn, sequence,
    };

    static FLOW: Ability = Ability::spell()
        .target(&crate::TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
        ]));
    static AFTER_MILL: Ability = Ability::spell().effect(&sequence(&[
        Effect::Mill {
            player: Players::You,
            count: Amount::Fixed(1),
        },
        exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
    ]));
    static AFTER_INTERVENING: Ability = Ability::spell()
        .target(&crate::TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            Effect::Mill {
                player: Players::You,
                count: Amount::Fixed(1),
            },
            exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
        ]));
    assert_eq!(
        render_ability(&FLOW),
        "This spell deals 3 damage to any target. If a creature dealt damage this way would die this turn, exile it instead."
    );
    let after_mill = render_ability(&AFTER_MILL);
    assert!(
        !after_mill.contains("dealt damage this way"),
        "mill must not claim damage was dealt: {after_mill}"
    );
    let after_intervening = render_ability(&AFTER_INTERVENING);
    assert!(
        !after_intervening.contains("dealt damage this way"),
        "intervening instruction must clear dealt damage flag: {after_intervening}"
    );
}

/// Creatures of either of two subtypes are said one at a time; one subtype stays plural.
#[test]
fn a_static_change_to_creatures_of_either_subtype_says_each() {
    use crate::prelude::{Subtype, permanents};

    static EITHER: LayerSpec = LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Wolf),
                Filter::Subtype(Subtype::Werewolf),
            ]),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    };
    static ONE: LayerSpec = LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Subtype(Subtype::Wolf),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&EITHER)),
        "Each creature you control that's a Wolf or a Werewolf gets +1/+1."
    );
    assert!(!render_ability(&Ability::static_ability(&ONE)).starts_with("Each "));
}

/// Every player's hand together is a total; your own hand is not.
#[test]
fn a_count_of_every_hand_is_said_as_a_total() {
    use crate::prelude::pt_are;

    static ALL: Amount = Amount::Count(&Objects::InZoneOf {
        zone: Zone::Hand,
        players: &Players::EachPlayer,
        filter: Filter::Any,
    });
    static YOURS: Amount = Amount::Count(&Objects::InZoneOf {
        zone: Zone::Hand,
        players: &Players::You,
        filter: Filter::Any,
    });
    static OF_ALL: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&ALL, &ALL)],
    };
    static OF_YOURS: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&YOURS, &YOURS)],
    };
    let all = render_ability(&Ability::static_ability(&OF_ALL));
    let total = "the total number of cards in all players' hands";
    assert!(all.contains(total), "{all}");
    let yours = render_ability(&Ability::static_ability(&OF_YOURS));
    assert!(!yours.contains("total"), "{yours}");
}

/// A condition on the cards just milled asks whether such a card "was milled this way".
#[test]
fn a_condition_on_the_cards_milled_says_one_was_milled() {
    use crate::prelude::{if_then, mill, sequence, you};

    static MILL: Effect = sequence(&[
        mill(you(), 1),
        if_then(
            crate::Condition::Compare(
                Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::Types(Types::CREATURE),
                )),
                crate::Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sacrifice(this()),
        ),
    ]);
    let text = render_ability(&Ability::spell().effect(&MILL));
    assert!(
        text.contains("a creature card was milled this way"),
        "{text}"
    );
}

/// Daghatar the Adamant calls the target that must differ "a second target"; Combine Guildmage,
/// with the same targets, calls it "another target".
#[test]
fn a_distinct_target_is_a_second_one_where_the_card_says_so() {
    static TARGETS: [TargetSpec; 2] = [TargetSpec::creature(), TargetSpec::creature().distinct()];
    static MOVE: Effect = move_counter(
        CounterKind::PlusOne,
        Objects::Target(SpecIx::new(0)),
        Objects::Target(SpecIx::new(1)),
    );
    static ABILITY: Ability = Ability::spell().targeting(&TARGETS).effect(&MOVE);
    static ABILITIES: [Ability; 1] = [ABILITY];
    static WORDINGS: [Wording; 1] = [Wording::of(0).says_second_target()];
    let said = |wordings: &'static [Wording]| {
        let face = Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&ABILITIES)
            .wordings(wordings);
        render(Box::leak(Box::new(one_face(
            "Probe",
            Box::leak(Box::new([face])),
        ))))
    };
    assert!(said(&[]).ends_with("onto another target creature."));
    assert!(said(&WORDINGS).ends_with("onto a second target creature."));
}

/// Reach of Shadows leaves colorless creatures alone and Vanishing Verse also multicolored ones.
#[test]
fn colored_and_monocolored_permanents_are_worded_as_printed() {
    static COLORED: Effect = sacrifice_chosen(Players::You, Filter::Colored, 1);
    static MONOCOLORED: Effect = sacrifice_chosen(
        Players::You,
        Filter::All(&[Filter::Colored, Filter::Not(&Filter::Multicolored)]),
        1,
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&COLORED)),
        "Sacrifice a permanent that's one or more colors."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&MONOCOLORED)),
        "Sacrifice a monocolored permanent."
    );
}

/// Foul-Tongue Shriek's loss is "1 life for each" creature, gained back as "that much life".
/// Each opponent losing it is a different instruction, and keeps "the life lost this way".
#[test]
fn a_counted_loss_by_one_player_is_gained_as_that_much_life() {
    static ATTACKERS: Amount = Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ]),
    });
    static OPPONENT: TargetSpec = TargetSpec::opponent();
    static ONE: Effect = Effect::Sequence(&[
        Effect::LoseLife {
            player: target_player(),
            amount: ATTACKERS,
        },
        Effect::GainLife {
            player: Players::You,
            amount: Amount::ThatMany,
        },
    ]);
    static EACH: Effect = Effect::Sequence(&[
        Effect::LoseLife {
            player: Players::EachOpponent,
            amount: ATTACKERS,
        },
        Effect::GainLife {
            player: Players::You,
            amount: Amount::ThatMany,
        },
    ]);
    let one = render_ability(&Ability::spell().target(&OPPONENT).effect(&ONE));
    assert!(
        one.contains("loses 1 life for each attacking creature you control"),
        "{one}"
    );
    assert!(one.contains("that much life"), "{one}");
    let each = render_ability(&Ability::spell().effect(&EACH));
    assert!(each.contains("the life lost this way"), "{each}");
}

/// Servant of the Scale calls the dying creature's counters X. Without that, they are "its"
/// counters, moved as they are.
#[test]
fn counters_called_x_say_what_x_is() {
    static CREATURE: TargetSpec = TargetSpec::permanent(Filter::Types(Types::CREATURE));
    static PUT: Effect = Effect::AddCounters {
        objects: Objects::Target(SpecIx::new(0)),
        kind: CounterKind::PlusOne,
        count: Amount::Counters(Objects::This, CounterKind::PlusOne),
    };
    let dies = Ability::triggered(&Trigger::DIES)
        .target(&CREATURE)
        .effect(&PUT);
    let called_x = render_ability(&dies.where_x());
    assert!(called_x.contains("put X +1/+1 counters"), "{called_x}");
    assert!(called_x.contains("where X is the number of"), "{called_x}");
    let unnamed = render_ability(&dies);
    assert!(unnamed.contains("put its +1/+1 counters"), "{unnamed}");
}

/// Dragonlord Atarka says once who controls both kinds it divides damage among. Two different
/// controllers are each said.
#[test]
fn divided_damage_says_a_shared_controller_once() {
    static SHARED: Filter = Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ]);
    static MIXED: Filter = Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ]);
    let say = |filter| {
        render_divided_recipients(
            TargetSpec::permanent(filter).range(0, 5),
            5,
            &crate::Words::default(),
            true,
        )
    };
    assert_eq!(
        say(SHARED),
        "any number of target creatures and/or planeswalkers your opponents control"
    );
    assert_eq!(
        say(MIXED),
        "any number of target creatures you control and/or planeswalkers your opponents control"
    );
}

/// Forked Lightning divides 4 damage among fewer targets than that, which it counts out.
#[test]
fn a_division_among_fewer_targets_than_the_total_counts_them() {
    let say = |most, total| {
        render_divided_recipients(
            TargetSpec::creature().range(1, most),
            total,
            &crate::Words::default(),
            true,
        )
    };
    assert_eq!(say(3, 4), "one, two, or three target creatures");
    assert_eq!(say(2, 4), "one or two target creatures");
    assert_eq!(say(4, 4), "any number of target creatures");
}

/// Catastrophe says "destroy" once, and forbids regeneration only to the creatures destroyed.
#[test]
fn a_choice_of_what_to_destroy_says_the_verb_once() {
    use crate::effect::build::{destroy_without_regenerating_creatures, one_of, permanents};
    static LANDS_OR_CREATURES: Ability = Ability::spell().effect(&one_of(&[
        destroy_without_regenerating_creatures(permanents(Filter::Types(Types::LAND))),
        destroy_without_regenerating_creatures(permanents(Filter::Types(Types::CREATURE))),
    ]));
    assert_eq!(
        render_ability(&LANDS_OR_CREATURES),
        "Destroy all lands or all creatures. Creatures destroyed this way can't be regenerated."
    );
}

/// Ultimate Price's one color is "monocolored". Two colors are counted.
#[test]
fn one_color_is_monocolored() {
    static ONE: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::ColorCount(1)]);
    static TWO: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::ColorCount(2)]);
    let say = |filter| render_card_filter(filter, &crate::Words::default());
    assert_eq!(say(ONE), "a monocolored creature card");
    assert_eq!(say(TWO), "a creature card that's exactly two colors");
}

/// Keeper of the Lens says "you don't control" where Found Footage says "your opponents
/// control" of the same permission.
#[test]
fn a_card_may_call_its_opponents_creatures_ones_you_dont_control() {
    static LOOK: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN),
        when: When::AsUsual,
    };
    static KEEPER: &[Ability] = &[Ability::rule_change(&LOOK)];
    static MARKED: &[Wording] = &[Wording::of(0).says_you_dont_control()];
    let say = |wordings| {
        let face = Face::EMPTY
            .types(Types::CREATURE)
            .abilities(KEEPER)
            .wordings(wordings);
        render(Box::leak(Box::new(one_face(
            "Probe",
            Box::leak(Box::new([face])),
        ))))
    };
    assert_eq!(
        say(MARKED),
        "You may look at face-down creatures you don't control any time."
    );
    assert_eq!(
        say(&[]),
        "You may look at face-down creatures your opponents control any time."
    );
}

/// Paired legendary creature names take plural "enter" and "attack", while singular names keep
/// "enters" and "attacks".
#[test]
fn paired_legendary_names_use_plural_enter_and_attack() {
    use crate::prelude::{Supertypes, draw, whenever_attacks, you};
    static ABILITIES: &[Ability] = &[
        Ability::triggered(&Trigger::ENTERS).effect(&draw(you(), 1)),
        whenever_attacks(&draw(you(), 1)).in_paragraph_before(),
    ];
    let say = |name: &'static str| {
        let mut face = Face::EMPTY
            .supertypes(Supertypes::LEGENDARY)
            .types(Types::CREATURE)
            .abilities(ABILITIES);
        face.name = name;
        render(Box::leak(Box::new(one_face(
            name,
            Box::leak(Box::new([face])),
        ))))
    };
    assert_eq!(
        say("Aang and Katara"),
        "Whenever Aang and Katara enter or attack, draw a card."
    );
    assert_eq!(
        say("Katara"),
        "Whenever Katara enters or attacks, draw a card."
    );
    assert_eq!(
        say("Aragorn and Arwen, Wed"),
        "Whenever Aragorn and Arwen enters or attacks, draw a card."
    );
}

/// Coordinating a subtype spell with a card type spell under flash keeps both "spells" nouns.
#[test]
fn coordinated_subtype_and_type_spells_with_flash() {
    static FLASH: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Ally),
            Filter::Types(Types::ARTIFACT),
        ])),
        when: When::AsInstant,
    };
    static NORMAL: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
        ])),
        when: When::AsInstant,
    };
    let say = |rule: &'static RuleChange| {
        let face = Face::EMPTY
            .types(Types::CREATURE)
            .abilities(Box::leak(Box::new([Ability::rule_change(rule)])));
        render(Box::leak(Box::new(one_face(
            "Probe",
            Box::leak(Box::new([face])),
        ))))
    };
    assert_eq!(
        say(&FLASH),
        "You may cast Ally spells and artifact spells as though they had flash."
    );
    assert_eq!(
        say(&NORMAL),
        "You may cast instant or sorcery spells as though they had flash."
    );
}

/// Putting counters for each counted permanent places "on it" before "for each", and drawing
/// for attacking creatures says "a card for each".
#[test]
fn counters_and_draws_for_each_counted_creature() {
    use crate::prelude::{permanents, you};
    static COUNTERS: Ability = Ability::spell().effect(&Effect::AddCounters {
        objects: Objects::This,
        kind: CounterKind::PlusOne,
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    });
    static DRAW_ATTACKING: Ability = Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
    });
    assert_eq!(
        render_ability(&COUNTERS),
        "Put a +1/+1 counter on this spell for each creature your opponents control."
    );
    assert_eq!(
        render_ability(&DRAW_ATTACKING),
        "Draw a card for each attacking creature."
    );
}

/// Animating noncreature artifacts you control says "each noncreature artifact you control
/// becomes a 4/4 artifact creature".
#[test]
fn each_noncreature_artifact_becomes_fixed_artifact_creature() {
    use crate::prelude::{Duration, modify, permanents};
    static ANIMATE: Ability = Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
        ],
        Duration::EndOfTurn,
    ));
    assert_eq!(
        render_ability(&ANIMATE),
        "Each noncreature artifact you control becomes a 4/4 artifact creature until end of turn."
    );
}

#[test]
fn self_creature_becoming_subtype_with_base_pt_and_keyword() {
    use crate::prelude::{Duration, Keywords, Subtype, modify, this};
    static BECOME: Ability = Ability::triggered(&Trigger::ATTACKS).effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::AddTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Dragon),
        ],
        Duration::EndOfTurn,
    ));
    static ABILITIES: [Ability; 1] = [BECOME];
    static FACE: [Face; 1] = [Face::EMPTY.types(Types::CREATURE).abilities(&ABILITIES)];
    let card = one_face("Test Zealot", &FACE);
    assert_eq!(
        render(&card),
        "Whenever this creature attacks, it becomes a Dragon with base power and \
         toughness 5/5 and gains flying until end of turn."
    );
}

#[test]
fn draw_and_lose_life_share_x_for_target_players_graveyard() {
    use crate::prelude::{TargetSpec, cards_in, sequence, target_player, you};
    static COUNT: Amount = Amount::Count(&cards_in(
        Zone::Graveyard,
        &target_player(),
        Filter::Types(Types::CREATURE),
    ));
    static BOTH: Effect = sequence(&[
        Effect::Draw {
            player: you(),
            count: COUNT,
        },
        Effect::LoseLife {
            player: you(),
            amount: COUNT,
        },
    ]);
    static PLAYER: TargetSpec = TargetSpec::player();
    let ability = Ability::triggered(&Trigger::DIES)
        .where_x()
        .target(&PLAYER)
        .effect(&BOTH);
    assert_eq!(
        render_ability(&ability),
        "When this permanent dies, you draw X cards and lose X life, where X is the number of \
         creature cards in target player's graveyard."
    );
}

#[test]
fn creatures_died_under_your_control_keeps_other_players_phrase() {
    use crate::prelude::{CounterKind, Span, Tally, TurnStep, permanents};
    static YOUR_DEAD: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .where_x()
        .effect(&Effect::AddCounters {
            objects: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            kind: CounterKind::PlusOne,
            count: Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
        });
    static THEIR_DEAD: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .where_x()
        .effect(&Effect::AddCounters {
            objects: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            kind: CounterKind::PlusOne,
            count: Amount::Tally(Players::EachOpponent, Tally::CreaturesDied, Span::ThisTurn),
        });
    assert_eq!(
        render_ability(&YOUR_DEAD),
        "At the beginning of your end step, put X +1/+1 counters on each creature you control, \
         where X is the number of creatures that died under your control this turn."
    );
    assert_eq!(
        render_ability(&THEIR_DEAD),
        "At the beginning of your end step, put X +1/+1 counters on each creature you control, \
         where X is the number of creatures each opponent controlled that died this turn."
    );
}

#[test]
fn doubled_damage_to_opponent_says_to_that_player_while_plus_does_not() {
    use crate::prelude::{DamageMatch, Recipients, damage_plus, damage_times};
    static TO_OPPONENT: DamageMatch = DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Players(Players::EachOpponent)),
        combat: None,
    };
    static DOUBLE: Ability = Ability::replacing(&damage_times(&TO_OPPONENT, 2));
    static PLUS: Ability = Ability::replacing(&damage_plus(&TO_OPPONENT, 2));
    assert_eq!(
        render_ability(&DOUBLE),
        "If a source would deal damage to an opponent, it deals double that damage to that player instead."
    );
    assert_eq!(
        render_ability(&PLUS),
        "If a source would deal damage to an opponent, it deals that much damage plus 2 instead."
    );
}

#[test]
fn pegasus_pluralizes_as_pegasi_alongside_regular_subtypes() {
    use crate::prelude::{LayerSpec, Subtype, permanents};
    static BUFF: Ability = Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Pegasus),
                Filter::Subtype(Subtype::Unicorn),
                Filter::Subtype(Subtype::Horse),
            ]),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    });
    assert_eq!(
        render_ability(&BUFF),
        "Other Pegasi, Unicorns, and Horses you control get +1/+1."
    );
}

#[test]
fn sacrifice_another_says_that_creature_while_sacrifice_any_says_sacrificed_creature() {
    use crate::prelude::{Cost, CostAction, CostPart, mana};
    static ANOTHER: Ability = Ability::activated(Cost::of(
        mana("{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
    ))
    .where_x()
    .effect(&Effect::Draw {
        player: crate::prelude::you(),
        count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    });
    static ANY: Ability = Ability::activated(Cost::of(
        mana("{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .where_x()
    .effect(&Effect::Draw {
        player: crate::prelude::you(),
        count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    });
    assert_eq!(
        render_ability(&ANOTHER),
        "{B}, {T}, Sacrifice another creature: Draw X cards, where X is that creature's power."
    );
    assert_eq!(
        render_ability(&ANY),
        "{B}, {T}, Sacrifice a creature: Draw X cards, where X is the sacrificed creature's power."
    );
}
