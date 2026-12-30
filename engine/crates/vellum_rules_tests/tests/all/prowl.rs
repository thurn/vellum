//! Prowl (see CR 702.76a), on test-only cards: which combat damage turns the cost on for which
//! card, what it costs, and what asks whether it was paid.

mod given;

use crate::COMMANDER_FORMAT;
use vellum_card::effect::build::{
    copy_spell_keeping_targets, gain_life, if_then, prevent_all_combat_damage, sequence, target,
};
use vellum_card::phrases::when_enters;
use vellum_card::{
    CastingKind, Condition, Keywords, LayerSpec, Modification, Objects, PreventSide, RuleChange,
    SpellCost, Subtype, Subtypes, Supertypes,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, CostKeyword, Face, FaceIx, ManaCost, Players,
    TargetKind, TargetSpec, Types,
};
use crate::facade::combat::damage;
use crate::facade::filter::Filter;
use crate::facade::fixed::Full;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason, Recipient, Sink};
use crate::facade::state::{CounterKind, TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Layout, Opt, Profile,
    Replay, Scratch, State, Step, apply, next,
};

/// "Prowl {1}".
const PROWL: CastingOption = CastingOption::keyed(CostKeyword::Prowl, ManaCost::generic(1));
const FOUR: Face = Face::EMPTY.cost(ManaCost::generic(4));
const TWO_TWO: Face = FOUR.types(Types::CREATURE).power_toughness(2, 2);
const KINDRED_SORCERY: Types = Types::KINDRED.union(Types::SORCERY);
const GOBLIN_ROGUE: Subtypes = Subtypes::of(&[Subtype::Goblin, Subtype::Rogue]);

/// A {4} Kindred Sorcery — Goblin Rogue with "Prowl {1}": "You gain 1 life. If this spell's prowl
/// cost was paid, you gain 10 life."
static GOBLIN_SPELL: CardDef = vellum_card::card(
    "Test Goblin Prowl",
    &[FOUR
        .types(KINDRED_SORCERY)
        .subtypes(GOBLIN_ROGUE)
        .casting(&[PROWL])
        .abilities(&[Ability::spell().effect(&sequence(&[
            gain_life(Players::You, 1),
            if_then(
                Condition::Paid(CastingKind::Prowl),
                &gain_life(Players::You, 10),
            ),
        ]))])],
);
/// A {4} 2/2 Faerie Rogue with "Prowl {1}": "When this creature enters, if its prowl cost was
/// paid, you gain 5 life."
static FAERIE: CardDef = vellum_card::card(
    "Test Faerie Prowl",
    &[TWO_TWO
        .subtypes(Subtypes::of(&[Subtype::Faerie, Subtype::Rogue]))
        .casting(&[PROWL])
        .abilities(&[
            when_enters(&gain_life(Players::You, 5)).only_if(&Condition::Paid(CastingKind::Prowl))
        ])],
);
/// A {4} Kindred Instant — Rogue with "Prowl {1}".
static INSTANT: CardDef = vellum_card::card(
    "Test Instant Prowl",
    &[FOUR
        .types(Types::KINDRED.union(Types::INSTANT))
        .subtypes(Subtypes::of(&[Subtype::Rogue]))
        .casting(&[PROWL])
        .abilities(&[Ability::spell().effect(&gain_life(Players::You, 1))])],
);
/// A {4} Kindred Sorcery — Goblin Rogue with both "Prowl {1}" and "Spectacle {1}".
static BOTH: CardDef = vellum_card::card(
    "Test Prowl Spectacle",
    &[FOUR
        .types(KINDRED_SORCERY)
        .subtypes(GOBLIN_ROGUE)
        .casting(&[
            PROWL,
            CastingOption::keyed(CostKeyword::Spectacle, ManaCost::generic(1)),
        ])
        .abilities(&[Ability::spell()])],
);
static GOBLIN: CardDef = vellum_card::card(
    "Test Prowl Goblin",
    &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Goblin]))],
);
static ROGUE: CardDef = vellum_card::card(
    "Test Prowl Rogue",
    &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Rogue]))],
);
static STRIKER: CardDef = vellum_card::card(
    "Test Prowl Striker",
    &[TWO_TWO
        .subtypes(Subtypes::of(&[Subtype::Rogue]))
        .keywords(Keywords::FIRST_STRIKE)],
);
static CHANGELING: CardDef = vellum_card::card(
    "Test Prowl Changeling",
    &[TWO_TWO
        .subtypes(Subtypes::every(Types::CREATURE))
        .keywords(Keywords::CHANGELING)],
);
static BEAR: CardDef = vellum_card::card("Test Prowl Bear", &[TWO_TWO]);
/// "Creatures you control are Rogues in addition to their other types."
static ROGUE_MAKER: CardDef = vellum_card::card(
    "Test Rogue Maker",
    &[FOUR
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
            modifications: &[Modification::AddSubtype(Subtype::Rogue)],
        })])],
);
static DEARER: CardDef = vellum_card::card(
    "Test Prowl Tax",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::More(1),
        ))])],
);
static CHEAPER: CardDef = vellum_card::card(
    "Test Prowl Discount",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))])],
);
/// A free "Prevent all combat damage that would be dealt by target creature this turn."
static SHIELD: CardDef = vellum_card::card(
    "Test Prowl Shield",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::Types(Types::CREATURE))])
            .effect(&prevent_all_combat_damage(target(), PreventSide::By))])],
);
/// A free "Copy target spell."
static FORK: CardDef = vellum_card::card(
    "Test Prowl Fork",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&copy_spell_keeping_targets(target()))])],
);
static WALKER: CardDef = vellum_card::card(
    "Test Prowl Walker",
    &[Face::EMPTY.types(Types::PLANESWALKER).loyalty(5)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GOBLIN_SPELL,
    &FAERIE,
    &INSTANT,
    &BOTH,
    &GOBLIN,
    &ROGUE,
    &STRIKER,
    &CHANGELING,
    &BEAR,
    &ROGUE_MAKER,
    &DEARER,
    &CHEAPER,
    &SHIELD,
    &FORK,
    &WALKER,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, GOBLIN_SPELL.name),
    (2, FAERIE.name),
    (2, INSTANT.name),
    (1, BOTH.name),
    (2, GOBLIN.name),
    (2, ROGUE.name),
    (1, STRIKER.name),
    (1, CHANGELING.name),
    (1, BEAR.name),
    (1, ROGUE_MAKER.name),
    (1, DEARER.name),
    (1, CHEAPER.name),
    (1, SHIELD.name),
    (1, FORK.name),
    (1, WALKER.name),
];

