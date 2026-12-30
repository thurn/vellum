//! The numbering and classing of rule changes.

use vellum_card::{Ability, Named, Objects, When};

use crate::event::Replaces;

use super::fixtures::{FLASH, LIMIT, LOYALTY, table};
use super::number::named_by;
use super::*;

#[test]
fn a_game_numbers_the_rule_changes_its_cards_name_once_each() {
    let t = table();
    // In order of first appearance, whichever kind of ability names one.
    let [loyalty, limit, flash] = [&LOYALTY, &LIMIT, &FLASH].map(|rule| t.rule_id(rule).unwrap());
    assert_eq!([loyalty.index(), limit.index(), flash.index()], [0, 1, 2]);
    assert_eq!(t.rule_id(t.rule(limit)), Some(limit));
    assert_eq!(
        t.rules_of(RuleKind::CastOnlyAsSorcery),
        Rules::NONE.with(limit)
    );
    assert_eq!(t.rules_of(RuleKind::CastAsInstant), Rules::NONE.with(flash));
    assert_eq!(
        t.rules_of(RuleKind::LoyaltyAsInstant),
        Rules::NONE.with(loyalty)
    );
    assert_eq!(t.player_rules(), Rules::NONE.with(limit).with(flash));
    let all = Rules::NONE.with(loyalty).with(limit).with(flash);
    assert_eq!(all.iter().collect::<Vec<_>>(), [loyalty, limit, flash]);
    assert!(all.without(t.player_rules()).contains(loyalty));
    assert!(Rules::NONE.is_empty() && Rules::NONE.common(all).is_empty());
}

/// "This creature can't block" is checked of the creature with the ability, and "target creature
/// can't block this turn" of the creature a resolving effect names, and "creatures without flying
/// can't block this turn" of the creatures a filter accepts, if it reads no value of the object
/// that says it; blocking with other creatures, or a change to when one blocks, is refused.
#[test]
fn a_ban_on_blocking_is_checked_of_the_creatures_a_reader_can_find() {
    let block = |players, what, when| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::Block(what),
            when,
        })
    };
    assert_eq!(
        block(Players::You, Objects::This, When::Never),
        Ok(RuleKind::CantBlock)
    );
    assert_eq!(
        block(
            Players::You,
            Objects::Target(vellum_card::SpecIx::new(0)),
            When::Never
        ),
        Ok(RuleKind::CantBlock)
    );
    let group = |filter| {
        let zone = vellum_card::Zone::Battlefield;
        block(Players::You, Objects::All { zone, filter }, When::Never)
    };
    assert_eq!(
        group(Filter::Not(&Filter::Keywords(
            vellum_card::Keywords::FLYING
        ))),
        Ok(RuleKind::CantBlock)
    );
    assert_eq!(
        group(Filter::Chosen(vellum_card::ChosenKind::CreatureType)),
        Err(Unchecked::Filter)
    );
    // "Creatures controlled by that player can't block this turn", of a target or of its controller.
    let target = Objects::Target(vellum_card::SpecIx::new(0));
    for players in [
        Players::Target(vellum_card::SpecIx::new(0)),
        Players::ControllerOf(target),
    ] {
        let zone = vellum_card::Zone::Battlefield;
        let filter = Filter::Whose(&Players::You);
        assert_eq!(
            block(players, Objects::All { zone, filter }, When::Never),
            Ok(RuleKind::CantBlock)
        );
    }
    assert!(!RuleKind::CantBlock.of_players());
    assert_eq!(
        block(Players::EachOpponent, Objects::This, When::Never),
        Err(Unchecked::Players)
    );
    assert_eq!(
        block(Players::You, Objects::Carried, When::Never),
        Err(Unchecked::Rule)
    );
    assert_eq!(
        block(Players::You, Objects::This, When::AsInstant),
        Err(Unchecked::Rule)
    );
}

