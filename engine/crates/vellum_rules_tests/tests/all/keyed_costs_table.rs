//! The ways to cast a spell that the `CostKeyword` table names: spectacle, surge, web-slinging,
//! jump-start and freerunning, each on a test-only card.

use vellum_card::effect::build::{
    counter, deal_damage_to, gain_life, lose_life, prevent_all_combat_damage, target,
};
use vellum_card::{
    Duration, Effect, LayerSpec, Modification, Objects, PreventSide, RuleChange, Subtype, Subtypes,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, CostKeyword, Face, FaceIx, ManaCost, Players,
    TargetKind, TargetSpec, Types,
};
use crate::facade::combat::damage;
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::{CounterKind, TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Layout, Opt, Profile,
    Replay, Scratch, State, Step, apply, next,
};

/// "Spectacle {1}"
static SPECTACLE: CardDef = vellum_card::card(
    "Test Spectacle",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(4),
        casting: &[CastingOption::keyed(
            CostKeyword::Spectacle,
            ManaCost::generic(1),
        )],
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Surge {1}"
static SURGE: CardDef = vellum_card::card(
    "Test Surge",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(4),
        casting: &[CastingOption::keyed(
            CostKeyword::Surge,
            ManaCost::generic(1),
        )],
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// Both "Spectacle {1}" and "Surge {1}".
static BOTH: CardDef = vellum_card::card(
    "Test Spectacle Surge",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(4),
        casting: &[
            CastingOption::keyed(CostKeyword::Spectacle, ManaCost::generic(1)),
            CastingOption::keyed(CostKeyword::Surge, ManaCost::generic(1)),
        ],
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 2/2 creature that costs {4}, with "Web-slinging {1}".
static SLINGER: CardDef = vellum_card::card(
    "Test Web-Slinger",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(4),
        power: Some(2),
        toughness: Some(2),
        casting: &[CastingOption::keyed(
            CostKeyword::WebSlinging,
            ManaCost::generic(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A vanilla 2/2 for {1}.
static BEAR: CardDef = vellum_card::card(
    "Test Keyed Bear",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {1} with jump-start that makes each opponent lose 1 life.
static JUMP: CardDef = vellum_card::card(
    "Test Jump-Start",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)],
        abilities: &[Ability::spell().effect(&lose_life(Players::EachOpponent, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Free sorceries: one deals 1 damage to each opponent, one gives each opponent 5 life, one
/// makes its caster lose 1 life, and one does nothing.
static PING: CardDef = vellum_card::card(
    "Test Keyed Ping",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell().effect(&deal_damage_to(Players::EachOpponent, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static HEAL: CardDef = vellum_card::card(
    "Test Keyed Heal",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell().effect(&gain_life(Players::EachOpponent, 5))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static SELF_PING: CardDef = vellum_card::card(
    "Test Keyed Self Ping",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell().effect(&lose_life(Players::You, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static NOTHING: CardDef = vellum_card::card(
    "Test Keyed Nothing",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Counter target spell." for {0}.
static COUNTER: CardDef = vellum_card::card(
    "Test Keyed Counter",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SPECTACLE, &SURGE, &BOTH, &SLINGER, &BEAR, &JUMP, &PING, &HEAL, &SELF_PING, &NOTHING,
    &COUNTER,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Spectacle"),
    (1, "Test Surge"),
    (1, "Test Spectacle Surge"),
    (1, "Test Web-Slinger"),
    (4, "Test Keyed Bear"),
    (1, "Test Jump-Start"),
    (1, "Test Keyed Ping"),
    (1, "Test Keyed Heal"),
    (1, "Test Keyed Self Ping"),
    (2, "Test Keyed Nothing"),
    (1, "Test Keyed Counter"),
];

/// A cast of `slot` with the options `costs` of its face.
const fn with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// The first option the face lists, its one keyed way.
const KEYED: Castings = Castings::only(0);

/// A game where P0 has one land, so that a {4} spell is cast only for a keyed cost of {1}.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g
}

/// Whether `slot` is offered for the cast `costs`.
fn offered(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    index_of(&g.current(), with(slot, costs)).is_some()
}

/// Answers each decision of the cast with its first candidate until its caster has priority.
fn finish_casting(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

/// Casts and resolves the free sorcery `name` for `player`.
fn cast_free(g: &mut Game, name: &str) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    finish_casting(g);
    g.pass_both();
}

#[test]
fn spectacle_is_offered_after_a_loss_of_life_even_when_more_was_gained() {
    let mut g = game();
    let spell = g.give(g.me, SPECTACLE.name, Zone::Hand);
    assert!(!offered(&mut g, spell, KEYED), "no opponent lost life");
    cast_free(&mut g, PING.name);
    cast_free(&mut g, HEAL.name);
    assert_eq!(g.s.player(g.them).life(), 24);
    // The condition counts life lost, not a net drop over the turn.
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

#[test]
fn spectacle_is_not_offered_when_only_its_caster_lost_life() {
    let mut g = game();
    let spell = g.give(g.me, SPECTACLE.name, Zone::Hand);
    cast_free(&mut g, SELF_PING.name);
    assert!(!offered(&mut g, spell, KEYED));
}

#[test]
fn surge_is_offered_only_after_another_spell_of_its_caster_this_turn() {
    let mut g = game();
    let spell = g.give(g.me, SURGE.name, Zone::Hand);
    // The spell itself is not counted: it is not cast yet as its costs are proposed.
    assert!(!offered(&mut g, spell, KEYED));
    cast_free(&mut g, NOTHING.name);
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

#[test]
fn an_opponents_spell_does_not_enable_surge() {
    let mut g = game();
    let spell = g.give(g.me, SURGE.name, Zone::Hand);
    // The opponent casts a spell this turn, then P0 has priority in their main phase again.
    g.main(g.them);
    let theirs = g.give(g.them, NOTHING.name, Zone::Hand);
    g.pick(cast(theirs));
    finish_casting(&mut g);
    g.pass_both();
    g.at(g.me, TurnStep::PrecombatMain);
    assert!(!offered(&mut g, spell, KEYED));
}

#[test]
fn spectacle_and_surge_are_never_paid_together() {
    let mut g = game();
    let spell = g.give(g.me, BOTH.name, Zone::Hand);
    cast_free(&mut g, PING.name);
    // Both conditions hold: either way is offered, but not both at once (see CR 118.9a).
    assert!(offered(&mut g, spell, Castings::only(0)));
    assert!(offered(&mut g, spell, Castings::only(1)));
    assert!(!offered(&mut g, spell, Castings::only(0).with(1)));
}

#[test]
fn web_slinging_returns_a_tapped_creature_and_needs_one() {
    let mut g = game();
    let spell = g.give(g.me, SLINGER.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let other = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell, KEYED), "no tapped creature");
    g.s.board().set_tapped(bear, true);
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    // The tapped creature returns; the untapped one stays.
    assert_eq!(g.s.object(bear).zone(), Zone::Hand);
    assert_eq!(g.s.object(other).zone(), Zone::Battlefield);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
}

#[test]
fn jump_start_casts_from_the_graveyard_by_discarding_and_exiles_the_card() {
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Graveyard);
    assert!(!offered(&mut g, spell, KEYED), "no card to discard");
    let discarded = g.give(g.me, BEAR.name, Zone::Hand);
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.object(discarded).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 19);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

#[test]
fn a_jump_started_spell_that_is_countered_is_exiled() {
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Hand);
    let answer = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    // P0 passes; P1 counters the spell.
    g.choose(Choice(0));
    g.pick(cast(answer));
    finish_casting(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 20, "the spell didn't resolve");
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

#[test]
fn jump_start_keeps_sorcery_timing_and_is_not_offered_from_the_hand() {
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Hand);
    assert!(
        !offered(&mut g, spell, KEYED),
        "jump-start casts from a graveyard"
    );
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Hand);
    g.at(g.me, TurnStep::Upkeep);
    assert!(
        !offered(&mut g, spell, KEYED),
        "a sorcery outside a main phase"
    );
}

/// "Freerunning {1}", on a sorcery that costs {4}.
static FREERUNNER: CardDef = vellum_card::card(
    "Test Freerunning",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::SORCERY)
        .casting(&[CastingOption::keyed(
            CostKeyword::Freerunning,
            ManaCost::generic(1),
        )])
        .abilities(&[Ability::spell()])],
);
/// A sorcery that costs {4} and prints no other cost.
static PLAIN: CardDef = vellum_card::card(
    "Test Plain Sorcery",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);
/// "Sorcery spells you cast have freerunning {1}."
static FREERUNNING_GIVER: CardDef = vellum_card::card(
    "Test Freerunning Giver",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have(
            Players::You,
            Filter::Types(Types::SORCERY),
            CostKeyword::Freerunning,
            ManaCost::generic(1),
        ))])],
);
/// A free "Until end of turn, sorcery spells you cast have freerunning {1}."
static FREERUNNING_LENDER: CardDef = vellum_card::card(
    "Test Freerunning Lender",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::ChangeRule {
            rule: &RuleChange::spells_have(
                Players::You,
                Filter::Types(Types::SORCERY),
                CostKeyword::Freerunning,
                ManaCost::generic(1),
            ),
            duration: Duration::EndOfTurn,
        })])],
);
/// A 2/2 Assassin.
static ASSASSIN: CardDef = vellum_card::card(
    "Test Assassin",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Assassin]))
        .power_toughness(2, 2)],
);
/// "Creatures you control are Assassins in addition to their other types."
static ASSASSIN_MAKER: CardDef = vellum_card::card(
    "Test Assassin Maker",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            },
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Assassin)],
        })])],
);
/// A free "Prevent all combat damage that would be dealt by target creature this turn."
static SHIELD: CardDef = vellum_card::card(
    "Test Combat Shield",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::Types(Types::CREATURE))])
            .effect(&prevent_all_combat_damage(target(), PreventSide::By))])],
);
static WALKER: CardDef = vellum_card::card(
    "Test Freerunning Walker",
    &[Face::EMPTY.types(Types::PLANESWALKER).loyalty(5)],
);
static BATTLE: CardDef = vellum_card::card(
    "Test Freerunning Battle",
    &[Face::EMPTY.types(Types::BATTLE).defense(5)],
);

