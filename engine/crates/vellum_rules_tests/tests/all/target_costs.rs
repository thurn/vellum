//! What spells cost for each target (see CR 601.2f), through test cards shaped like the two
//! abilities of a card that reduces its controller's costs and raises its opponents' by {1} for
//! each target.
//!
//! Implements: none. Exercises the numbers of targets offered, a discount that makes a spell
//! castable, and one creature named by two instances of "target".

use vellum_card::effect::build::{
    counter, deal_damage_to, deal_damage_to_any_target, destroy, exile, modify, nth_target,
    sequence, target, this,
};
use vellum_card::phrases::{instant_or_sorcery, targets_this};
use vellum_card::{
    Ability, Amount, CardDef, Castings, Cost, Duration, Effect, Face, FaceIx, Filter, Keywords,
    ManaCost, Modal, Mode, ModeCount, Modification, Players, RuleChange, SpecIx, SpellCost, Stat,
    TargetKind, TargetSpec, Trigger, Types, Zone,
};

use super::LAND;
use super::cast::{Game, object_index};
use crate::facade::decision::Choice;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile};

static BREAK: CardDef = vellum_card::card(
    "Test Priced Break",
    &[Face {
        cost: ManaCost::new(0, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature().range(0, 3))
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A {2}{W} instant with two instances of "target".
static PAIR: CardDef = vellum_card::card(
    "Test Priced Pair",
    &[Face {
        cost: ManaCost::new(2, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
            .effect(&sequence(&[destroy(target()), destroy(nth_target(1))]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {3}{W} for up to three creatures.
static SWEEP: CardDef = vellum_card::card(
    "Test Priced Sweep",
    &[Face {
        cost: ManaCost::new(3, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature().range(0, 3))
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {3}{W} for up to three creatures with total power 3 or less: only one bear fits.
static LIGHT: CardDef = vellum_card::card(
    "Test Priced Light",
    &[Face {
        cost: ManaCost::new(3, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(
                &TargetSpec::creature()
                    .range(0, 3)
                    .total_at_most(Stat::Power, &Amount::Fixed(3)),
            )
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {2}{W}: "Choose one or both — Destroy target creature. / Tap target creature."
static CHOICE: CardDef = vellum_card::card(
    "Test Priced Choice",
    &[Face {
        cost: ManaCost::new(2, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::modal(&Modal::choose(
            ModeCount::range(1, 2),
            &[
                Mode::new(&destroy(target()), &[TargetSpec::creature()]),
                Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
            ],
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {2}{W}: "This spell costs {1}{W} more to cast for each target beyond the first. Destroy any
/// number of target creatures."
static STRIVE: CardDef = vellum_card::card(
    "Test Priced Strive",
    &[Face {
        cost: ManaCost::new(2, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::PerExtraTarget(&ManaCost::new(1, [1, 0, 0, 0, 0, 0])),
            ))
            .on_the_stack()
            .strive(),
            Ability::spell()
                .target(&TargetSpec::creature().range(0, u8::MAX))
                .effect(&destroy(target())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Spells cost {1} more to cast."
static THORN: CardDef = vellum_card::card(
    "Test Priced Thorn",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Any,
            SpellCost::More(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CHEAPEN: CardDef = vellum_card::card(
    "Test Priced Cheapen",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessPerTarget(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TAX: CardDef = vellum_card::card(
    "Test Priced Tax",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::MorePerTarget(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = vellum_card::card(
    "Test Priced Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Creature with "Each instant and sorcery spell you cast costs {1} less to cast for each
/// creature it targets" and heroic hexproof.
static THAUMATURGE: CardDef = vellum_card::card(
    "Test Priced Thaumaturge",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(1),
        abilities: &[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                instant_or_sorcery(),
                SpellCost::LessPerCreatureTarget(1),
            )),
            Ability::triggered(&Trigger::casts(Players::You, targets_this()))
                .heroic()
                .effect(&modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::HEXPROOF)],
                    Duration::EndOfTurn,
                )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {1}{W} instant: deal 1 damage to any target (creature or player).
static PING: CardDef = vellum_card::card(
    "Test Priced Ping",
    &[Face {
        cost: ManaCost::new(1, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {2}{W} instant targeting one creature and one player.
static MIXED: CardDef = vellum_card::card(
    "Test Priced Mixed",
    &[Face {
        cost: ManaCost::new(2, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::player()])
            .effect(&sequence(&[
                Effect::Tap(target()),
                deal_damage_to(Players::Target(SpecIx::new(1)), 1),
            ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {1}{W} instant targeting a creature card in a graveyard.
static GRAVE: CardDef = vellum_card::card(
    "Test Priced Grave",
    &[Face {
        cost: ManaCost::new(1, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&exile(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {1}{W} instant targeting a spell on the stack.
static COUNTER: CardDef = vellum_card::card(
    "Test Priced Counter",
    &[Face {
        cost: ManaCost::new(1, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A creature land (both Land and Creature types on the battlefield).
static CREATURE_LAND: CardDef = vellum_card::card(
    "Test Priced Dryad Land",
    &[Face {
        types: Types::LAND.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// Artifact with an activated ability "{2}{W}: Tap target creature."
static ROD: CardDef = vellum_card::card(
    "Test Priced Rod",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::mana(ManaCost::new(2, [1, 0, 0, 0, 0, 0])))
                .target(&TargetSpec::creature())
                .effect(&Effect::Tap(target())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BREAK,
    &PAIR,
    &SWEEP,
    &LIGHT,
    &CHOICE,
    &STRIVE,
    &THORN,
    &CHEAPEN,
    &TAX,
    &BEAR,
    &THAUMATURGE,
    &PING,
    &MIXED,
    &GRAVE,
    &COUNTER,
    &CREATURE_LAND,
    &ROD,
]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (4, BREAK.name),
    (4, PAIR.name),
    (4, SWEEP.name),
    (4, LIGHT.name),
    (4, CHOICE.name),
    (4, STRIVE.name),
    (2, THORN.name),
    (2, CHEAPEN.name),
    (2, TAX.name),
    (4, BEAR.name),
    (4, THAUMATURGE.name),
    (2, PING.name),
    (2, MIXED.name),
    (2, GRAVE.name),
    (2, COUNTER.name),
    (2, CREATURE_LAND.name),
    (2, ROD.name),
];

/// `spell` in hand, `lands` lands, and three bears on the other player's battlefield.
fn board(spell: &CardDef, lands: usize) -> (Game, Slot, Vec<Slot>, Vec<Slot>) {
    board_of(spell, lands, 3)
}

fn board_of(spell: &CardDef, lands: usize, bears: usize) -> (Game, Slot, Vec<Slot>, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, spell.name, Zone::Hand);
    let lands = (0..lands)
        .map(|_| g.give(g.me, LAND.name, Zone::Battlefield))
        .collect();
    let bears = (0..bears)
        .map(|_| g.give(g.them, BEAR.name, Zone::Battlefield))
        .collect();
    (g, spell, lands, bears)
}

fn begin(g: &mut Game, slot: Slot) {
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
}

fn numbers(d: &Decision) -> Vec<u8> {
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

/// [`board`] with the discount for each target on the battlefield.
fn cheapened(spell: &CardDef, lands: usize) -> (Game, Slot, Vec<Slot>, Vec<Slot>) {
    let mut board = board(spell, lands);
    let me = board.0.me;
    board.0.give(me, CHEAPEN.name, Zone::Battlefield);
    board
}

/// The bear offered now, which stands for those like it.
fn offered_bear(g: &mut Game, bears: &[Slot]) -> Slot {
    let d = g.current();
    let offered = |&bear: &Slot| object_index(&d, bear).is_some();
    bears
        .iter()
        .copied()
        .find(offered)
        .expect("a bear is offered")
}

fn tapped(g: &Game, lands: &[Slot]) -> usize {
    lands.iter().filter(|&&l| g.s.object(l).is_tapped()).count()
}

/// {W} and {1} for each target: three lands pay for two targets, not three.
#[test]
fn a_tax_for_each_target_limits_the_targets_offered() {
    let (mut g, spell, _, _) = board(&BREAK, 3);
    g.give(g.them, TAX.name, Zone::Battlefield);
    begin(&mut g, spell);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    assert_eq!(numbers(&d), [0, 1, 2]);
}

/// {2}{W} less {1} for each of two targets is {W}: one land casts it.
#[test]
fn a_discount_for_each_target_makes_a_spell_castable() {
    let (mut g, spell, lands, _) = board(&PAIR, 1);
    g.give(g.me, CHEAPEN.name, Zone::Battlefield);
    begin(&mut g, spell);
    while g.current().kind == DecisionKind::Target {
        // The second instance names another bear than the first, the last one offered.
        let last = g.current().len() - 1;
        g.choose(Choice::at(last));
    }
    assert_eq!(tapped(&g, &lands), 1);
}

/// One creature named by both instances of "target" is one target: {1}{W}.
#[test]
fn one_creature_targeted_twice_counts_once() {
    let (mut g, spell, lands, bears) = board(&PAIR, 2);
    g.give(g.me, CHEAPEN.name, Zone::Battlefield);
    begin(&mut g, spell);
    let first = offered_bear(&mut g, &bears);
    while g.current().kind == DecisionKind::Target {
        let same = object_index(&g.current(), first).expect("the same bear is offered");
        g.choose(same);
    }
    assert_eq!(tapped(&g, &lands), 2);
}

/// {3}{W} less {1} for each target: two lands pay for two or three targets, not for one or none.
#[test]
fn a_discount_offers_only_the_numbers_of_targets_that_leave_the_spell_payable() {
    let (mut g, spell, lands, _) = cheapened(&SWEEP, 2);
    begin(&mut g, spell);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    assert_eq!(numbers(&d), [2, 3]);
    g.pick(Opt::Number(3));
    while g.current().kind == DecisionKind::Target {
        g.choose(Choice::at(0));
    }
    // Three targets leave {W}.
    assert_eq!(tapped(&g, &lands), 1);
}

/// The spell is not offered where even every target it can have leaves too much to pay.
#[test]
fn a_discount_that_is_too_small_offers_nothing() {
    let (mut g, spell, _, _) = cheapened(&SWEEP, 1);
    assert!(g.offers_cast(spell), "three targets leave one white mana");
    let (mut g, spell, _, _) = board_of(&SWEEP, 1, 2);
    g.give(g.me, CHEAPEN.name, Zone::Battlefield);
    assert!(!g.offers_cast(spell), "two targets leave two mana");
    // One bear alone fits a total power of 3, so the cost is at least {2}{W}.
    let (mut g, spell, _, _) = cheapened(&LIGHT, 2);
    assert!(!g.offers_cast(spell));
    let (mut g, spell, _, _) = cheapened(&LIGHT, 3);
    assert!(g.offers_cast(spell));
}

/// {2}{W} with one mode costs {1}{W}, and with both, on two creatures, {W}.
#[test]
fn a_discount_offers_the_modes_that_leave_the_spell_payable() {
    let (mut g, spell, lands, _) = cheapened(&CHOICE, 1);
    begin(&mut g, spell);
    let d = g.current();
    assert_eq!((d.kind, numbers(&d)), (DecisionKind::Mode, vec![0, 1]));
    g.pick(Opt::Number(0));
    // One mode alone would cost {1}{W}, so the second is the only answer left, and the like
    // bears are chosen without asking: another for each mode, or {1}{W} would be due.
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(tapped(&g, &lands), 1);

    let (mut g, spell, _, _) = cheapened(&CHOICE, 2);
    begin(&mut g, spell);
    g.pick(Opt::Number(0));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Mode);
    assert_eq!(d.len(), 2, "to stop at one mode, or to choose the other");
}

/// {2}{W} costs {W}{1} with one target and {W}{W}{1} with two, as each target beyond the first
/// adds {1}{W} and takes {1} off.
#[test]
fn a_discount_and_a_strive_cost_are_counted_together() {
    let (mut g, spell, _, _) = cheapened(&STRIVE, 1);
    assert!(!g.offers_cast(spell));
    let (mut g, spell, _, _) = cheapened(&STRIVE, 2);
    begin(&mut g, spell);
    let d = g.current();
    assert_ne!(
        d.kind,
        DecisionKind::TargetCount,
        "one target is the only number payable"
    );
    let (mut g, spell, _, _) = cheapened(&STRIVE, 3);
    begin(&mut g, spell);
    assert_eq!(numbers(&g.current()), [0, 1, 2]);
}

/// {W} with an increase of {1} costs {W} for one target: reductions come after increases.
#[test]
fn a_discount_takes_off_an_increase() {
    let (mut g, spell, _, _) = cheapened(&BREAK, 1);
    g.give(g.me, THORN.name, Zone::Battlefield);
    begin(&mut g, spell);
    assert_eq!(numbers(&g.current()), [1, 2, 3]);
}

/// Two creature-target reducers stack: {2}{W} targeting one creature costs {W}, and mixed targets
/// (one creature, one player) count only the creature.
#[test]
fn two_creature_target_reducers_and_mixed_targets() {
    let (mut g, spell, lands, bears) = board_of(&MIXED, 1, 1);
    g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    assert!(
        !g.offers_cast(spell),
        "one reducer leaves {{1}}{{W}} because the player target does not count"
    );
    g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    assert!(
        g.offers_cast(spell),
        "two reducers take {{2}} off for the creature"
    );
    begin(&mut g, spell);
    if g.current().kind == DecisionKind::Target {
        let bear = object_index(&g.current(), bears[0]).expect("bear is offered");
        g.choose(bear);
    }
    if g.current().kind == DecisionKind::Target {
        g.choose(Choice::at(0));
    }
    assert_eq!(tapped(&g, &lands), 1);

    // With one land and one reducer, a {1}{W} "any target" spell can target only creatures, not players.
    let (mut g, ping, lands, bears) = board_of(&PING, 1, 1);
    g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    assert!(g.offers_cast(ping));
    begin(&mut g, ping);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    assert!(object_index(&d, bears[0]).is_some());
    assert!(
        (0..d.len()).all(|i| !matches!(d.candidates.option(Choice::at(i)), Some(Opt::Player(_)))),
        "players are not offered when only creature targets leave the spell payable"
    );
    g.choose(object_index(&d, bears[0]).unwrap());
    assert_eq!(tapped(&g, &lands), 1);
}

/// Players, spells on the stack, and creature cards in graveyards are never counted as creatures.
#[test]
fn non_creature_permanent_targets_do_not_reduce_cost() {
    // Creature card in a graveyard is not a creature permanent.
    let (mut g, grave, _, _) = board_of(&GRAVE, 1, 0);
    g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Graveyard);
    assert!(
        !g.offers_cast(grave),
        "{{1}}{{W}} is not reduced by a graveyard card"
    );

    // A spell on the stack is not a creature permanent.
    let (mut g, ping, _, _) = board_of(&PING, 3, 1);
    let counter = g.give(g.me, COUNTER.name, Zone::Hand);
    g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    // Cast PING targeting a player (costs {1}{W} = 2 lands), leaving 1 land untapped.
    begin(&mut g, ping);
    let d = g.current();
    let player_opt = (0..d.len())
        .find(|&i| matches!(d.candidates.option(Choice::at(i)), Some(Opt::Player(_))))
        .expect("player is offered");
    g.choose(Choice::at(player_opt));
    // With 1 land left, {1}{W} COUNTER targeting the spell on the stack is not castable.
    assert!(
        !g.offers_cast(counter),
        "{{1}}{{W}} counterspell is not reduced by targeting a spell"
    );
}

/// A creature land on the battlefield counts as a creature target.
#[test]
fn creature_land_counts_as_creature_target() {
    let (mut g, ping, lands, _) = board_of(&PING, 1, 0);
    let dryad = g.give(g.them, CREATURE_LAND.name, Zone::Battlefield);
    g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    assert!(g.offers_cast(ping));
    begin(&mut g, ping);
    let d = g.current();
    if d.kind == DecisionKind::Target {
        let target = object_index(&d, dryad).expect("creature land is offered");
        g.choose(target);
    }
    assert_eq!(tapped(&g, &lands), 1);
}

/// An activated ability targeting a creature is not reduced by a spell-cost reducer.
#[test]
fn activated_ability_is_not_reduced_by_creature_target_reducer() {
    let (mut g, _, _, _) = board_of(&BREAK, 2, 1);
    g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    let rod = g.give(g.me, ROD.name, Zone::Battlefield);
    let d = g.current();
    assert!(
        !(0..d.len()).any(|i| matches!(
            d.candidates.option(Choice::at(i)),
            Some(Opt::Activate { slot, .. }) if slot == rod
        )),
        "activated ability costing {{2}}{{W}} is not castable with 2 lands"
    );
}

/// Casting a reduced spell targeting the reducer triggers its heroic ability.
#[test]
fn heroic_triggers_when_casting_reduced_spell_on_source() {
    let (mut g, ping, lands, _) = board_of(&PING, 1, 0);
    let thaum = g.give(g.me, THAUMATURGE.name, Zone::Battlefield);
    assert!(g.offers_cast(ping));
    begin(&mut g, ping);
    if g.current().kind == DecisionKind::Target {
        let target = object_index(&g.current(), thaum).expect("thaumaturge is offered");
        g.choose(target);
    }
    assert_eq!(tapped(&g, &lands), 1);
    assert_eq!(g.s.stack().len(), 2, "heroic trigger sits above the spell");
    g.pass_both();
    assert!(
        g.s.derived(thaum).keywords.contains(Keywords::HEXPROOF),
        "heroic grants hexproof before the spell resolves"
    );
}
