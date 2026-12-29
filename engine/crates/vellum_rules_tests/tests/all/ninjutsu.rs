//! Ninjutsu (CR 702.49) with test-only cards: activated from the hand once blockers are
//! declared, returning an unblocked attacker, and putting the card onto the battlefield tapped
//! and attacking what that attacker attacked.

use vellum_card::effect::build::{gain_life, you};

use super::LAND;
use super::cast::{Game, index_of, object_index};
use crate::facade::card::{
    Ability, CardDef, Face, ManaCost, ObjectAbility, Purpose, Trigger, Types,
};
use crate::facade::ids::Slot;
use crate::facade::state::{AttackTarget, Tracker, TurnStep, Zone, ZoneKey};
use crate::facade::table::Capability;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// "Ninjutsu {1}. Whenever this creature attacks, you gain 1 life. Whenever this creature
/// deals combat damage to a player, you gain 10 life."
static NINJA: CardDef = CardDef {
    name: "Test Ninja",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::new(3, [0, 0, 0, 0, 0, 0]),
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[
            Ability::ninjutsu(ManaCost::new(1, [0, 0, 0, 0, 0, 0])),
            Ability::triggered(&Trigger::ATTACKS).effect(&gain_life(you(), 1)),
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&gain_life(you(), 10)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A noncreature artifact with ninjutsu {1}.
static RELIC: CardDef = CardDef {
    name: "Test Relic",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::new(2, [0, 0, 0, 0, 0, 0]),
        types: Types::ARTIFACT,
        abilities: &[Ability::ninjutsu(ManaCost::new(1, [0, 0, 0, 0, 0, 0]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A creature unlike [`BEAR`], so the two are not one option.
static OX: CardDef = CardDef {
    name: "Test Ox",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static WALKER: CardDef = CardDef {
    name: "Test Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &NINJA, &RELIC, &BEAR, &OX, &WALKER]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (4, NINJA.name),
    (4, RELIC.name),
    (6, BEAR.name),
    (2, OX.name),
    (2, WALKER.name),
];

/// A game at the attacker's beginning of combat, with two lands to pay ninjutsu.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.at(g.me, TurnStep::BeginningOfCombat);
    g
}

/// Ninjutsu, the first ability of a card in hand.
fn ninjutsu(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

/// Plays on to the first priority decision in `step`, declaring `attacks` (each attacker
/// and the planeswalker it attacks, if any) and `blocks` (each blocker and its attacker).
fn play_to(
    g: &mut Game,
    step: TurnStep,
    attacks: &[(Slot, Option<Slot>)],
    blocks: &[(Slot, Slot)],
) {
    let (mut attacked, mut blocked) = (0, 0);
    loop {
        let d = g.current();
        match d.kind {
            DecisionKind::Priority if g.s.turn().step() == step => return,
            DecisionKind::Priority => g.choose(index_of(&d, Opt::Pass).expect("a pass")),
            DecisionKind::Attacker => match attacks.get(attacked) {
                Some(&(slot, _)) => g.pick(Opt::attack(slot)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::AttackTarget => {
                g.pick(Opt::Defender(attacks[attacked].1));
                attacked += 1;
            }
            DecisionKind::Blocker => match blocks.get(blocked) {
                Some(&(defender, _)) => g.pick(Opt::Block(defender)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => {
                g.pick_object(blocks[blocked].1);
                blocked += 1;
            }
            _ => panic!("unexpected {d:?}"),
        }
        // An attacker with nothing to choose but the player is declared without a target
        // decision.
        if d.kind == DecisionKind::Attacker
            && attacked < attacks.len()
            && g.current().kind != DecisionKind::AttackTarget
            && g.s.object(attacks[attacked].0).is_attacking()
        {
            attacked += 1;
        }
        if d.kind == DecisionKind::Blocker
            && blocked < blocks.len()
            && g.current().kind != DecisionKind::BlockTarget
            && g.s.object(blocks[blocked].0).is_blocking()
        {
            blocked += 1;
        }
    }
}

/// Activates ninjutsu of `ninja`, returning `returned`, and resolves it.
fn sneak_in(g: &mut Game, ninja: Slot, returned: Slot) {
    g.pick(ninjutsu(ninja));
    let d = g.current();
    if d.kind == DecisionKind::ChooseObject {
        assert_eq!(d.prompt.purpose, Purpose::ReturnToHandCost);
        g.pick_object(returned);
    }
    // The mana, if it is asked.
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(crate::facade::Choice(0));
        assert_ne!(d.kind, DecisionKind::ChooseObject, "{d:?}");
    }
    assert_eq!(g.s.object(returned).zone(), Zone::Hand);
    g.pass_both();
}

#[test]
fn a_game_with_ninjutsu_has_its_capability() {
    let g = game();
    assert!(g.t.can(Capability::Ninjutsu));
}

#[test]
fn ninjutsu_returns_an_unblocked_attacker_and_enters_tapped_and_attacking_its_player() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, NINJA.name, Zone::Hand);
    play_to(&mut g, TurnStep::DeclareBlockers, &[(bear, None)], &[]);
    sneak_in(&mut g, ninja, bear);
    let o = g.s.object(ninja);
    assert_eq!(o.zone(), Zone::Battlefield);
    assert!(o.is_tapped());
    assert_eq!(o.attack_target(), Some(AttackTarget::Player(them)));
    assert!(!o.is_blocked());
    assert!(g.s.zone(ZoneKey::Of(me, Zone::Hand)).contains(bear));
    // It was never declared as an attacker (see CR 508.4): its attack trigger did not
    // trigger, and it did not attack this turn.
    assert_eq!(g.s.player(me).life(), 20);
    assert!(!g.s.tracked(Tracker::AttackedThisTurn, ninja));
    // It deals combat damage.
    play_to(&mut g, TurnStep::PostcombatMain, &[], &[]);
    assert_eq!(g.s.player(them).life(), 17);
    assert_eq!(g.s.player(me).life(), 30);
}

#[test]
fn the_ninja_attacks_the_planeswalker_the_returned_creature_attacked() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let walker = g.give(them, WALKER.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, NINJA.name, Zone::Hand);
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &[(bear, Some(walker))],
        &[],
    );
    assert_eq!(
        g.s.object(bear).attack_target(),
        Some(AttackTarget::Planeswalker(walker))
    );
    sneak_in(&mut g, ninja, bear);
    assert_eq!(
        g.s.object(ninja).attack_target(),
        Some(AttackTarget::Planeswalker(walker))
    );
    play_to(&mut g, TurnStep::PostcombatMain, &[], &[]);
    assert_eq!(g.s.player(them).life(), 20);
    let loyalty =
        g.s.counters_of(walker, crate::facade::state::CounterKind::Loyalty);
    assert_eq!(vellum_kernel::Number::to_i64(loyalty), 2);
}

#[test]
fn the_ninja_enters_out_of_combat_once_that_planeswalker_has_left() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let walker = g.give(them, WALKER.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, NINJA.name, Zone::Hand);
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &[(bear, Some(walker))],
        &[],
    );
    g.pick(ninjutsu(ninja));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    // The planeswalker leaves while the ability is on the stack (see CR 508.4a).
    crate::facade::replacement::event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        walker,
        Zone::Graveyard,
        crate::facade::replacement::event::Reason::Effect,
    )
    .unwrap();
    g.pass_both();
    let o = g.s.object(ninja);
    assert_eq!(o.zone(), Zone::Battlefield);
    assert!(o.is_tapped());
    assert!(!o.is_attacking());
}

#[test]
fn ninjutsu_is_not_offered_before_blockers_nor_with_only_blocked_attackers() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let blocker = g.give(them, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, NINJA.name, Zone::Hand);
    assert!(index_of(&g.current(), ninjutsu(ninja)).is_none());
    play_to(&mut g, TurnStep::DeclareAttackers, &[(bear, None)], &[]);
    assert!(g.s.object(bear).is_attacking());
    assert!(index_of(&g.current(), ninjutsu(ninja)).is_none());
    play_to(&mut g, TurnStep::DeclareBlockers, &[], &[(blocker, bear)]);
    assert!(g.s.object(bear).is_blocked());
    assert!(index_of(&g.current(), ninjutsu(ninja)).is_none());
}

#[test]
fn the_returned_creature_is_chosen_among_the_unblocked_attackers() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let ox = g.give(me, OX.name, Zone::Battlefield);
    let other_ninja = g.give(me, NINJA.name, Zone::Battlefield);
    let blocker = g.give(them, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, NINJA.name, Zone::Hand);
    let attacks = [(bear, None), (ox, None), (other_ninja, None)];
    play_to(
        &mut g,
        TurnStep::DeclareBlockers,
        &attacks,
        &[(blocker, bear)],
    );
    assert!(g.s.object(bear).is_blocked());
    g.pick(ninjutsu(ninja));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::ReturnToHandCost);
    assert!(object_index(&d, bear).is_none());
    assert!(object_index(&d, ox).is_some());
    assert!(object_index(&d, other_ninja).is_some());
}