/// "Can block an additional creature each combat for each ..." is about the creature with the
/// ability, the one it is attached to or a group, and its number is one a permanent alone gives.
#[test]
fn a_counted_additional_block_needs_no_resolution() {
    use vellum_card::Amount;
    static EQUIPMENT: Objects = Objects::All {
        zone: vellum_card::Zone::Battlefield,
        filter: Filter::AttachedTo(&Objects::This),
    };
    static ATTACHED: Amount = Amount::Count(&EQUIPMENT);
    let blocks = |blockers, amount| {
        RuleKind::of(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditionalAmount(blockers, amount),
            when: When::AsUsual,
        })
    };
    let creatures = Objects::All {
        zone: vellum_card::Zone::Battlefield,
        filter: Filter::Types(vellum_card::Types::CREATURE),
    };
    for blockers in [Objects::This, Objects::AttachedTo, creatures] {
        assert_eq!(blocks(blockers, &ATTACHED), Ok(RuleKind::BlockAdditional));
        assert_eq!(blocks(blockers, &Amount::X), Err(Unchecked::Rule));
    }
    assert_eq!(
        blocks(Objects::Target(vellum_card::SpecIx::new(0)), &ATTACHED),
        Err(Unchecked::Rule)
    );
}

/// "Can block an additional creature each combat" is checked of the creature with the ability and
/// of the creatures a filter accepts, if it reads no value of the object that says it.
#[test]
fn an_additional_block_is_checked_of_the_creatures_a_reader_can_find() {
    let blocks = |players, blockers, more| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::BlockAdditional(blockers, more),
            when: When::AsUsual,
        })
    };
    let group = |filter| Objects::All {
        zone: vellum_card::Zone::Battlefield,
        filter,
    };
    let creatures = Filter::Types(vellum_card::Types::CREATURE);
    assert_eq!(
        blocks(Players::You, Objects::This, 1),
        Ok(RuleKind::BlockAdditional)
    );
    assert_eq!(
        blocks(Players::You, group(creatures), 1),
        Ok(RuleKind::BlockAdditional)
    );
    assert_eq!(
        blocks(Players::You, group(creatures), 0),
        Err(Unchecked::Rule)
    );
    assert_eq!(
        blocks(
            Players::You,
            group(Filter::Chosen(vellum_card::ChosenKind::CreatureType)),
            1
        ),
        Err(Unchecked::Filter)
    );
    assert_eq!(
        blocks(Players::EachOpponent, group(creatures), 1),
        Err(Unchecked::Players)
    );
}

/// "Your opponents can't cast spells with even mana values" is checked of the mana value a spell
/// would have. Its negation, a second comparison, a change of timing, another stat, and a permission or a cost for spells
/// with an even mana value are refused, because their readers look for the X that each allows in
/// another way.
#[test]
fn a_ban_on_casting_reads_whether_a_mana_value_is_even() {
    static CHOSEN_COLOR_CREATURES: [Filter; 2] = [
        Filter::Types(vellum_card::Types::CREATURE),
        Filter::Chosen(vellum_card::ChosenKind::Color),
    ];
    const EVEN: Filter = vellum_card::prelude::mana_value_even();
    const MORE_THAN_THREE: Filter = Filter::stat(
        vellum_card::Stat::ManaValue,
        vellum_card::Comparison::MoreThan,
        vellum_card::StatValue::Amount(&vellum_card::Amount::Fixed(3)),
    );
    const EVEN_CREATURES: [Filter; 2] = [EVEN, Filter::Types(vellum_card::Types::CREATURE)];

    let cast = |filter, when| {
        RuleKind::of(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(filter),
            when,
        })
    };
    for mixed in [
        Filter::All(&[EVEN, MORE_THAN_THREE]),
        Filter::AnyOf(&[EVEN, MORE_THAN_THREE]),
    ] {
        assert_eq!(cast(mixed, When::Never), Err(Unchecked::Filter));
    }
    assert_eq!(cast(EVEN, When::Never), Ok(RuleKind::CantCast));
    assert_eq!(
        cast(vellum_card::prelude::mana_value_odd(), When::Never),
        Ok(RuleKind::CantCast)
    );
    assert_eq!(
        cast(Filter::All(&EVEN_CREATURES), When::Never),
        Ok(RuleKind::CantCast)
    );
    assert_eq!(
        cast(Filter::Not(&EVEN), When::Never),
        Err(Unchecked::Filter)
    );
    assert_eq!(cast(EVEN, When::AsInstant), Err(Unchecked::Filter));
    assert_eq!(cast(EVEN, When::OnlyAsSorcery), Err(Unchecked::Filter));
    let chosen_color = Filter::Chosen(vellum_card::ChosenKind::Color);
    assert_eq!(cast(chosen_color, When::Never), Ok(RuleKind::CantCast));
    assert_eq!(
        cast(Filter::All(&CHOSEN_COLOR_CREATURES), When::Never),
        Ok(RuleKind::CantCast)
    );
    assert_eq!(cast(chosen_color, When::AsInstant), Err(Unchecked::Filter));
    let power = Filter::stat(
        vellum_card::Stat::Power,
        vellum_card::Comparison::Equal,
        vellum_card::StatValue::Even,
    );
    assert_eq!(cast(power, When::Never), Err(Unchecked::Filter));
}