static FREERUNNING_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &FREERUNNER,
    &PLAIN,
    &FREERUNNING_GIVER,
    &FREERUNNING_LENDER,
    &ASSASSIN,
    &ASSASSIN_MAKER,
    &SHIELD,
    &WALKER,
    &BATTLE,
    &BEAR,
]);
const FREERUNNING_DECK: &Decklist = &[
    (30, LAND.name),
    (2, FREERUNNER.name),
    (2, ASSASSIN.name),
    (2, ASSASSIN_MAKER.name),
    (2, SHIELD.name),
    (2, WALKER.name),
    (2, BATTLE.name),
    (2, BEAR.name),
];

/// A game of [`FREERUNNING_DECK`] with one land of P0's, and P0's freerunning spell in hand.
fn freerunning_game() -> (Game, Slot) {
    let mut g = Game::with(&FREERUNNING_CARDS, FREERUNNING_DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let spell = g.give(g.me, FREERUNNER.name, Zone::Hand);
    assert!(!offered(&mut g, spell, KEYED), "nothing was dealt damage");
    (g, spell)
}

/// `source` deals `to` 2 damage, combat damage when `combat`, as the game stands now. Returns
/// whether any was dealt.
fn deals(g: &mut Game, source: Slot, to: Recipient, combat: bool) -> bool {
    g.current();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    damage::deal(&mut game, source, to, 2, combat).unwrap() > 0
}

/// `slot` leaves the battlefield for its owner's graveyard.
fn dies(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
}

/// See CR 702.173a: "at the time it dealt that damage". What becomes of the Assassin afterwards
/// changes nothing.
#[test]
fn freerunning_is_offered_after_the_assassin_has_died_or_changed_controller() {
    for dead in [true, false] {
        let (mut g, spell) = freerunning_game();
        let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
        let them = Recipient::Player(g.them);
        assert!(deals(&mut g, assassin, them, true));
        assert!(offered(&mut g, spell, KEYED));
        if dead {
            dies(&mut g, assassin);
        } else {
            g.s.board().set_controller(assassin, g.them);
        }
        assert!(offered(&mut g, spell, KEYED), "dead: {dead}");
        g.pick(with(spell, KEYED));
        finish_casting(&mut g);
        assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    }
}

#[test]
fn a_creature_that_becomes_an_assassin_after_the_damage_does_not_enable_freerunning() {
    let (mut g, spell) = freerunning_game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let them = Recipient::Player(g.them);
    assert!(deals(&mut g, bear, them, true));
    g.give(g.me, ASSASSIN_MAKER.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell, KEYED));
    // The same creature, now an Assassin, deals damage again.
    assert!(deals(&mut g, bear, them, true));
    assert!(offered(&mut g, spell, KEYED));
}