#[test]
fn a_noncreature_permanent_with_ninjutsu_enters_tapped_and_out_of_combat() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let relic = g.give(g.me, RELIC.name, Zone::Hand);
    play_to(&mut g, TurnStep::DeclareBlockers, &[(bear, None)], &[]);
    sneak_in(&mut g, relic, bear);
    let o = g.s.object(relic);
    assert_eq!(o.zone(), Zone::Battlefield);
    assert!(o.is_tapped());
    assert!(!o.is_attacking());
}

/// Commander ninjutsu (CR 702.49d) in three-player Commander games: command zone activation,
/// defender preservation, no commander tax paid or added, CR 400.7 original-zone resolution,
/// cost reduction, and ordinary hand ninjutsu kept out of the command zone.
mod commander_ninjutsu {
    use super::{BEAR, LAND, NINJA, OX, WALKER};
    use crate::COMMANDER_FORMAT;
    use crate::facade::card::{
        Ability, CardDef, Castings, Face, FaceIx, ManaCost, ObjectAbility, Players, Purpose,
        RuleChange, Trigger, Types,
    };
    use crate::facade::ids::Seat;
    use crate::facade::replacement::event::{Reason, Sink, move_one};
    use crate::facade::state::{AttackTarget, State, Tracker, TurnStep, Zone};
    use crate::facade::zone::Place;
    use crate::facade::{
        CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Layout, Opt,
        Profile, Replay, Scratch, Step, apply, next, rederive,
    };
    use vellum_card::effect::build::{gain_life, you};
    use vellum_card::{AbilityCost, AbilitySources, CostedAbilities};