/// "Its controller can't cast spells this turn" is a ban for the player who controls the target, and
/// so is one for its owner. Neither player gets a change to when they may cast, and the controller
/// of anything but a target is refused.
#[test]
fn a_ban_on_casting_may_be_for_a_targets_controller() {
    let cast = |players, when| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::CastSpells(Filter::Any),
            when,
        })
    };
    let target = Objects::Target(vellum_card::SpecIx::new(0));
    for players in [Players::ControllerOf(target), Players::OwnerOf(target)] {
        assert_eq!(cast(players, When::Never), Ok(RuleKind::CantCast));
        assert_eq!(cast(players, When::AsInstant), Err(Unchecked::Players));
    }
    assert_eq!(
        cast(Players::ControllerOf(Objects::This), When::Never),
        Err(Unchecked::Players)
    );
}

/// "This creature can only attack alone" is checked of the creature with the ability, of the one it
/// is attached to and of a target. A set of creatures is refused.
#[test]
fn a_creature_that_only_attacks_alone_is_one_a_reader_can_find() {
    let only = |creatures| {
        RuleKind::of(&RuleChange {
            players: Players::You,
            what: Governed::OnlyAttacksAlone(creatures),
            when: When::AsUsual,
        })
    };
    let target = Objects::Target(vellum_card::SpecIx::new(0));
    for creature in [Objects::This, Objects::AttachedTo, target] {
        assert_eq!(only(creature), Ok(RuleKind::Alone));
    }
    assert_eq!(only(Objects::Those), Err(Unchecked::Rule));
}

/// "This creature can't attack" is checked of
/// the creature with the ability; attacking with other creatures, or a change to when one
/// attacks, is refused.
#[test]
fn only_a_creatures_own_attack_restriction_is_checked() {
    let attack = |players, attackers, when| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::Attack(attackers),
            when,
        })
    };
    assert_eq!(
        attack(Players::You, Objects::This, When::Never),
        Ok(RuleKind::CantAttack)
    );
    assert!(!RuleKind::CantAttack.of_players());
    assert_eq!(
        attack(Players::EachOpponent, Objects::This, When::Never),
        Err(Unchecked::Players)
    );
    assert_eq!(
        attack(Players::You, Objects::Carried, When::Never),
        Err(Unchecked::Rule)
    );
    assert_eq!(
        attack(Players::You, Objects::This, When::OnlyAsSorcery),
        Err(Unchecked::Rule)
    );
}

/// "Activated abilities of artifacts can't be activated" applies to players, and is a kind of its
/// own with mana abilities, which finding mana sources asks, and another without. A filter that
/// reads a chosen name is refused.
#[test]
fn a_prohibition_on_filtered_permanents_applies_to_players() {
    let activate = |sources, mana_abilities| {
        RuleKind::of(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Matching(sources),
                mana_abilities,
            },
            when: When::Never,
        })
    };
    let artifacts = Filter::Types(vellum_card::Types::ARTIFACT);
    assert_eq!(activate(artifacts, true), Ok(RuleKind::CantActivateMana));
    assert_eq!(
        activate(artifacts, false),
        Ok(RuleKind::CantActivateFiltered)
    );
    assert!(RuleKind::CantActivateMana.of_players());
    assert!(RuleKind::CantActivateFiltered.of_players());
    assert_eq!(
        activate(Filter::Chosen(vellum_card::ChosenKind::CardName), true),
        Err(Unchecked::Filter)
    );
}