#[test]
fn a_creature_that_was_an_assassin_as_it_dealt_the_damage_enables_freerunning() {
    let (mut g, spell) = freerunning_game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let maker = g.give(g.me, ASSASSIN_MAKER.name, Zone::Battlefield);
    let them = Recipient::Player(g.them);
    assert!(deals(&mut g, bear, them, true));
    dies(&mut g, maker);
    assert!(offered(&mut g, spell, KEYED));
}

#[test]
fn noncombat_damage_from_an_assassin_does_not_enable_freerunning() {
    let (mut g, spell) = freerunning_game();
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
    let them = Recipient::Player(g.them);
    assert!(deals(&mut g, assassin, them, false));
    assert!(!offered(&mut g, spell, KEYED));
}

#[test]
fn combat_damage_to_a_planeswalker_or_a_battle_does_not_enable_freerunning() {
    for (name, counter) in [
        (WALKER.name, CounterKind::Loyalty),
        (BATTLE.name, CounterKind::Defense),
    ] {
        let (mut g, spell) = freerunning_game();
        let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
        let hit = g.give(g.them, name, Zone::Battlefield);
        g.s.board().set_counters(hit, counter, 5).unwrap();
        let to = Recipient::Permanent(g.s.object_ref(hit));
        assert!(deals(&mut g, assassin, to, true), "{name}");
        assert_eq!(g.s.counters_of(hit, counter), 3, "{name}");
        assert!(!offered(&mut g, spell, KEYED), "{name}");
    }
}

