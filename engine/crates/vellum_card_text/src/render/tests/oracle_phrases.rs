//! Phrases that Oracle text words as one, beside near misses whose instructions differ and so
//! must not take the same words.

use crate::definition::{CardDef, Face, card};
use crate::effect::Comparison;
use crate::effect::build::dig_looking;
use crate::filter::stat::mana_value_at_most;
use crate::filter::{Stat, StatValue};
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

#[test]
fn destroying_a_target_players_permanents_names_their_type_in_destroyed_this_way() {
    use crate::prelude::{destroy, permanents_controlled_by, sequence, target_player};
    static CREATURES: [Effect; 2] = [
        destroy(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::CREATURE),
        )),
        Effect::Draw {
            player: you(),
            count: Amount::DestroyedThisWay,
        },
    ];
    static ARTIFACTS: [Effect; 2] = [
        destroy(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::ARTIFACT),
        )),
        Effect::Draw {
            player: you(),
            count: Amount::DestroyedThisWay,
        },
    ];
    static CREATURES_SEQ: Effect = sequence(&CREATURES);
    static ARTIFACTS_SEQ: Effect = sequence(&ARTIFACTS);
    static TARGET: TargetSpec = TargetSpec::opponent();
    let creatures = render_ability(&Ability::spell().target(&TARGET).effect(&CREATURES_SEQ));
    assert!(
        creatures.contains("Draw a card for each creature destroyed this way."),
        "{creatures}"
    );
    let artifacts = render_ability(&Ability::spell().target(&TARGET).effect(&ARTIFACTS_SEQ));
    assert!(
        artifacts.contains("Draw a card for each artifact destroyed this way."),
        "{artifacts}"
    );
}

#[test]
fn casting_from_a_hand_just_looked_at_says_from_among_those_cards() {
    use crate::prelude::{Trigger, hand_of, look_at, may_cast_free, sequence, that_player};
    static LOOK_AND_CAST: [Effect; 2] = [
        look_at(you(), hand_of(&that_player())),
        may_cast_free(you(), hand_of(&that_player())),
    ];
    static LOOK_AND_CAST_SEQ: Effect = sequence(&LOOK_AND_CAST);
    static ONLY_CAST: Effect = may_cast_free(you(), hand_of(&that_player()));
    let looked = render_ability(
        &Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&LOOK_AND_CAST_SEQ),
    );
    assert!(looked.contains("from among those cards"), "{looked}");
    assert!(
        !looked.contains("cast a spell from that player's hand"),
        "{looked}"
    );
    let unlooked = render_ability(
        &Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&ONLY_CAST),
    );
    assert!(unlooked.contains("from that player's hand"), "{unlooked}");
    assert!(!unlooked.contains("from among those cards"), "{unlooked}");
}

#[test]
fn undaunted_renders_as_the_keyword_only_when_marked_undaunted() {
    use crate::prelude::{Players, RuleChange};
    static PLAIN: RuleChange =
        RuleChange::costs_less_for_each(&Amount::PlayerCount(Players::EachOpponent));
    let keyword = Ability::undaunted();
    assert!(keyword.is_undaunted());
    assert_eq!(
        render_ability(&keyword),
        "Undaunted (This spell costs {1} less to cast for each opponent.)"
    );
    let unmarked = Ability::rule_change(&PLAIN).on_the_stack();
    assert!(!unmarked.is_undaunted());
    assert!(!render_ability(&unmarked).starts_with("Undaunted"));
}

