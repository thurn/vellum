//! Where Oracle text leaves a word out, or keeps one: "of your choice", "up to", "your", "each
//! of", "all", "card", and a shared card type or "another".

use super::{one_face, render_ability};
use crate::definition::Face;
use crate::effect::build::{
    destroy, each_player, for_each_player, if_then, modify, permanents, permanents_controlled_by,
    search, target, unless, win_game, you,
};
use crate::effect::{Comparison, Condition, Found};
use crate::ids::Zone;
use crate::prelude::{mana, sacrifice};
use crate::render::render;
use crate::{
    Ability, Amount, Colors, Cost, CostPart, Duration, Effect, Filter, Keywords, Modification,
    Objects, Players, Subtype, TargetKind, TargetSpec, Trigger, TurnStep, Types, Wording,
};

const CREATURES: Filter = Filter::Types(Types::CREATURE);
const YOURS: Filter = Filter::Whose(&Players::You);

#[test]
fn your_own_sacrifice_after_unless_names_no_choice() {
    static SACRIFICE: Effect = sacrifice(crate::effect::build::this());
    static LAND: CostPart = CostPart::sacrifice(Filter::Types(Types::LAND));
    static UNLESS: Effect = unless(&SACRIFICE, you(), Cost::part(&LAND));
    assert_eq!(
        render_ability(&Ability::spell().effect(&UNLESS)),
        "Sacrifice this spell unless you sacrifice a land."
    );
}

#[test]
fn a_search_for_any_cards_says_no_up_to() {
    static SEARCH: Effect = Effect::Search {
        player: Players::You,
        filter: Filter::Any,
        count: Amount::Fixed(3),
        found: Found::ItToHand,
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&SEARCH)),
        "Search your library for three cards, put them into your hand, then shuffle."
    );
}

#[test]
fn your_own_cast_from_a_graveyard_is_from_your_graveyard() {
    static CASTS: Trigger =
        Trigger::casts_from(Players::You, Filter::Owned(&Players::You), Zone::Graveyard);
    static FROM_ANY: Trigger = Trigger::casts_from(Players::You, Filter::Any, Zone::Graveyard);
    static WIN: Effect = win_game(you());
    assert_eq!(
        render_ability(&Ability::triggered(&CASTS).effect(&WIN)),
        "Whenever you cast a spell from your graveyard, you win the game."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&FROM_ANY).effect(&WIN)),
        "Whenever you cast a spell from a graveyard, you win the game."
    );
}

#[test]
fn next_cast_this_turn_names_its_zone() {
    static FROM_HAND: Trigger =
        Trigger::casts_from(Players::You, Filter::Any, Zone::Hand).next_this_turn();
    static FROM_EXILE: Trigger =
        Trigger::casts_from(Players::You, Filter::Any, Zone::Exile).next_this_turn();
    static FROM_GRAVEYARD: Trigger =
        Trigger::casts_from(Players::You, Filter::Any, Zone::Graveyard).next_this_turn();
    static WIN: Effect = win_game(you());
    assert_eq!(
        render_ability(&Ability::triggered(&FROM_HAND).effect(&WIN)),
        "When you next cast a spell from your hand this turn, you win the game."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&FROM_EXILE).effect(&WIN)),
        "When you next cast a spell from exile this turn, you win the game."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&FROM_GRAVEYARD).effect(&WIN)),
        "When you next cast a spell from a graveyard this turn, you win the game."
    );
}

#[test]
fn a_count_of_your_library_says_your() {
    static WIN: Effect = win_game(you());
    static UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::You);
    let ability = Ability::triggered(&UPKEEP)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Library,
                players: &Players::You,
                filter: Filter::Any,
            }),
            Comparison::AtLeast,
            Amount::Fixed(200),
        ))
        .effect(&WIN);
    assert!(render_ability(&ability).contains("200 or more cards in your library"));
}

