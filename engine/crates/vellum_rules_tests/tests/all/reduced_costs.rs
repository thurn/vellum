//! Costs that a choice of the caster or a permanent's power lowers, played through the casting
//! and activation decisions with test cards: which options a player with little mana is offered,
//! and what is paid.

use vellum_card::definition::card;
use vellum_card::effect::build::{change_rule, gain_life, nth_target, sequence, target, you};
use vellum_card::{
    Ability, AbilityCost, AbilitySources, Amount, CardDef, CastingKind, CastingOption, Comparison,
    Condition, Cost, CostPart, CostedAbilities, Duration, Effect, Face, FaceIx, Filter, Modal,
    Mode, ModeCount, ObjectAbility, Objects, Players, RuleChange, SpellCost, Stat, StatValue,
    TargetKind, TargetSpec, Types, mana,
};

use super::cast::{BEAR, Game, ISLAND, index_of, object_index};
use crate::facade::card::Castings;
use crate::facade::ids::Slot;
use crate::facade::state::{Tracker, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile};

static LESS: RuleChange = RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(2));

/// {2}{U} Sorcery. Bargain. This spell costs {2} less to cast if it's bargained. You gain 1 life.
static BARGAINED: CardDef = card(
    "Test Bargained Discount",
    &[Face {
        cost: mana("{2}{U}"),
        types: Types::SORCERY,
        casting: &[CastingOption::Bargain],
        abilities: &[
            Ability::rule_change(&LESS)
                .on_the_stack()
                .only_if(&Condition::Paid(CastingKind::Bargain)),
            Ability::spell().effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// The same, but it costs {2} less if it isn't bargained.
static UNBARGAINED: CardDef = card(
    "Test Unbargained Discount",
    &[Face {
        cost: mana("{2}{U}"),
        types: Types::SORCERY,
        casting: &[CastingOption::Bargain],
        abilities: &[
            Ability::rule_change(&LESS)
                .on_the_stack()
                .only_if(&Condition::Not(&Condition::Paid(CastingKind::Bargain))),
            Ability::spell().effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static LATER_LESS: RuleChange =
    RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(2));
static LATER_FLOOR: RuleChange =
    RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::AtLeast(1));

/// {2}{U} Sorcery. Choose one — You gain 1 life; or spells you cast this turn cost {2} less to
/// cast, and each that would cost less than one mana costs one mana.
static LATER_DISCOUNT: CardDef = card(
    "Test Later Discount",
    &[Face {
        cost: mana("{2}{U}"),
        types: Types::SORCERY,
        abilities: &[Ability::modal(&Modal::choose_one(&[
            Mode::new(&gain_life(you(), 1), &[]),
            Mode::new(
                &sequence(&[
                    change_rule(&LATER_LESS, Duration::EndOfTurn),
                    change_rule(&LATER_FLOOR, Duration::EndOfTurn),
                ]),
                &[],
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An artifact to sacrifice, which makes no mana.
static RELIC: CardDef = card(
    "Test Relic",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// 3/3. Activated abilities of creatures you control cost {X} less to activate, where X is this
/// creature's power. This effect can't reduce the mana in that cost to less than one mana.
static LEADER: CardDef = card(
    "Test Leader",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::rule_change(&RuleChange::ability_costs_less_by(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                mana_abilities: true,
                less: 0,
                min_mana: 1,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
            &Amount::Power(Objects::This),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// 1/1. "{X}, Sacrifice a creature: You gain X life."
static ZEALOT: CardDef = card(
    "Test Zealot",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::of(
            mana("{X}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::X,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Activated abilities of creatures you control cost {2} less to activate.
static GROUNDS: CardDef = card(
    "Test Grounds",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                mana_abilities: true,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {U} 1/1. "{2}{U/P}: You gain 1 life." Power-up — {3}{U}: You gain 1 life. "{4}: You gain 1
/// life."
static ADEPT: CardDef = card(
    "Test Adept",
    &[Face {
        cost: mana("{U}"),
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::activated(Cost::mana(mana("{2}{U/P}"))).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(mana("{3}{U}")))
                .effect(&gain_life(you(), 1))
                .power_up(),
            Ability::activated(Cost::mana(mana("{4}"))).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// 1/1. "{3}: Tap target creature."
static TAPPER: CardDef = card(
    "Test Tapper",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Abilities you activate that target a creature cost {X} less to activate, where X is that
/// creature's power.
static AIMED: CardDef = card(
    "Test Aimed Discount",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::ability_costs_less_by(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Any,
                targeting: Some(&Filter::Types(Types::CREATURE)),
            },
            &Amount::Power(target()),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// 0/4. "{3}: Tap two target creatures." "{3}: Tap target creature. Tap another target creature."
/// "{X}{2}: Tap target creature. You gain X life." "{4}: Tap target creature." "{3}: Tap up to two
/// target creatures." "{3}: Choose one or both — • Tap target creature. • Untap target creature."
static TEAM_TAPPER: CardDef = card(
    "Test Team Tapper",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(4),
        abilities: &[
            Ability::activated(Cost::mana(mana("{3}")))
                .target(&TargetSpec::exactly(2, TargetKind::Permanent, CREATURE))
                .effect(&Effect::Tap(target())),
            Ability::activated(Cost::mana(mana("{3}")))
                .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
                .effect(&sequence(&[
                    Effect::Tap(target()),
                    Effect::Tap(nth_target(1)),
                ])),
            Ability::activated(Cost::mana(mana("{X}{2}")))
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    Effect::Tap(target()),
                    Effect::GainLife {
                        player: you(),
                        amount: Amount::X,
                    },
                ])),
            Ability::activated(Cost::mana(mana("{4}")))
                .target(&TargetSpec::creature())
                .effect(&Effect::Tap(target())),
            Ability::activated(Cost::mana(mana("{3}")))
                .target(&TargetSpec::up_to(2, TargetKind::Permanent, CREATURE))
                .effect(&Effect::Tap(target())),
            Ability::activated_modal(
                Cost::mana(mana("{3}")),
                &Modal::choose(
                    ModeCount::range(1, 2),
                    &[
                        Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
                        Mode::new(&Effect::Untap(target()), &[TargetSpec::creature()]),
                    ],
                ),
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Abilities that target a creature with power 2 or greater cost {2} more to activate.
static WARDEN: CardDef = card(
    "Test Warden",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 2,
                only: CostedAbilities::Any,
                targeting: Some(&Filter::All(&[
                    CREATURE,
                    Filter::Stat {
                        stat: Stat::Power,
                        cmp: Comparison::AtLeast,
                        value: StatValue::Number(2),
                    },
                ])),
            },
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &TEAM_TAPPER,
    &WARDEN,
    &TAPPER,
    &AIMED,
    &ISLAND,
    &BEAR,
    &BARGAINED,
    &UNBARGAINED,
    &LATER_DISCOUNT,
    &RELIC,
    &LEADER,
    &ZEALOT,
    &ADEPT,
    &GROUNDS,
]);
const DECK: &Decklist = &[
    (10, ISLAND.name),
    (4, TAPPER.name),
    (4, TEAM_TAPPER.name),
    (4, WARDEN.name),
    (4, AIMED.name),
    (4, BEAR.name),
    (4, BARGAINED.name),
    (4, UNBARGAINED.name),
    (4, LATER_DISCOUNT.name),
    (4, RELIC.name),
    (4, LEADER.name),
    (4, ZEALOT.name),
    (4, ADEPT.name),
    (2, GROUNDS.name),
];

/// A game in which the player to act has `islands` Islands and a relic, and `spell` in hand.
fn with_spell(islands: usize, spell: &CardDef) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..islands {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    g.give(g.me, RELIC.name, Zone::Battlefield);
    let spell = g.give(g.me, spell.name, Zone::Hand);
    (g, spell)
}

/// Whether `spell` may be cast without bargain, and with it.
fn offered(g: &mut Game, spell: Slot) -> [bool; 2] {
    let d = g.current();
    [Castings::NONE, Castings::only(0)].map(|costs| {
        let cast = Opt::cast(spell, FaceIx::FRONT, costs);
        index_of(&d, cast).is_some()
    })
}

/// The caster says whether the spell is bargained before its total cost is found (see CR 601.2b
/// and see CR 601.2f), so a discount for it makes only that way affordable.
#[test]
fn a_spell_affordable_only_when_bargained_is_offered_that_way_alone() {
    let (mut g, spell) = with_spell(1, &BARGAINED);
    assert_eq!(offered(&mut g, spell), [false, true]);
    g.pick(Opt::cast(spell, FaceIx::FRONT, Castings::only(0)));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);

    let (mut g, spell) = with_spell(3, &BARGAINED);
    assert_eq!(offered(&mut g, spell), [true, true]);
}

#[test]
fn a_spell_that_costs_less_unless_bargained_is_offered_without_it_alone() {
    let (mut g, spell) = with_spell(1, &UNBARGAINED);
    assert_eq!(offered(&mut g, spell), [true, false]);
    let (mut g, spell) = with_spell(3, &UNBARGAINED);
    assert_eq!(offered(&mut g, spell), [true, true]);
}

/// A discount that a mode gives later spells starts as the spell resolves, so it takes nothing
/// off that spell's own cost, in a game whose other spells do lower their own. The game numbers
/// each rule change of the mode, not only the first.
#[test]
fn a_discount_that_a_mode_starts_is_for_later_spells_only() {
    let (mut g, spell) = with_spell(2, &LATER_DISCOUNT);
    assert!(!offered(&mut g, spell)[0]);
    let (mut g, spell) = with_spell(3, &LATER_DISCOUNT);
    assert!(offered(&mut g, spell)[0]);
    assert!(g.t.rule_id(&LATER_LESS).is_some());
    assert!(g.t.rule_id(&LATER_FLOOR).is_some());
}

/// The total cost is locked in (see CR 601.2f) before any of it is paid: sacrificing the
/// creature that lowers the cost of {X} changes neither how much is taken off nor the one mana
/// that its reduction has to leave.
#[test]
fn sacrificing_what_lowers_a_cost_of_x_leaves_the_cost_as_it_was() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let islands = [0; 3].map(|_| g.give(g.me, ISLAND.name, Zone::Battlefield));
    let leader = g.give(g.me, LEADER.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let zealot = g.give(g.me, ZEALOT.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: zealot,
        ability: ObjectAbility::own(0),
    });
    let d = g.current();
    // Three Islands pay for an X of 6, less 3.
    assert_eq!(d.len(), 7);
    g.pick(Opt::Number(3));
    g.pick_object(leader);
    assert_eq!(g.s.object(leader).zone(), Zone::Graveyard);
    let tapped = islands
        .iter()
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count();
    assert_eq!(tapped, 1);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 23);
}

/// A game in which the player to act has `islands` Islands, the leader and an adept.
fn with_adept(islands: usize) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let islands = (0..islands)
        .map(|_| g.give(g.me, ISLAND.name, Zone::Battlefield))
        .collect();
    g.give(g.me, LEADER.name, Zone::Battlefield);
    let adept = g.give(g.me, ADEPT.name, Zone::Battlefield);
    (g, adept, islands)
}

/// A symbol paid with life is no mana (see CR 107.4f), so a reduction that has to leave one mana
/// leaves one of the {2}, both in what is offered and in what is paid.
#[test]
fn one_mana_is_left_beside_a_phyrexian_symbol_paid_with_life() {
    let ability = ObjectAbility::own(0);
    let (mut g, slot, _) = with_adept(0);
    let d = g.current();
    assert!(index_of(&d, Opt::Activate { slot, ability }).is_none());

    let (mut g, slot, islands) = with_adept(1);
    g.pick(Opt::Activate { slot, ability });
    let d = g.current();
    // With {U}, the {2} costs nothing. With 2 life, it costs {1}.
    assert_eq!(d.len(), 2);
    g.pick(Opt::Number(1));
    assert!(g.s.object(islands[0]).is_tapped());
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 19);
}

/// A power-up ability costs the creature's mana cost less in the turn it entered, and the floor
/// counts what that leaves: {3}, of which the leader's 3 leaves {1}.
#[test]
fn one_mana_is_left_of_a_power_up_cost_in_the_turn_its_creature_entered() {
    let ability = ObjectAbility::own(1);
    let (mut g, slot, islands) = with_adept(1);
    let entered = g.s.permanent_at(slot).unwrap();
    g.s.track(&g.t, Tracker::EnteredThisTurn, entered);
    g.pick(Opt::Activate { slot, ability });
    assert!(g.s.object(islands[0]).is_tapped());
}

/// The player may apply the reductions in any order (see CR 601.2f). The leader's takes three of
/// the {4} and has to leave one, and the enchantment's, which says nothing of the kind, takes
/// that. `XMage` and Forge both leave one mana, so no card's scenario asks this.
#[test]
fn a_reduction_without_a_floor_takes_the_mana_that_another_had_to_leave() {
    let ability = ObjectAbility::own(2);
    let (mut g, slot, _) = with_adept(0);
    let d = g.current();
    assert!(index_of(&d, Opt::Activate { slot, ability }).is_none());
    g.give(g.me, GROUNDS.name, Zone::Battlefield);
    g.pick(Opt::Activate { slot, ability });
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// A reduction by a number of the target is read of the target chosen (see CR 601.2f): with one
/// Island, a {3} ability can target the 2/2 and not the 1/1 that has it, and pays {1}.
#[test]
fn a_reduction_by_the_targets_power_is_read_of_the_target_chosen() {
    let ability = ObjectAbility::own(0);
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let island = g.give(g.me, ISLAND.name, Zone::Battlefield);
    let slot = g.give(g.me, TAPPER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let d = g.current();
    assert!(index_of(&d, Opt::Activate { slot, ability }).is_none());

    g.give(g.me, AIMED.name, Zone::Battlefield);
    g.pick(Opt::Activate { slot, ability });
    assert!(g.s.object(island).is_tapped());
    g.pass_both();
    assert!(g.s.object(bear).is_tapped());
    assert!(!g.s.object(slot).is_tapped());
}

/// A game in which the player to act has `islands` Islands, the team tapper, whose slot is
/// returned first, and `others`, whose slots follow in their order.
fn with_team(islands: usize, others: &[&CardDef]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..islands {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    let team = g.give(g.me, TEAM_TAPPER.name, Zone::Battlefield);
    let others = (others.iter())
        .map(|card| g.give(g.me, card.name, Zone::Battlefield))
        .collect();
    (g, team, others)
}

/// Whether the ability of `slot` at `index` is offered.
fn activates(g: &mut Game, slot: Slot, index: u8) -> bool {
    let ability = ObjectAbility::own(index);
    let d = g.current();
    index_of(&d, Opt::Activate { slot, ability }).is_some()
}

/// Starts to activate the ability of `slot` at `index`.
fn activate(g: &mut Game, slot: Slot, index: u8) {
    let ability = ObjectAbility::own(index);
    g.pick(Opt::Activate { slot, ability });
}

/// The objects that the open question offers as targets.
fn offered_among(g: &mut Game, slots: &[Slot]) -> Vec<Slot> {
    let d = g.current();
    (slots.iter().copied())
        .filter(|&slot| object_index(&d, slot).is_some())
        .collect()
}

/// X is chosen before the targets (see CR 601.2b and see CR 601.2c), so each X is priced with what
/// the best target takes off: with one Island and a 2/2 to target, {X}{2} costs {X}.
#[test]
fn an_x_is_offered_that_only_a_targets_reduction_makes_payable() {
    let (mut g, team, others) = with_team(1, &[&AIMED, &BEAR]);
    activate(&mut g, team, 2);
    assert_eq!(g.current().len(), 2, "an X of 0 or 1");
    g.pick(Opt::Number(1));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
    assert!(g.s.object(others[1]).is_tapped());
}

/// The best target for an X is not one whose increase takes back what it lowers: with two Islands,
/// {X}{2} costs {X}{1} aimed at the 1/1 and {X}{2} aimed at the 2/2.
#[test]
fn an_x_is_priced_with_the_increase_and_the_reduction_of_one_target() {
    let (mut g, team, others) = with_team(2, &[&AIMED, &WARDEN, &BEAR, &TAPPER]);
    activate(&mut g, team, 2);
    assert_eq!(g.current().len(), 2, "an X of 0 or 1");
    g.pick(Opt::Number(1));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
    assert!(g.s.object(others[3]).is_tapped());
}

/// The total cost is found once every target is chosen (see CR 601.2f), so the reductions of two
/// 1/1s count together: {3} costs {1}. With one of them, nobody can pay.
#[test]
fn the_reductions_of_every_target_count_together() {
    for index in [0, 1] {
        let (mut g, team, _) = with_team(1, &[&AIMED, &TAPPER]);
        assert!(!activates(&mut g, team, index));

        let (mut g, team, others) = with_team(1, &[&AIMED, &TAPPER, &TAPPER]);
        activate(&mut g, team, index);
        g.pass_both();
        assert!(g.s.object(others[1]).is_tapped());
        assert!(g.s.object(others[2]).is_tapped());
        assert!(!g.s.object(team).is_tapped());
    }
}

/// After the 2/2 is chosen, either 1/1 may be the second target, and so may the 0/4, since the 2/2
/// alone lowers {3} to {1}. After a 1/1, the 0/4 may not.
#[test]
fn a_later_target_is_priced_with_those_already_chosen() {
    for index in [0, 1] {
        let (mut g, team, others) = with_team(1, &[&AIMED, &BEAR, &TAPPER, &ADEPT]);
        let creatures = [team, others[1], others[2], others[3]];
        activate(&mut g, team, index);
        assert_eq!(offered_among(&mut g, &creatures), creatures);
        g.pick_object(others[1]);
        let left = [team, others[2], others[3]];
        assert_eq!(offered_among(&mut g, &creatures), left);

        let (mut g, team, others) = with_team(1, &[&AIMED, &BEAR, &TAPPER, &ADEPT]);
        let creatures = [team, others[1], others[2], others[3]];
        activate(&mut g, team, index);
        g.pick_object(others[2]);
        assert_eq!(offered_among(&mut g, &creatures), [others[1], others[3]]);
        g.pick_object(others[3]);
        g.pass_both();
        assert!(g.s.object(others[2]).is_tapped());
        assert!(g.s.object(others[3]).is_tapped());
    }
}

/// "Up to two target creatures" is only asked about with a number of targets that can be paid for,
/// and "one or both" modes only with modes whose targets lower the cost far enough.
#[test]
fn a_number_of_targets_or_modes_is_offered_only_if_it_can_be_paid_for() {
    // The tapper alone leaves {2}, so both 1/1s are needed.
    let (mut g, team, others) = with_team(1, &[&AIMED, &TAPPER, &TAPPER]);
    activate(&mut g, team, 4);
    g.pass_both();
    assert!(g.s.object(others[1]).is_tapped());
    assert!(g.s.object(others[2]).is_tapped());

    // One mode leaves {2}, and both together, which may have one target, leave {1}.
    let (mut g, team, others) = with_team(1, &[&AIMED, &TAPPER]);
    activate(&mut g, team, 5);
    let d = g.current();
    assert!(index_of(&d, Opt::Pass).is_none());
    g.pick(Opt::Number(0));
    g.pass_both();
    assert!(!g.s.object(others[1]).is_tapped(), "tapped, then untapped");
}

/// An ability whose cheapest increase and largest reduction come from different targets is not
/// offered for the two of them: {4} costs {4} aimed at the 2/2 and at the 0/4, and {3} aimed at a
/// 1/1.
#[test]
fn an_increase_and_a_reduction_are_counted_for_the_same_target() {
    let (mut g, team, _) = with_team(2, &[&AIMED, &WARDEN, &BEAR, &TAPPER]);
    assert!(!activates(&mut g, team, 3));
    let (mut g, team, others) = with_team(3, &[&AIMED, &WARDEN, &BEAR, &TAPPER]);
    activate(&mut g, team, 3);
    g.pass_both();
    assert!(g.s.object(others[3]).is_tapped());
}