#[test]
fn milling_one_card_says_milled_this_way_but_three_says_from_among_them() {
    use crate::prelude::{Objects, Place, Prompt, Purpose, may_choose, mill, sequence, those};
    const fn mill_and_pick(count: u8) -> [Effect; 3] {
        [
            mill(you(), count),
            may_choose(
                you(),
                Objects::Matching(
                    &Objects::Those,
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]
    }
    static ONE: [Effect; 3] = mill_and_pick(1);
    static THREE: [Effect; 3] = mill_and_pick(3);
    static ONE_SEQ: Effect = sequence(&ONE);
    static THREE_SEQ: Effect = sequence(&THREE);
    let one = spell(&ONE_SEQ);
    assert!(
        one.contains("put an instant or sorcery card milled this way into your hand."),
        "{one}"
    );
    let three = spell(&THREE_SEQ);
    assert!(three.contains("from among them into your hand."), "{three}");
}

#[test]
fn draw_then_each_other_instant_and_sorcery_spell_joins_with_then() {
    use crate::prelude::{Players, Span, Tally, draw, instant_or_sorcery, sequence};
    static MATCHING: [Effect; 2] = [
        draw(you(), 1),
        Effect::Draw {
            player: you(),
            count: Amount::Difference(
                &Amount::Tally(
                    Players::You,
                    Tally::SpellsCastMatching(&instant_or_sorcery()),
                    Span::ThisTurn,
                ),
                &Amount::Fixed(1),
            ),
        },
    ];
    static MINUS_TWO: [Effect; 2] = [
        draw(you(), 1),
        Effect::Draw {
            player: you(),
            count: Amount::Difference(
                &Amount::Tally(
                    Players::You,
                    Tally::SpellsCastMatching(&instant_or_sorcery()),
                    Span::ThisTurn,
                ),
                &Amount::Fixed(2),
            ),
        },
    ];
    static MATCHING_SEQ: Effect = sequence(&MATCHING);
    static MINUS_TWO_SEQ: Effect = sequence(&MINUS_TWO);
    assert_eq!(
        spell(&MATCHING_SEQ),
        "Draw a card, then draw a card for each other instant and sorcery spell you've cast this turn."
    );
    assert!(!spell(&MINUS_TWO_SEQ).contains("each other"));
}

#[test]
fn discarded_this_way_power_boost_names_who_discarded() {
    use crate::prelude::{Duration, Modification, Players, creature_you_control, modify};
    static YOURS: Effect = modify(
        permanents(creature_you_control()),
        &[Modification::plus_pt_by(
            &Amount::DiscardedThisWayBy(Players::You),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    );
    static OPPONENTS: Effect = modify(
        permanents(creature_you_control()),
        &[Modification::plus_pt_by(
            &Amount::DiscardedThisWayBy(Players::EachOpponent),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    );
    assert_eq!(
        spell(&YOURS),
        "For each card discarded this way, creatures you control get +1/+0 until end of turn."
    );
    assert!(
        spell(&OPPONENTS).contains("For each card each opponent discarded this way,"),
        "{}",
        spell(&OPPONENTS)
    );
}

#[test]
fn animating_artifact_creatures_keeps_added_subtypes_in_order() {
    use crate::prelude::{Duration, Modification, Players, modify};
    static TYPED: Effect = modify(
        permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Treasure),
        ])),
        &[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            Modification::AddSubtype(Subtype::Construct),
            Modification::AddSubtype(Subtype::Assassin),
        ],
        Duration::EndOfTurn,
    );
    static UNTYPED: Effect = modify(
        permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Treasure),
        ])),
        &[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
        ],
        Duration::EndOfTurn,
    );
    let typed = spell(&TYPED);
    assert!(
        typed.contains(
            "become 3/3 Construct Assassin artifact creatures in addition to their other types"
        ),
        "{typed}"
    );
    let untyped = spell(&UNTYPED);
    assert!(
        untyped.contains("become artifact creatures with base power and toughness 3/3"),
        "{untyped}"
    );
}

#[test]
fn graveyard_instant_or_sorcery_threshold_distinguishes_spell_mastery_from_eight() {
    use crate::prelude::{
        Comparison, Players, RuleChange, SpellCost, Trigger, TurnStep, Zone, cards_in,
    };
    static EIGHT: Ability = Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(8),
    ))
    .on_the_stack()
    .only_if(&Condition::Compare(
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )),
        Comparison::AtLeast,
        Amount::Fixed(8),
    ));
    static UPKEEP: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ));
    let eight = render_ability(&EIGHT);
    assert!(
        eight.contains("if you have eight or more instant and/or sorcery cards in your graveyard"),
        "{eight}"
    );
    let upkeep = render_ability(&UPKEEP);
    assert!(
        upkeep.contains("if there are three or more instant and/or sorcery cards"),
        "{upkeep}"
    );
}

/// Alternative stats beside a card type are said after the type's noun, which they used to
/// replace.
#[test]
fn alternative_stats_keep_the_card_type_beside_them() {
    const fn stat(stat: Stat, cmp: Comparison, n: i8) -> Filter {
        Filter::stat(stat, cmp, StatValue::Number(n))
    }
    const TYPE: Filter = Filter::Types(Types::ARTIFACT);
    const EXACT: Filter = Filter::AnyOf(&[
        stat(Stat::ManaValue, Comparison::Equal, 2),
        stat(Stat::ManaValue, Comparison::Equal, 3),
    ]);
    const EITHER: Filter = Filter::AnyOf(&[
        stat(Stat::ManaValue, Comparison::AtMost, 1),
        stat(Stat::Power, Comparison::AtLeast, 4),
    ]);
    static EXACT_ARTIFACT: Effect = destroy(permanents(Filter::All(&[TYPE, EXACT])));
    static STATS_FIRST: Effect = destroy(permanents(Filter::All(&[EXACT, TYPE])));
    static EITHER_ARTIFACT: Effect = destroy(permanents(Filter::All(&[TYPE, EITHER])));

    assert_eq!(
        spell(&EXACT_ARTIFACT),
        "Destroy all artifacts with mana value 2 or 3."
    );
    assert_eq!(
        spell(&STATS_FIRST),
        "Destroy all artifacts with mana value 2 or 3."
    );
    assert_eq!(
        spell(&EITHER_ARTIFACT),
        "Destroy all artifacts with mana value 1 or less or with power 4 or greater."
    );
}