#[test]
fn prevented_combat_damage_does_not_enable_freerunning() {
    let (mut g, spell) = freerunning_game();
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
    cast_free(&mut g, SHIELD.name);
    let them = Recipient::Player(g.them);
    assert!(!deals(&mut g, assassin, them, true), "all of it prevented");
    assert_eq!(g.s.player(g.them).life(), 20);
    assert!(!offered(&mut g, spell, KEYED));
}

#[test]
fn an_opponents_assassin_does_not_enable_freerunning() {
    let (mut g, spell) = freerunning_game();
    let assassin = g.give(g.them, ASSASSIN.name, Zone::Battlefield);
    let me = Recipient::Player(g.me);
    assert!(deals(&mut g, assassin, me, true));
    assert!(!offered(&mut g, spell, KEYED));
}

#[test]
fn freerunning_ends_with_the_turn() {
    let (mut g, spell) = freerunning_game();
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Hand);
    let them = Recipient::Player(g.them);
    assert!(deals(&mut g, assassin, them, true));
    assert!(offered(&mut g, spell, KEYED));
    let turn = g.s.turn().number();
    // On to P0's next main phase, with nobody attacking.
    loop {
        let d = g.decide();
        let now = g.s.turn();
        if d.kind == DecisionKind::Priority
            && now.number() == turn + 2
            && now.step() == TurnStep::PrecombatMain
        {
            break;
        }
        assert!(now.number() <= turn + 2, "{d:?}");
        match d.kind {
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Hand);
    assert!(!offered(&mut g, spell, KEYED));
}