/// "That player can't activate abilities" is a kind of its own, which a resolved effect may say of
/// the player it targets, with or without mana abilities.
#[test]
fn a_prohibition_on_every_source_applies_to_a_target_player() {
    let activate = |players, mana_abilities| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities,
            },
            when: When::Never,
        })
    };
    let target = Players::Target(vellum_card::SpecIx::new(0));
    assert_eq!(activate(target, true), Ok(RuleKind::CantActivateAny));
    assert_eq!(
        activate(Players::EachOpponent, true),
        Ok(RuleKind::CantActivateAny)
    );
    assert_eq!(activate(target, false), Ok(RuleKind::CantActivateAny));
    assert!(RuleKind::CantActivateAny.of_players());
}

/// "Activated abilities of sources with the chosen name can't be activated unless they're
/// mana abilities" applies to players, and is a kind of its own where it stops mana abilities
/// too, which finding mana sources asks. A change to when the abilities may be activated is
/// refused.
#[test]
fn a_prohibition_on_named_sources_applies_to_players() {
    let activate = |players, mana_abilities, when| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities,
            },
            when,
        })
    };
    let kind = activate(Players::EachPlayer, false, When::Never);
    assert_eq!(kind, Ok(RuleKind::CantActivateNamed));
    assert!(kind.unwrap().of_players());
    let with_mana = activate(Players::EachPlayer, true, When::Never);
    assert_eq!(with_mana, Ok(RuleKind::CantActivateNamedMana));
    assert!(with_mana.unwrap().of_players());
    for mana_abilities in [false, true] {
        assert_eq!(
            activate(Players::EachPlayer, mana_abilities, When::AsInstant),
            Err(Unchecked::Rule)
        );
    }
}

/// A change to what a spell costs is asked of the permanent that makes it, so its
/// condition is kept; one said with a change of timing, or whose filter reads more than
/// a spell's own characteristics, is refused.
#[test]
fn a_cost_change_is_asked_of_its_permanent() {
    use vellum_card::SpellCost;
    let rule = RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::AtLeast(3));
    assert_eq!(RuleKind::of(&rule), Ok(RuleKind::SpellCost));
    assert!(!RuleKind::SpellCost.of_players());
    let timed = RuleChange {
        when: When::AsInstant,
        ..rule
    };
    assert_eq!(RuleKind::of(&timed), Err(Unchecked::Rule));
    let tapped = RuleChange::spell_costs(Players::You, Filter::Tapped, SpellCost::More(1));
    assert_eq!(RuleKind::of(&tapped), Err(Unchecked::Filter));
    let cast_as_usual = RuleChange {
        what: Governed::CastSpells(Filter::Any),
        ..rule
    };
    assert_eq!(RuleKind::of(&cast_as_usual), Err(Unchecked::Rule));
}

/// A named cost change needs the permanent that chose the name as it entered.
#[test]
fn only_a_static_cost_change_can_read_its_sources_chosen_name() {
    static RULE: RuleChange = RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Chosen(vellum_card::ChosenKind::CardName),
        vellum_card::SpellCost::More(3),
    );
    let mut rules = RuleChanges::default();
    assert_eq!(
        named_by(&Ability::rule_change(&RULE), &mut rules),
        Ok(Replaces::NONE)
    );
    assert_eq!(
        named_by(&Ability::spell().starting(&RULE), &mut rules),
        Err(Unchecked::Rule)
    );
}