/// The first option the face lists, its prowl cost.
const PROWLED: Castings = Castings::only(0);

fn with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn offered(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    index_of(&g.current(), with(slot, costs)).is_some()
}

/// A game where P0 has `lands` lands, so that with fewer than four a spell is cast only for its
/// prowl cost.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

/// `source` deals `to` 2 damage, combat damage when `combat`, as the game stands now. Returns
/// whether any was dealt.
fn deals(g: &mut Game, source: Slot, to: Recipient, combat: bool) -> bool {
    g.current();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    damage::deal(&mut game, source, to, 2, combat).unwrap() > 0
}

/// A creature of P0's named `name` deals P1 combat damage.
fn connects(g: &mut Game, name: &str) -> Slot {
    let source = g.give(g.me, name, Zone::Battlefield);
    let them = Recipient::Player(g.them);
    assert!(deals(g, source, them, true));
    source
}

/// Answers each decision with `wanted` where it is offered and else the first answer, until a
/// player has priority.
fn finish_casting(g: &mut Game, wanted: Option<Slot>) {
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        match wanted.filter(|&slot| object_index(&d, slot).is_some()) {
            Some(slot) => g.pick_object(slot),
            None => g.choose(Choice(0)),
        }
    }
}

fn dies(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
}

#[test]
fn a_source_turns_prowl_on_for_the_cards_that_share_a_creature_type_with_it() {
    for (source, goblin, faerie) in [
        (GOBLIN.name, true, false),
        (ROGUE.name, true, true),
        (CHANGELING.name, true, true),
        (BEAR.name, false, false),
    ] {
        let mut g = game(1);
        let spell = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
        let creature = g.give(g.me, FAERIE.name, Zone::Hand);
        assert!(!offered(&mut g, spell, PROWLED), "nothing was dealt damage");
        connects(&mut g, source);
        assert_eq!(offered(&mut g, spell, PROWLED), goblin, "{source}");
        assert_eq!(offered(&mut g, creature, PROWLED), faerie, "{source}");
    }
}

/// See CR 702.76a: "at the time it dealt that damage".
#[test]
fn what_becomes_of_the_source_after_the_damage_changes_nothing() {
    for change in ["died", "exiled", "changed controller"] {
        let mut g = game(1);
        let spell = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
        let source = connects(&mut g, ROGUE.name);
        match change {
            "died" => dies(&mut g, source),
            "exiled" => {
                g.s.move_object(&mut Sink::off(), source, Zone::Exile, Place::Top)
                    .unwrap();
            }
            _ => g.s.board().set_controller(source, g.them),
        }
        assert!(offered(&mut g, spell, PROWLED), "{change}");
    }
}