    type LargeSlot = <Large as Layout>::Slot;

    fn decide(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) -> Decision<Large> {
        match next(s, t, x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }

    static COMMANDER_NINJA: CardDef = CardDef {
        name: "Test Commander Ninja",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            cost: ManaCost::new(2, [0, 0, 0, 0, 0, 0]),
            types: Types::CREATURE,
            power: Some(1),
            toughness: Some(3),
            abilities: &[
                Ability::commander_ninjutsu(ManaCost::new(1, [0, 0, 0, 0, 0, 0])),
                Ability::triggered(&Trigger::ATTACKS).effect(&gain_life(you(), 1)),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&gain_life(you(), 10)),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static REDUCER: CardDef = CardDef {
        name: "Test Ninjutsu Reducer",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(2),
            toughness: Some(2),
            abilities: &[Ability::rule_change(&RuleChange::ability_costs(
                Players::You,
                AbilityCost {
                    sources: AbilitySources::Any,
                    mana_abilities: false,
                    less: 1,
                    min_mana: 0,
                    more: 0,
                    only: CostedAbilities::Ninjutsu,
                    targeting: None,
                },
            ))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static COMMANDER_CARDS: CardTable = CardTable::new(&[
        &LAND,
        &NINJA,
        &COMMANDER_NINJA,
        &BEAR,
        &OX,
        &WALKER,
        &REDUCER,
    ]);
    const LIBRARY: &Decklist = &[
        (30, LAND.name),
        (2, BEAR.name),
        (2, OX.name),
        (2, WALKER.name),
        (2, REDUCER.name),
        (2, NINJA.name),
    ];

    fn commander_game(
        leader: &'static str,
    ) -> (GameTable, State<Large>, Scratch<Large>, LargeSlot) {
        let commanders: &[(u8, &'static str)] = &[(1, leader)];
        let t = GameTable::with_commanders(
            COMMANDER_FORMAT,
            &COMMANDER_CARDS,
            &[LIBRARY; 3],
            &[commanders; 3],
            &[],
        )
        .unwrap();
        let mut s = State::<Large>::deal(&t, 11, Profile::EXACT).unwrap();
        let mut x = Scratch::new();
        while decide(&t, &mut s, &mut x).kind != DecisionKind::Priority {
            apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        }
        let commander = crate::fixture_slots(s.commanders_of(Seat::P0))
            .next()
            .expect("P0 commander");
        (t, s, x, commander)
    }

    fn give(
        t: &GameTable,
        s: &mut State<Large>,
        player: Seat,
        name: &str,
        zone: Zone,
    ) -> LargeSlot {
        let slot = s
            .library(player)
            .iter()
            .copied()
            .find(|&slot| s.definition_name(t, slot) == name)
            .expect("card in library");
        s.board().place(slot, zone).unwrap();
        slot
    }

    fn opt_index(d: &crate::facade::Decision<Large>, want: Opt<Large>) -> Option<Choice> {
        (0..d.len() as u16)
            .map(Choice)
            .find(|&c| d.candidates.option(c) == Some(want))
    }

    fn pick(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>, want: Opt<Large>) {
        let d = decide(t, s, x);
        let choice = opt_index(&d, want).unwrap_or_else(|| panic!("expected {want:?} in {d:?}"));
        apply(s, t, x, &mut Replay, choice);
    }

    fn start_combat_with(
        t: &GameTable,
        s: &mut State<Large>,
        x: &mut Scratch<Large>,
        attacks: &[(LargeSlot, Opt<Large>)],
    ) {
        {
            let mut board = s.board();
            board.set_active(Seat::P0);
            board.set_step(TurnStep::BeginningOfCombat);
            board.set_priority(Seat::P0);
        }
        rederive(s, t).unwrap();
        let mut attacked = 0;
        loop {
            let d = decide(t, s, x);
            match d.kind {
                DecisionKind::Priority if s.turn().step() == TurnStep::DeclareBlockers => return,
                DecisionKind::Priority => pick(t, s, x, Opt::Pass),
                DecisionKind::Attacker => match attacks.get(attacked) {
                    Some(&(slot, _)) => pick(t, s, x, Opt::attack(slot)),
                    None => pick(t, s, x, Opt::Done),
                },
                DecisionKind::AttackTarget => {
                    pick(t, s, x, attacks[attacked].1);
                    attacked += 1;
                }
                DecisionKind::Blocker => pick(t, s, x, Opt::Done),
                _ => panic!("unexpected {d:?}"),
            }
        }
    }

    fn object_index(d: &Decision<Large>, slot: LargeSlot) -> Option<Choice> {
        (0..d.len() as u16)
            .map(Choice)
            .find(|&c| d.candidates.object(c) == Some(slot))
    }

    fn pick_object(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>, slot: LargeSlot) {
        let d = current(t, s, x);
        let choice = object_index(&d, slot).unwrap_or_else(|| panic!("expected {slot:?} in {d:?}"));
        apply(s, t, x, &mut Replay, choice);
    }

    fn current(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) -> Decision<Large> {
        crate::facade::continuous::layers::refresh(s, t, &mut x.events).unwrap();
        crate::facade::engine::decision(s, t, &mut x.events).unwrap()
    }

    fn finish_activation(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) {
        while current(t, s, x).kind != DecisionKind::Priority {
            apply(s, t, x, &mut Replay, Choice(0));
        }
    }

    fn resolve_stack(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) {
        while !s.stack().is_empty() {
            let d = current(t, s, x);
            assert_eq!(d.kind, DecisionKind::Priority, "unexpected {d:?}");
            let pass = opt_index(&d, Opt::Pass).expect("pass");
            apply(s, t, x, &mut Replay, pass);
        }
    }

    fn cmd_ninjutsu(slot: LargeSlot) -> Opt<Large> {
        Opt::Activate {
            slot,
            ability: ObjectAbility::own(0),
        }
    }

    #[test]
    fn ordinary_ninjutsu_cannot_be_activated_from_command_zone() {
        let (t, mut s, mut x, commander) = commander_game(NINJA.name);
        give(&t, &mut s, Seat::P0, LAND.name, Zone::Battlefield);
        let bear = give(&t, &mut s, Seat::P0, BEAR.name, Zone::Battlefield);
        let hand_ninja = give(&t, &mut s, Seat::P0, NINJA.name, Zone::Hand);
        start_combat_with(&t, &mut s, &mut x, &[(bear, Opt::AttackPlayer(Seat::P1))]);
        let d = decide(&t, &mut s, &mut x);
        // Ordinary ninjutsu is offered from hand, never from the command zone.
        assert!(opt_index(&d, cmd_ninjutsu(hand_ninja)).is_some());
        assert!(opt_index(&d, cmd_ninjutsu(commander)).is_none());
    }

    #[test]
    fn commander_ninjutsu_after_earlier_cast_pays_and_adds_no_commander_tax() {
        let (t, mut s, mut x, commander) = commander_game(COMMANDER_NINJA.name);
        // Cast the commander once from the command zone so commander tax is {2}.
        for _ in 0..2 {
            give(&t, &mut s, Seat::P0, LAND.name, Zone::Battlefield);
        }
        {
            let mut board = s.board();
            board.set_active(Seat::P0);
            board.set_step(TurnStep::PrecombatMain);
            board.set_priority(Seat::P0);
        }
        rederive(&mut s, &t).unwrap();
        pick(
            &t,
            &mut s,
            &mut x,
            Opt::Cast {
                slot: commander,
                face: FaceIx::FRONT,
                costs: Castings::NONE,
            },
        );
        finish_activation(&t, &mut s, &mut x);
        resolve_stack(&t, &mut s, &mut x);
        assert_eq!(s.object(commander).zone(), Zone::Battlefield);
        assert_eq!(s.casts(commander), 1);

        // Return commander to the command zone, leaving only one untapped land for {1}.
        s.move_object(&mut Sink::off(), commander, Zone::Command, Place::Top)
            .unwrap();
        give(&t, &mut s, Seat::P0, LAND.name, Zone::Battlefield);
        let bear = give(&t, &mut s, Seat::P0, BEAR.name, Zone::Battlefield);
        let ox = give(&t, &mut s, Seat::P0, OX.name, Zone::Battlefield);
        start_combat_with(
            &t,
            &mut s,
            &mut x,
            &[
                (bear, Opt::AttackPlayer(Seat::P1)),
                (ox, Opt::AttackPlayer(Seat::P2)),
            ],
        );

        let life_before = s.player(Seat::P0).life();
        pick(&t, &mut s, &mut x, cmd_ninjutsu(commander));
        let d = current(&t, &mut s, &mut x);
        assert_eq!(d.kind, DecisionKind::ChooseObject);
        assert_eq!(d.prompt.purpose, Purpose::ReturnToHandCost);
        pick_object(&t, &mut s, &mut x, bear);
        finish_activation(&t, &mut s, &mut x);
        resolve_stack(&t, &mut s, &mut x);

        let o = s.object(commander);
        assert_eq!(o.zone(), Zone::Battlefield);
        assert!(o.is_tapped());
        assert_eq!(o.attack_target(), Some(AttackTarget::Player(Seat::P1)));
        assert_eq!(s.object(bear).zone(), Zone::Hand);
        // Neither paid nor incremented commander tax (CR 903.8), and never declared as attacker.
        assert_eq!(s.casts(commander), 1);
        assert_eq!(s.player(Seat::P0).life(), life_before);
        assert!(!s.tracked(Tracker::AttackedThisTurn, commander));
    }

    #[test]
    fn commander_ninjutsu_preserves_planeswalker_and_resolves_from_original_zone_only() {
        // Preserves planeswalker defender from the command zone.
        let (t, mut s, mut x, commander) = commander_game(COMMANDER_NINJA.name);
        give(&t, &mut s, Seat::P0, LAND.name, Zone::Battlefield);
        let walker = give(&t, &mut s, Seat::P1, WALKER.name, Zone::Hand);
        move_one(
            &mut s,
            &t,
            &mut x.events,
            walker,
            Zone::Battlefield,
            Reason::Effect,
        )
        .unwrap();
        let bear = give(&t, &mut s, Seat::P0, BEAR.name, Zone::Battlefield);
        start_combat_with(&t, &mut s, &mut x, &[(bear, Opt::Defender(Some(walker)))]);
        pick(&t, &mut s, &mut x, cmd_ninjutsu(commander));
        finish_activation(&t, &mut s, &mut x);
        resolve_stack(&t, &mut s, &mut x);
        assert_eq!(s.object(commander).zone(), Zone::Battlefield);
        assert_eq!(
            s.object(commander).attack_target(),
            Some(AttackTarget::Planeswalker(walker))
        );

        // Moving out of the command zone before resolution prevents entry (CR 400.7).
        let (t, mut s, mut x, commander) = commander_game(COMMANDER_NINJA.name);
        give(&t, &mut s, Seat::P0, LAND.name, Zone::Battlefield);
        let bear = give(&t, &mut s, Seat::P0, BEAR.name, Zone::Battlefield);
        start_combat_with(&t, &mut s, &mut x, &[(bear, Opt::AttackPlayer(Seat::P1))]);
        pick(&t, &mut s, &mut x, cmd_ninjutsu(commander));
        finish_activation(&t, &mut s, &mut x);
        s.move_object(&mut Sink::off(), commander, Zone::Hand, Place::Top)
            .unwrap();
        assert_eq!(s.object(commander).zone(), Zone::Hand);
        resolve_stack(&t, &mut s, &mut x);
        assert_eq!(s.object(commander).zone(), Zone::Hand);
    }

    #[test]
    fn commander_ninjutsu_uses_reducer_in_command_zone_and_works_from_hand() {
        // Reducer makes {1} commander ninjutsu free ({0}) from the command zone with no lands.
        let (t, mut s, mut x, commander) = commander_game(COMMANDER_NINJA.name);
        give(&t, &mut s, Seat::P0, REDUCER.name, Zone::Battlefield);
        let bear = give(&t, &mut s, Seat::P0, BEAR.name, Zone::Battlefield);
        start_combat_with(&t, &mut s, &mut x, &[(bear, Opt::AttackPlayer(Seat::P2))]);
        pick(&t, &mut s, &mut x, cmd_ninjutsu(commander));
        finish_activation(&t, &mut s, &mut x);
        resolve_stack(&t, &mut s, &mut x);
        assert_eq!(s.object(commander).zone(), Zone::Battlefield);
        assert_eq!(
            s.object(commander).attack_target(),
            Some(AttackTarget::Player(Seat::P2))
        );

        // Commander ninjutsu also works from hand.
        let (t, mut s, mut x, commander) = commander_game(COMMANDER_NINJA.name);
        s.move_object(&mut Sink::off(), commander, Zone::Hand, Place::Top)
            .unwrap();
        give(&t, &mut s, Seat::P0, LAND.name, Zone::Battlefield);
        let bear = give(&t, &mut s, Seat::P0, BEAR.name, Zone::Battlefield);
        start_combat_with(&t, &mut s, &mut x, &[(bear, Opt::AttackPlayer(Seat::P1))]);
        pick(&t, &mut s, &mut x, cmd_ninjutsu(commander));
        finish_activation(&t, &mut s, &mut x);
        resolve_stack(&t, &mut s, &mut x);
        assert_eq!(s.object(commander).zone(), Zone::Battlefield);
        assert_eq!(
            s.object(commander).attack_target(),
            Some(AttackTarget::Player(Seat::P1))
        );
    }
}