/// A resolved effect may start a cost change that says all of it by itself, for the players it
/// names, and a reduction by an amount, which it reads as it begins. One that raises a cost by an
/// amount or asks what a spell targets reads the permanent that makes it, which an effect has none
/// of.
#[test]
fn an_effect_starts_only_a_cost_change_that_reads_no_permanent() {
    use vellum_card::{Objects, Recipients, SpellCost};
    static FACE_DOWN: RuleChange =
        RuleChange::spell_costs(Players::You, Filter::FaceDown, SpellCost::Less(1));
    static COUNTED: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&vellum_card::Amount::X),
    );
    static RAISED: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::MoreBy(&vellum_card::Amount::X),
    );
    static TARGETED: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: false,
        },
        SpellCost::Less(1),
    );
    let started = |rule| {
        named_by(
            &Ability::spell().starting(rule),
            &mut RuleChanges::default(),
        )
    };
    assert_eq!(started(&FACE_DOWN), Ok(Replaces::NONE));
    assert_eq!(started(&COUNTED), Ok(Replaces::NONE));
    assert_eq!(started(&RAISED), Err(Unchecked::Rule));
    assert_eq!(started(&TARGETED), Err(Unchecked::Rule));
}

/// Spending mana as any color for activations applies to its maker's controller as a player
/// rule with `When::AsUsual`, and rejects other players or timing changes.
#[test]
fn spend_as_any_color_is_a_player_rule_for_you_as_usual() {
    let rule = RuleChange {
        players: Players::You,
        what: Governed::SpendAsAnyColor(Filter::Types(vellum_card::Types::CREATURE)),
        when: When::AsUsual,
    };
    assert_eq!(RuleKind::of(&rule), Ok(RuleKind::SpendAsAnyColor));
    assert!(RuleKind::SpendAsAnyColor.of_players());
    let opponent = RuleChange {
        players: Players::EachOpponent,
        ..rule
    };
    assert_eq!(RuleKind::of(&opponent), Err(Unchecked::Players));
    let never = RuleChange {
        when: When::Never,
        ..rule
    };
    assert_eq!(RuleKind::of(&never), Err(Unchecked::Rule));
}

/// An alternative cost of no mana a rule gives is a rule of players, and one of some mana is
/// another, which a cast names by its number. One with {X}, one for the nth spell and a filter
/// that reads more than a spell's own characteristics are refused, and so is a once each turn
/// that is not for "you".
#[test]
fn a_free_cast_rule_is_a_player_rule() {
    let rule =
        RuleChange::cast_without_paying(Players::You, Filter::Any, Some(vellum_card::Zone::Hand));
    assert_eq!(RuleKind::of(&rule), Ok(RuleKind::AlternativeCost));
    assert!(RuleKind::AlternativeCost.of_players());
    let Governed::AlternativeCost { spells, from, .. } = rule.what else {
        unreachable!("an alternative cost");
    };
    let priced = |players, cost, nth, once_each_turn| RuleChange {
        players,
        what: Governed::AlternativeCost {
            spells,
            from,
            cost: Some(cost),
            parts: &[],
            nth,
            own_turn: false,
            once_each_turn,
        },
        ..rule
    };
    let one = vellum_card::ManaCost::generic(1);
    let you = Players::You;
    assert_eq!(
        RuleKind::of(&priced(you, one, None, false)),
        Ok(RuleKind::KeyedCost)
    );
    assert_eq!(
        RuleKind::of(&priced(you, vellum_card::ManaCost::NONE, None, true)),
        Ok(RuleKind::KeyedCost)
    );
    assert_eq!(
        RuleKind::of(&priced(you, one, Some(1), false)),
        Err(Unchecked::Rule)
    );
    let with_x = vellum_card::ManaCost { x: 1, ..one };
    assert_eq!(
        RuleKind::of(&priced(you, with_x, None, false)),
        Err(Unchecked::Rule)
    );
    assert_eq!(
        RuleKind::of(&priced(Players::EachPlayer, one, None, true)),
        Err(Unchecked::Players)
    );
    let tapped = RuleChange::cast_without_paying(Players::You, Filter::Tapped, None);
    assert_eq!(RuleKind::of(&tapped), Err(Unchecked::Filter));
}