#[test]
fn the_types_that_count_are_those_the_source_had_as_it_dealt_the_damage() {
    // A Rogue only as it dealt the damage.
    let mut g = game(1);
    let spell = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
    let maker = g.give(g.me, ROGUE_MAKER.name, Zone::Battlefield);
    connects(&mut g, BEAR.name);
    dies(&mut g, maker);
    assert!(offered(&mut g, spell, PROWLED));
    // A Rogue only afterwards.
    let mut g = game(1);
    let spell = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
    connects(&mut g, BEAR.name);
    g.give(g.me, ROGUE_MAKER.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell, PROWLED));
}

#[test]
fn damage_that_is_not_combat_damage_to_a_player_does_not_turn_prowl_on() {
    for case in ["noncombat", "creature", "planeswalker", "prevented"] {
        let mut g = game(1);
        let spell = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
        let rogue = g.give(g.me, ROGUE.name, Zone::Battlefield);
        let mut to = Recipient::Player(g.them);
        match case {
            "creature" => {
                let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
                to = Recipient::Permanent(g.s.object_ref(bear));
            }
            "planeswalker" => {
                let walker = g.give(g.them, WALKER.name, Zone::Battlefield);
                assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 5);
                to = Recipient::Permanent(g.s.object_ref(walker));
            }
            "prevented" => {
                let shield = g.give(g.me, SHIELD.name, Zone::Hand);
                g.pick(cast(shield));
                finish_casting(&mut g, Some(rogue));
                g.pass_both();
            }
            _ => {}
        }
        let dealt = deals(&mut g, rogue, to, case != "noncombat");
        assert_eq!(dealt, case != "prevented", "{case}");
        assert!(!offered(&mut g, spell, PROWLED), "{case}");
    }
}

#[test]
fn an_opponents_rogue_turns_on_that_opponents_prowl_alone() {
    let mut g = game(1);
    g.give(g.them, LAND.name, Zone::Battlefield);
    let mine = g.give(g.me, INSTANT.name, Zone::Hand);
    let theirs = g.give(g.them, INSTANT.name, Zone::Hand);
    let rogue = g.give(g.them, ROGUE.name, Zone::Battlefield);
    let me = Recipient::Player(g.me);
    assert!(deals(&mut g, rogue, me, true));
    assert!(!offered(&mut g, mine, PROWLED));
    g.main(g.them);
    assert!(offered(&mut g, theirs, PROWLED));
}

/// Takes P0's turn from the main phase, attacking with `attacker`, until P0 has priority in
/// `step` of turn `turn`.
fn play_to(g: &mut Game, attacker: Option<Slot>, turn: u16, step: TurnStep) {
    let mut attacker = attacker.map(Opt::attack);
    loop {
        let d = g.decide();
        let now = (g.s.turn().number(), g.s.turn().step());
        if d.kind == DecisionKind::Priority && d.player == g.me && now == (turn, step) {
            return;
        }
        assert!(now.0 <= turn, "past turn {turn}: {d:?}");
        match d.kind {
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker => match attacker.take() {
                Some(attack) => g.pick(attack),
                None => g.pick(Opt::Done),
            },
            _ => g.choose(Choice(0)),
        }
    }
}

/// Combat as it is played: an instant can be cast for prowl once first-strike damage has been
/// dealt, a sorcery only in the main phase after combat, and neither in P0's next turn.
#[test]
fn prowl_begins_with_first_strike_damage_changes_no_timing_and_ends_with_the_turn() {
    let mut g = game(1);
    let striker = g.give(g.me, STRIKER.name, Zone::Battlefield);
    let instant = g.give(g.me, INSTANT.name, Zone::Hand);
    let sorcery = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
    // A land to play, so that the game stops for P0 in a main phase where nothing can be cast.
    g.give(g.me, LAND.name, Zone::Hand);
    let turn = g.s.turn().number();
    play_to(&mut g, Some(striker), turn, TurnStep::FirstStrikeDamage);
    assert_eq!(g.s.player(g.them).life(), 18);
    assert!(offered(&mut g, instant, PROWLED));
    assert!(!offered(&mut g, sorcery, PROWLED), "not a main phase");
    play_to(&mut g, None, turn, TurnStep::PostcombatMain);
    assert!(offered(&mut g, sorcery, PROWLED));
    play_to(&mut g, None, turn + 2, TurnStep::PrecombatMain);
    assert_eq!(g.s.object(sorcery).zone(), Zone::Hand);
    assert!(!offered(&mut g, sorcery, PROWLED), "the next turn");
    assert!(!offered(&mut g, instant, PROWLED), "the next turn");
}