#[test]
fn a_life_total_compared_as_equal_is_a_figure() {
    static WIN: Effect = win_game(you());
    static UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::You);
    let ability = Ability::triggered(&UPKEEP)
        .only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::Equal,
            Amount::Fixed(1),
        ))
        .effect(&WIN);
    assert!(render_ability(&ability).contains("if you have exactly 1 life"));
}

#[test]
fn exactly_one_creature_of_yours_is_singular() {
    static MINE: Filter = Filter::All(&[CREATURES, YOURS]);
    static WIN: Effect = win_game(you());
    static END: Trigger = Trigger::step(TurnStep::End, Players::You);
    static CREATURES_OF_MINE: Objects = permanents(MINE);
    static ONE: Condition = Condition::Compare(
        Amount::Count(&CREATURES_OF_MINE),
        Comparison::Equal,
        Amount::Fixed(1),
    );
    let ability = Ability::triggered(&END).only_if(&ONE).effect(&WIN);
    assert!(render_ability(&ability).contains("if you control exactly one creature,"));
}

#[test]
fn each_of_several_any_targets_takes_the_damage() {
    static SPEC: TargetSpec = TargetSpec::any_target().range(2, 2);
    static DEAL: Effect = crate::effect::build::deal_damage_to_any_target(2);
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&DEAL)),
        "This spell deals 2 damage to each of two targets."
    );
}

#[test]
fn opponents_without_a_condition_are_the_opponents_you_have() {
    static OPPONENTS: Amount = Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[]));
    static DRAW: Effect = Effect::Draw {
        player: you(),
        count: OPPONENTS,
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&DRAW)),
        "Draw cards equal to the number of opponents you have."
    );
}

#[test]
fn a_vampire_or_wizard_shares_its_card_type() {
    static EITHER: Filter = Filter::AnyOf(&[
        Filter::All(&[CREATURES, Filter::Subtype(Subtype::Vampire)]),
        Filter::All(&[CREATURES, Filter::Subtype(Subtype::Wizard)]),
    ]);
    static SPEC: TargetSpec = TargetSpec::one(TargetKind::Permanent, EITHER);
    static DESTROY: Effect = destroy(target());
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&DESTROY)),
        "Destroy target Vampire or Wizard creature."
    );
}

#[test]
fn another_creature_or_artifact_takes_one_article() {
    static KINDS: Filter = Filter::AnyOf(&[CREATURES, Filter::Types(Types::ARTIFACT)]);
    static PART: CostPart = CostPart::sacrifice_another(KINDS);
    let ability = Ability::activated(Cost::part(&PART)).effect(&Effect::Proliferate);
    assert!(render_ability(&ability).contains("Sacrifice another creature or artifact"));
}

#[test]
fn each_creature_under_a_mana_value_cap_is_destroyed() {
    static SMALL: Filter = Filter::All(&[CREATURES, crate::prelude::mana_value_at_most(3)]);
    static DESTROY: Effect = destroy(permanents(SMALL));
    assert_eq!(
        render_ability(&Ability::spell().effect(&DESTROY)),
        "Destroy each creature with mana value 3 or less."
    );
}

#[test]
fn each_of_your_creatures_is_regenerated() {
    static MINE: Objects = permanents(Filter::All(&[CREATURES, YOURS]));
    static SHIELD: Effect = crate::effect::build::regenerate(MINE);
    assert_eq!(
        render_ability(&Ability::spell().effect(&SHIELD)),
        "Regenerate each creature you control."
    );
}

#[test]
fn any_number_of_targets_each_gain_a_keyword() {
    static SPEC: TargetSpec = TargetSpec::up_to(u8::MAX, TargetKind::Permanent, CREATURES);
    static GAIN: Effect = modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&GAIN)),
        "Any number of target creatures each gain flying until end of turn."
    );
}

#[test]
fn a_basic_land_or_a_subtype_takes_both_articles() {
    static EITHER: Filter = Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(crate::Supertypes::BASIC),
        ]),
        Filter::Subtype(Subtype::Desert),
    ]);
    static SEARCH: Effect = search(Players::You, EITHER, Found::ItToHand);
    assert_eq!(
        render_ability(&Ability::spell().effect(&SEARCH)),
        "Search your library for a basic land card or a Desert card, put it into \
         your hand, then shuffle."
    );
}