/// A free cast offered once on each of a player's turns names its cost as a cost of mana does, and is
/// for "you" alone, since each permanent remembers its own use.
#[test]
fn a_free_cast_once_each_turn_is_a_keyed_cost() {
    let rule = RuleChange::cast_free_once_each_turn(Filter::Any, vellum_card::ZoneSet::HAND);
    assert_eq!(RuleKind::of(&rule), Ok(RuleKind::KeyedCost));
    assert!(
        rule.what
            .keyed_grant()
            .is_some_and(vellum_card::KeyedGrant::is_free)
    );
    let everyone = RuleChange {
        players: Players::EachPlayer,
        ..rule
    };
    assert_eq!(RuleKind::of(&everyone), Err(Unchecked::Players));
    let tapped = RuleChange::cast_free_once_each_turn(Filter::Tapped, vellum_card::ZoneSet::HAND);
    assert_eq!(RuleKind::of(&tapped), Err(Unchecked::Filter));
}

/// A keyword cost a rule gives spells is a rule of players, refused where its filter reads more
/// than a spell's own characteristics, and a game's cards give no more different ones than a
/// cast can name.
#[test]
fn a_granted_keyword_cost_is_a_player_rule() {
    let given = |spells, cost| {
        RuleChange::spells_have(
            Players::You,
            spells,
            vellum_card::CostKeyword::WebSlinging,
            vellum_card::ManaCost::generic(cost),
        )
    };
    let rule = given(Filter::Colored, 1);
    assert_eq!(RuleKind::of(&rule), Ok(RuleKind::KeyedCost));
    assert!(RuleKind::KeyedCost.of_players());
    let tapped = given(Filter::Tapped, 1);
    assert_eq!(RuleKind::of(&tapped), Err(Unchecked::Filter));
}

/// A blitz for the mana cost may ask for a least mana value, which an X can reach, and for no greatest
/// one, which an X could pass.
#[test]
fn a_given_blitz_asks_for_a_least_mana_value_alone() {
    let kind = |value| {
        RuleKind::of(&RuleChange::spells_have_blitz(Filter::All(Box::leak(
            Box::new([Filter::Types(vellum_card::Types::CREATURE), value]),
        ))))
    };
    let at_least = vellum_card::prelude::mana_value_at_least(4);
    assert_eq!(kind(at_least), Ok(RuleKind::KeyedCost));
    let at_most = vellum_card::prelude::mana_value_at_most(4);
    assert_eq!(kind(at_most), Err(Unchecked::Filter));
    assert_eq!(kind(Filter::Tapped), Err(Unchecked::Filter));
}

/// What a creature spell costs may depend on its power, beside characteristics that X leaves alone.
/// A power read of anything but a number, or beside a mana value, is refused.
#[test]
fn a_cost_change_compares_a_creature_spells_power_with_a_number() {
    use vellum_card::{Comparison, SpellCost, Stat, StatValue};
    const POWER: Filter = Filter::stat(Stat::Power, Comparison::AtLeast, StatValue::Number(4));
    const SOURCE: Filter = Filter::stat(Stat::Power, Comparison::MoreThan, StatValue::SourcePower);
    const COSTLY: Filter = Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(4));
    const CREATURE: Filter = Filter::Types(vellum_card::Types::CREATURE);
    let kind = |spells| {
        RuleKind::of(&RuleChange::spell_costs(
            Players::You,
            spells,
            SpellCost::Less(2),
        ))
    };
    assert_eq!(
        kind(Filter::All(&[CREATURE, POWER])),
        Ok(RuleKind::SpellCost)
    );
    for refused in [
        Filter::All(&[CREATURE, SOURCE]),
        Filter::All(&[CREATURE, POWER, COSTLY]),
        Filter::All(&[Filter::Tapped, POWER]),
    ] {
        assert_eq!(kind(refused), Err(Unchecked::Filter), "{refused:?}");
    }
}