#[test]
fn a_prowled_spell_keeps_its_mana_value_and_pays_what_changes_its_cost() {
    // The spell costs {4}, or {1} for prowl.
    for (change, lands) in [(None, 1), (Some(DEARER.name), 2), (Some(CHEAPER.name), 0)] {
        for short in [false, true] {
            if short && lands == 0 {
                continue;
            }
            let mut g = game(lands - usize::from(short));
            let spell = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
            connects(&mut g, ROGUE.name);
            if let Some(change) = change {
                g.give(g.me, change, Zone::Battlefield);
            }
            assert_eq!(offered(&mut g, spell, PROWLED), !short, "{change:?}");
            if !short {
                g.pick(with(spell, PROWLED));
                finish_casting(&mut g, None);
                assert_eq!(g.s.object(spell).zone(), Zone::Stack);
                assert_eq!(g.s.mana_value(&g.t, spell), 4);
            }
        }
    }
}

/// See CR 118.9a: "Only one alternative cost can be applied to any one spell as it's being cast."
#[test]
fn prowl_is_not_combined_with_another_alternative_cost() {
    let mut g = game(4);
    let spell = g.give(g.me, BOTH.name, Zone::Hand);
    connects(&mut g, ROGUE.name);
    assert!(offered(&mut g, spell, Castings::only(0)));
    assert!(offered(&mut g, spell, Castings::only(1)));
    assert!(!offered(&mut g, spell, Castings::only(0).with(1)));
}

/// See CR 707.10: a copy of a spell copies whether its costs were paid.
#[test]
fn a_spell_and_its_copy_know_whether_the_prowl_cost_was_paid() {
    for (costs, gained) in [(PROWLED, 11), (Castings::NONE, 1)] {
        let mut g = game(4);
        let spell = g.give(g.me, GOBLIN_SPELL.name, Zone::Hand);
        let fork = g.give(g.me, FORK.name, Zone::Hand);
        connects(&mut g, ROGUE.name);
        g.pick(with(spell, costs));
        finish_casting(&mut g, None);
        g.pick(cast(fork));
        finish_casting(&mut g, Some(spell));
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), 20, "only the copying resolved");
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), 20 + gained, "the copy");
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), 20 + 2 * gained, "the spell");
    }
}

#[test]
fn a_creature_that_was_not_cast_for_prowl_does_not_trigger() {
    for (costs, life) in [(PROWLED, 25), (Castings::NONE, 20)] {
        let mut g = game(4);
        let creature = g.give(g.me, FAERIE.name, Zone::Hand);
        connects(&mut g, ROGUE.name);
        g.pick(with(creature, costs));
        finish_casting(&mut g, None);
        g.pass_both();
        assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
        let triggered = !g.s.stack().is_empty();
        assert_eq!(triggered, costs == PROWLED, "an intervening if");
        if triggered {
            g.pass_both();
        }
        assert_eq!(g.s.player(g.me).life(), life);
    }
}

/// A creature put onto the battlefield without being cast was not prowled, although the damage
/// was dealt.
#[test]
fn a_creature_put_onto_the_battlefield_was_not_prowled() {
    let mut g = game(1);
    connects(&mut g, ROGUE.name);
    let creature = g.give(g.me, FAERIE.name, Zone::Hand);
    // A land to play, so that the game stops for P0 in this main phase.
    g.give(g.me, LAND.name, Zone::Hand);
    let sink = &mut g.x.events;
    event::move_one(
        &mut g.s,
        &g.t,
        sink,
        creature,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, g.me));
    assert_eq!(g.s.turn().step(), TurnStep::PrecombatMain);
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.player(g.me).life(), 20);
}