#[test]
fn a_change_by_x_to_nonsnow_creatures_names_all_of_them() {
    static NONSNOW: Objects = permanents(Filter::All(&[
        CREATURES,
        Filter::Not(&Filter::Supertypes(crate::Supertypes::SNOW)),
    ]));
    static MINE: Objects = permanents(YOURS);
    static SHRINK: Effect = modify(
        NONSNOW,
        &[Modification::minus_pt_by(
            &Amount::Count(&MINE),
            &Amount::Count(&MINE),
        )],
        Duration::EndOfTurn,
    );
    assert!(
        render_ability(&Ability::spell().where_x().effect(&SHRINK))
            .starts_with("All nonsnow creatures get -X/-X")
    );
}

/// Battlegate Mimic's trigger, with the two colors in the order the filter asks them.
#[test]
fn a_spell_of_two_colors_is_both() {
    static BOTH: Filter =
        Filter::All(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]);
    static CASTS: Trigger = Trigger::casts(Players::You, BOTH);
    static WIN: Effect = win_game(you());
    assert_eq!(
        render_ability(&Ability::triggered(&CASTS).effect(&WIN)),
        "Whenever you cast a spell that's both red and white, you win the game."
    );
}

/// Invert the Skies says each condition after its instruction; Cankerous Thirst says it first.
#[test]
fn mana_spent_is_said_after_its_instruction_where_the_card_says_so() {
    static WIN: Effect = win_game(you());
    static IF_GREEN: Effect = if_then(Condition::SpentMana(mana("{G}")), &WIN);
    static ABILITIES: [Ability; 1] = [Ability::spell().effect(&IF_GREEN)];
    static LAST: [Wording; 1] = [Wording::of(0).says_condition_last()];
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
    assert_eq!(
        said(&[]),
        "If {G} was spent to cast Probe, you win the game."
    );
    assert_eq!(
        said(&LAST),
        "You win the game if {G} was spent to cast Probe."
    );
}

const WHITE_OR_BLUE: Filter =
    Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLUE)]);

/// Kithkin Zealot counts permanents of either color; a target of either stays "or".
#[test]
fn a_count_of_two_colors_says_and_or_and_a_target_says_or() {
    static THEIRS: Filter = Filter::All(&[WHITE_OR_BLUE, Filter::Whose(&Players::EachOpponent)]);
    static COUNT: Objects = permanents(THEIRS);
    static GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Count(&COUNT),
    };
    static SPEC: TargetSpec = TargetSpec::one(TargetKind::Permanent, WHITE_OR_BLUE);
    static DESTROY: Effect = destroy(target());
    assert_eq!(
        render_ability(&Ability::spell().effect(&GAIN)),
        "You gain 1 life for each white and/or blue permanent your opponents control."
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&DESTROY)),
        "Destroy target white or blue permanent."
    );
}

/// Chaotic Backlash and Batwing Brume count the permanents a player controls by an adjective.
#[test]
fn a_players_permanents_are_not_cards_in_their_battlefield() {
    static COUNT: Objects = permanents_controlled_by(&Players::You, WHITE_OR_BLUE);
    static GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Times(2, &Amount::Count(&COUNT)),
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&GAIN)),
        "You gain 2 life for each white and/or blue permanent you control."
    );
}

/// Batwing Brume counts each player's attackers as permanents that player controls.
#[test]
fn that_players_attacking_creatures_are_the_ones_they_control() {
    static COUNT: Objects = permanents_controlled_by(
        &Players::ThatPlayer,
        Filter::All(&[Filter::Attacking, CREATURES]),
    );
    static LOSE: Effect = Effect::LoseLife {
        player: Players::ThatPlayer,
        amount: Amount::Times(1, &Amount::Count(&COUNT)),
    };
    static EACH: Effect = for_each_player(each_player(), &LOSE);
    assert!(
        render_ability(&Ability::spell().effect(&EACH))
            .contains("for each attacking creature they control")
    );
}