/// No card of these games prints freerunning: the rule change that gives it, always or until end
/// of turn, has the game note the damage.
#[test]
fn freerunning_that_a_card_gives_is_offered_after_an_assassins_damage() {
    const GIVEN_ALWAYS: &Decklist = &[
        (36, LAND.name),
        (2, PLAIN.name),
        (1, FREERUNNING_GIVER.name),
        (1, ASSASSIN.name),
    ];
    const GIVEN_FOR_THE_TURN: &Decklist = &[
        (36, LAND.name),
        (2, PLAIN.name),
        (1, FREERUNNING_LENDER.name),
        (1, ASSASSIN.name),
    ];
    const GIVEN: Castings = Castings::NONE.with_keyed(0);
    for (deck, always) in [(GIVEN_ALWAYS, true), (GIVEN_FOR_THE_TURN, false)] {
        let mut g = Game::with(&FREERUNNING_CARDS, deck, Profile::EXACT);
        g.give(g.me, LAND.name, Zone::Battlefield);
        if always {
            g.give(g.me, FREERUNNING_GIVER.name, Zone::Battlefield);
        } else {
            cast_free(&mut g, FREERUNNING_LENDER.name);
        }
        let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
        let spell = g.give(g.me, PLAIN.name, Zone::Hand);
        assert!(!offered(&mut g, spell, GIVEN), "always: {always}");
        let them = Recipient::Player(g.them);
        assert!(deals(&mut g, assassin, them, true));
        assert!(offered(&mut g, spell, GIVEN), "always: {always}");
    }
}

/// A legendary 2/2 that is no Assassin.
static LEADER: CardDef = vellum_card::card(
    "Test Freerunning Leader",
    &[Face::EMPTY
        .supertypes(vellum_card::Supertypes::LEGENDARY)
        .cost(ManaCost::generic(4))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

/// "A commander under your control" is any commander, another player's too, and "a player" is
/// any player. P0 controls P1's commander, which deals P2 the damage.
#[test]
fn another_players_commander_under_your_control_enables_freerunning() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &FREERUNNER, &LEADER]);
    const LIBRARY: &Decklist = &[(98, LAND.name), (1, FREERUNNER.name)];
    const COMMANDER: &Decklist = &[(1, LEADER.name)];
    fn decide(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) -> Decision<Large> {
        match next(s, t, x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    let t = GameTable::with_commanders(
        Format::COMMANDER,
        &CARDS,
        &[LIBRARY; 3],
        &[COMMANDER; 3],
        &[],
    )
    .unwrap();
    for stolen in [true, false] {
        let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
        let mut x = Scratch::new();
        // Play first, and keep.
        while decide(&t, &mut s, &mut x).kind != DecisionKind::Priority {
            apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        }
        let caster = Seat::P0;
        for (name, zone) in [
            (LAND.name, Zone::Battlefield),
            (FREERUNNER.name, Zone::Hand),
        ] {
            let found = s
                .library(caster)
                .iter()
                .copied()
                .find(|&slot| s.definition_name(&t, slot) == name);
            // The one spell may have been dealt to the opening hand.
            if let Some(slot) = found {
                s.move_object(&mut Sink::off(), slot, zone, Place::Top)
                    .unwrap();
            }
        }
        let spell =
            crate::fixture_slots(s.zone(crate::facade::state::ZoneKey::Of(caster, Zone::Hand)))
                .find(|&slot| s.definition_name(&t, slot) == FREERUNNER.name)
                .expect("the spell is in hand");
        let leader: <Large as Layout>::Slot = crate::fixture_slots(s.commanders_of(Seat::P1))
            .next()
            .expect("a commander");
        let mut board = s.board();
        board.place(leader, Zone::Battlefield).unwrap();
        if stolen {
            board.set_controller(leader, caster);
        }
        board.set_active(caster);
        board.set_step(TurnStep::PrecombatMain);
        board.set_priority(caster);
        crate::facade::rederive(&mut s, &t).unwrap();
        let source = s.object_ref(leader);
        let mut game = crate::facade::game::Game::new(&mut s, &t, &mut x.events);
        let dealt = damage::deal(&mut game, source, Recipient::Player(Seat::P2), 2, true);
        assert_eq!(dealt.unwrap(), 2);
        let d = decide(&t, &mut s, &mut x);
        assert_eq!((d.kind, d.player), (DecisionKind::Priority, caster));
        let freerunning = Opt::Cast {
            slot: spell,
            face: FaceIx::FRONT,
            costs: KEYED,
        };
        let offered =
            (0..d.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(freerunning));
        assert_eq!(offered, stolen, "P0 controls it: {stolen}");
    }
}