/// The kinds of source are bits of a count, eight of them in the `Small` layout. The ninth type
/// that cards with prowl print is noted only by a larger one, and the state says so.
#[test]
fn a_source_of_a_ninth_type_needs_the_larger_layout() {
    const NINE: [Subtype; 9] = [
        Subtype::Angel,
        Subtype::Bear,
        Subtype::Cat,
        Subtype::Dragon,
        Subtype::Elf,
        Subtype::Faerie,
        Subtype::Goblin,
        Subtype::Rogue,
        Subtype::Zombie,
    ];
    static MANY: CardDef = vellum_card::card(
        "Test Prowl of Nine Types",
        &[FOUR
            .types(KINDRED_SORCERY)
            .subtypes(Subtypes::of(&NINE))
            .casting(&[PROWL])
            .abilities(&[Ability::spell()])],
    );
    static ZOMBIE: CardDef = vellum_card::card(
        "Test Prowl Zombie",
        &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Zombie]))],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &MANY, &ROGUE, &ZOMBIE]);
    const DECK: &Decklist = &[
        (36, LAND.name),
        (2, MANY.name),
        (1, ROGUE.name),
        (1, ZOMBIE.name),
    ];
    // The eighth type fits.
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let spell = g.give(g.me, MANY.name, Zone::Hand);
    connects(&mut g, ROGUE.name);
    assert!(offered(&mut g, spell, PROWLED));

    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let zombie = g.give(g.me, ZOMBIE.name, Zone::Battlefield);
    g.current();
    let them = Recipient::Player(g.them);
    let mut large = g.s.widen();
    let source = g.s.object_ref(zombie);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let refused = damage::deal(&mut game, source, them, 2, true);
    assert_eq!(refused, Err(Full::here()));

    let mut x = Scratch::<Large>::new();
    let slot = large
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| large.definition_name(&g.t, slot) == ZOMBIE.name)
        .expect("the Zombie is on the battlefield");
    let source = large.object_ref(slot);
    let mut game = crate::facade::game::Game::new(&mut large, &g.t, &mut x.events);
    let to = Recipient::Player(g.them);
    assert_eq!(damage::deal(&mut game, source, to, 2, true).unwrap(), 2);
    assert!(large.dealt_combat_damage_with_kind(&g.t, Subtype::Zombie.filter(), g.me));
    assert!(!large.dealt_combat_damage_with_kind(&g.t, Subtype::Rogue.filter(), g.me));
}

/// "A player" is any one of several opponents, and the source must be yours: P0's or P1's Rogue
/// deals P2 the damage.
#[test]
fn in_a_game_of_three_damage_to_one_opponent_is_enough() {
    static LEADER: CardDef = vellum_card::card(
        "Test Prowl Leader",
        &[TWO_TWO
            .supertypes(Supertypes::LEGENDARY)
            .subtypes(Subtypes::of(&[Subtype::Rogue]))],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &GOBLIN_SPELL, &LEADER, &given::GIVER]);
    const LIBRARY: &Decklist = &[
        (97, LAND.name),
        (1, GOBLIN_SPELL.name),
        (1, given::GIVER.name),
    ];
    const COMMANDER: &Decklist = &[(1, LEADER.name)];
    fn decide(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) -> Decision<Large> {
        match next(s, t, x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    let t = GameTable::with_commanders(
        COMMANDER_FORMAT,
        &CARDS,
        &[LIBRARY; 3],
        &[COMMANDER; 3],
        &[],
    )
    .unwrap();
    for (attacker, turned_on) in [(Seat::P0, true), (Seat::P1, false)] {
        let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
        let mut x = Scratch::new();
        // Play first, and keep.
        while decide(&t, &mut s, &mut x).kind != DecisionKind::Priority {
            apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        }
        let caster = Seat::P0;
        for (name, zone) in [
            (LAND.name, Zone::Battlefield),
            (GOBLIN_SPELL.name, Zone::Hand),
            (given::GIVER.name, Zone::Battlefield),
        ] {
            let found = (s.library(caster).iter().copied())
                .find(|&slot| s.definition_name(&t, slot) == name);
            // The one spell may have been dealt to the opening hand.
            if let Some(slot) = found {
                s.move_object(&mut Sink::off(), slot, zone, Place::Top)
                    .unwrap();
            }
        }
        let spell =
            crate::fixture_slots(s.zone(crate::facade::state::ZoneKey::Of(caster, Zone::Hand)))
                .find(|&slot| s.definition_name(&t, slot) == GOBLIN_SPELL.name)
                .expect("the spell is in hand");
        let leader: <Large as Layout>::Slot = crate::fixture_slots(s.commanders_of(attacker))
            .next()
            .expect("a commander");
        let mut board = s.board();
        board.place(leader, Zone::Battlefield).unwrap();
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
        // For the prowl cost it prints, and for the one that another card gives it.
        for costs in [PROWLED, given::GIVEN] {
            let prowled = Opt::Cast {
                slot: spell,
                face: FaceIx::FRONT,
                costs,
            };
            let offered = (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(prowled));
            assert_eq!(offered, turned_on, "{attacker:?} controls the source");
        }
    }
}