/// What a spell costs may depend on any comparison of its mana value, whose reader tries each X,
/// and on whether it is multicolored. A permission to cast it for another cost still takes only
/// an upper limit.
#[test]
fn a_cost_change_compares_a_spells_mana_value_either_way() {
    use vellum_card::{Comparison, ManaCost, SpellCost, Stat, StatValue};
    let from_six = Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(6));
    for spells in [from_six, Filter::Multicolored] {
        let rule = RuleChange::spell_costs(Players::You, spells, SpellCost::Less(2));
        assert_eq!(RuleKind::of(&rule), Ok(RuleKind::SpellCost), "{spells:?}");
    }
    let prime = Filter::stat(Stat::ManaValue, Comparison::Prime, StatValue::Number(0));
    let rule = RuleChange::spell_costs(Players::You, prime, SpellCost::Less(2));
    assert_eq!(RuleKind::of(&rule), Err(Unchecked::Filter));
    let free = RuleChange {
        players: Players::You,
        what: Governed::AlternativeCost {
            spells: from_six,
            from: None,
            cost: Some(ManaCost::NONE),
            parts: &[],
            nth: None,
            own_turn: false,
            once_each_turn: false,
        },
        when: When::AsUsual,
    };
    assert_eq!(RuleKind::of(&free), Err(Unchecked::Filter));
}

/// "All creatures attack enchanted creature's controller each combat if able." is read of the
/// permanents that say it, so a resolved effect, which leaves no such permanent, can't start it.
/// "Each opponent" is read for the owner of a creature that an effect names, never of a group.
#[test]
fn only_a_static_ability_makes_creatures_attack_the_enchanted_creatures_controller() {
    const fn attack(players: Players) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AttacksPlayerIfAble(Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: Filter::Types(vellum_card::Types::CREATURE),
            }),
            when: When::AsUsual,
        }
    }
    static HOSTS: RuleChange = attack(Players::ControllerOf(Objects::AttachedTo));
    static OPPONENTS: RuleChange = attack(Players::EachOpponent);
    static YOU: RuleChange = attack(Players::You);
    let numbered = |ability: &Ability| named_by(ability, &mut RuleChanges::default());
    assert_eq!(RuleKind::of(&HOSTS), Ok(RuleKind::AttacksHostsController));
    assert_eq!(numbered(&Ability::rule_change(&HOSTS)), Ok(Replaces::NONE));
    assert_eq!(
        numbered(&Ability::rule_change(&OPPONENTS)),
        Err(Unchecked::Rule)
    );
    // An effect that resolves keeps the player it calls "you".
    assert_eq!(RuleKind::of(&YOU), Ok(RuleKind::MustAttack));
    assert_eq!(numbered(&Ability::rule_change(&YOU)), Err(Unchecked::Rule));
    assert_eq!(
        numbered(&Ability::spell().starting(&HOSTS)),
        Err(Unchecked::Rule)
    );
}

/// "Until end of turn, your opponents and creatures your opponents control with hexproof can be the
/// targets of ... abilities you control" is for the player who says it, and its filter may read
/// nothing of the object that said it, which has left when a target is chosen.
#[test]
fn hexproof_is_ignored_for_the_permanents_a_filter_can_find() {
    let ignored = |players, filter| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::IgnoreOpponentHexproofFor(filter),
            when: When::AsUsual,
        })
    };
    let creature = Filter::Types(vellum_card::Types::CREATURE);
    assert_eq!(
        ignored(Players::You, creature),
        Ok(RuleKind::IgnoresOpponentHexproof)
    );
    assert_eq!(
        ignored(Players::EachPlayer, creature),
        Err(Unchecked::Players)
    );
    assert_eq!(
        ignored(Players::You, Filter::OneOf(&Objects::This)),
        Err(Unchecked::Filter)
    );
}

/// "Target player can't play lands this turn", which only a resolving effect says, and "each opponent
/// who controls more lands than you can't play lands". "That player" is nobody a reader finds.
#[test]
fn a_ban_on_land_plays_names_a_target_or_whoever_controls_more() {
    let ban = |players| {
        RuleKind::of(&RuleChange {
            players,
            what: Governed::PlayLands,
            when: When::Never,
        })
    };
    for players in [
        Players::Target(vellum_card::SpecIx::new(0)),
        Players::OpponentsControllingMore(vellum_card::Types::LAND),
    ] {
        assert_eq!(ban(players), Ok(RuleKind::CantPlayLands));
    }
    assert_eq!(ban(Players::ThatPlayer), Err(Unchecked::Players));
}
