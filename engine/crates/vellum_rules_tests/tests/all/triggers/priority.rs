//! Priority after a targeted triggered ability is put on the stack (CR 117.5).
//!
//! Choosing targets for a triggered ability does not give its controller priority: "Then the
//! player who would have received priority does so" (CR 117.5).

use vellum_card::effect::build::{destroy, gain_life, target, target_player, you};

use super::LAND;
use crate::facade::card::{
    Ability, CardDef, Face, Filter, ManaCost, Players, TargetSpec, Trigger, Types,
};
use crate::facade::ids::Seat;
use crate::facade::layout::Layout;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, ConcreteLayout, Decision, DecisionKind, Decklist, GameTable, Large, Opt,
    Profile, Replay, Scratch, Small, State, Step, apply, next,
};
use vellum_kernel::format::Format;

/// A 2/2 creature: "When this creature dies, target player gains 1 life."
static MARTYR: CardDef = vellum_card::definition::card(
    "Test Martyr",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::player())
            .effect(&gain_life(target_player(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An artifact: "Whenever an opponent casts a spell, target player gains 1 life."
static WATCHER: CardDef = vellum_card::definition::card(
    "Test Watcher",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
                .target(&TargetSpec::player())
                .effect(&gain_life(target_player(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A zero-mana instant: "Destroy target creature."
static KILL: CardDef = vellum_card::definition::card(
    "Test Kill",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))])],
);

/// A zero-mana instant: "You gain 1 life." Kept in hand so every player has a priority action.
static HOLD: CardDef = vellum_card::definition::card(
    "Test Hold",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MARTYR, &WATCHER, &KILL, &HOLD]);

const DECK: &Decklist = &[
    (28, LAND.name),
    (2, MARTYR.name),
    (2, WATCHER.name),
    (2, KILL.name),
    (6, HOLD.name),
];

fn advance_to_main<L: ConcreteLayout>(t: &GameTable, s: &mut State<L>, x: &mut Scratch<L>) {
    loop {
        let Step::Decide(_) = next(s, t, x, &mut Replay) else {
            panic!("the game ended before its first main phase");
        };
        if s.turn().step() == TurnStep::PrecombatMain {
            return;
        }
        apply(s, t, x, &mut Replay, Choice(0));
    }
}

fn find_owned<L: Layout>(t: &GameTable, s: &State<L>, owner: Seat, name: &str) -> L::Slot {
    let matches = |slot: L::Slot| t.def(s.definition(slot).record(t).0).name == name;
    s.library(owner)
        .iter()
        .copied()
        .find(|&slot| matches(slot))
        .or_else(|| {
            crate::fixture_slots(s.zone(ZoneKey::Of(owner, Zone::Hand))).find(|&slot| matches(slot))
        })
        .unwrap_or_else(|| panic!("{name} not in {owner:?}'s library or hand"))
}

fn place<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    x: &mut Scratch<L>,
    owner: Seat,
    name: &str,
    zone: Zone,
) -> L::Slot {
    let slot = find_owned(t, s, owner, name);
    if !s.in_zone(zone).contains(slot) {
        event::move_one(s, t, &mut x.events, slot, zone, Reason::Effect).unwrap();
    }
    slot
}

fn decide<L: ConcreteLayout>(t: &GameTable, s: &mut State<L>, x: &mut Scratch<L>) -> Decision<L> {
    match next(s, t, x, &mut Replay) {
        Step::Decide(d) => d,
        other => panic!("game ended unexpectedly: {other:?}"),
    }
}

fn choose<L: ConcreteLayout>(
    t: &GameTable,
    s: &mut State<L>,
    x: &mut Scratch<L>,
    d: &Decision<L>,
    predicate: impl Fn(Opt<L>) -> bool,
) {
    let i = d
        .candidates
        .options()
        .position(predicate)
        .unwrap_or_else(|| panic!("expected option not found in {d:?}"));
    apply(s, t, x, &mut Replay, Choice::at(i));
}

fn pass<L: ConcreteLayout>(t: &GameTable, s: &mut State<L>, x: &mut Scratch<L>, expected: Seat) {
    let d = decide(t, s, x);
    assert_eq!(d.kind, DecisionKind::Priority);
    assert_eq!(d.player, expected);
    choose(t, s, x, &d, |o| o == Opt::Pass);
}

#[test]
fn targeted_dies_trigger_leaves_priority_with_active_player_in_two_player() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::<Small>::new(&t, 7, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    advance_to_main(&t, &mut s, &mut x);

    let active = s.turn().active();
    let opponent = s.next_player(active);

    let martyr = place(&t, &mut s, &mut x, opponent, MARTYR.name, Zone::Battlefield);
    let kill = place(&t, &mut s, &mut x, active, KILL.name, Zone::Hand);
    place(&t, &mut s, &mut x, active, HOLD.name, Zone::Hand);
    place(&t, &mut s, &mut x, opponent, HOLD.name, Zone::Hand);

    // Active player casts Kill targeting opponent's Martyr.
    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, active));
    choose(
        &t,
        &mut s,
        &mut x,
        &d,
        |o| matches!(o, Opt::Cast { slot, .. } if slot == kill),
    );

    // Both players pass so Kill resolves and destroys Martyr.
    pass(&t, &mut s, &mut x, active);
    pass(&t, &mut s, &mut x, opponent);

    // Opponent chooses a target for Martyr's dies trigger.
    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Target, opponent));
    choose(&t, &mut s, &mut x, &d, |o| o == Opt::Player(opponent));

    // CR 117.5: after the trigger is put on the stack, the active player receives priority,
    // not the trigger's controller, with passes reset to zero.
    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, active));
    assert_eq!(s.turn().passes(), 0);
    choose(&t, &mut s, &mut x, &d, |o| o == Opt::Pass);

    // Opponent then receives priority before the trigger resolves.
    pass(&t, &mut s, &mut x, opponent);
    let _ = decide(&t, &mut s, &mut x);
    assert_eq!(s.player(opponent).life(), 21);
    assert!(s.in_zone(Zone::Graveyard).contains(martyr));
}

#[test]
fn targeted_triggers_leave_priority_with_expected_player_in_three_player() {
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 3], &[]).unwrap();
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    advance_to_main(&t, &mut s, &mut x);

    let p0 = s.turn().active();
    let p1 = s.next_player(p0);
    let p2 = s.next_player(p1);

    let martyr = place(&t, &mut s, &mut x, p2, MARTYR.name, Zone::Battlefield);
    let kill = place(&t, &mut s, &mut x, p0, KILL.name, Zone::Hand);
    place(&t, &mut s, &mut x, p0, HOLD.name, Zone::Hand);
    let p1_hold = place(&t, &mut s, &mut x, p1, HOLD.name, Zone::Hand);
    place(&t, &mut s, &mut x, p2, HOLD.name, Zone::Hand);

    // Case 1: P0 destroys P2's Martyr; after P2 targets the dies trigger, P0 gets priority.
    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, p0));
    choose(
        &t,
        &mut s,
        &mut x,
        &d,
        |o| matches!(o, Opt::Cast { slot, .. } if slot == kill),
    );
    pass(&t, &mut s, &mut x, p0);
    pass(&t, &mut s, &mut x, p1);
    pass(&t, &mut s, &mut x, p2);

    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Target, p2));
    choose(&t, &mut s, &mut x, &d, |o| o == Opt::Player(p2));

    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, p0));
    assert_eq!(s.turn().passes(), 0);
    choose(&t, &mut s, &mut x, &d, |o| o == Opt::Pass);
    pass(&t, &mut s, &mut x, p1);
    pass(&t, &mut s, &mut x, p2);

    // Trigger resolved; P0 has priority again.
    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, p0));
    assert_eq!(s.player(p2).life(), 21);
    assert!(s.in_zone(Zone::Graveyard).contains(martyr));

    // Case 2: P0 passes to P1, who casts a spell triggering P2's targeted Watcher.
    // Per CR 117.3c and CR 117.5, P1 (the spell's caster) must receive priority after P2
    // chooses the trigger's target — neither P2 nor P0.
    place(&t, &mut s, &mut x, p2, WATCHER.name, Zone::Battlefield);
    // Give P1 a second Hold so P1 still has a priority action after casting the first one.
    place(&t, &mut s, &mut x, p1, HOLD.name, Zone::Hand);

    choose(&t, &mut s, &mut x, &d, |o| o == Opt::Pass);
    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, p1));
    choose(
        &t,
        &mut s,
        &mut x,
        &d,
        |o| matches!(o, Opt::Cast { slot, .. } if slot == p1_hold),
    );

    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Target, p2));
    choose(&t, &mut s, &mut x, &d, |o| o == Opt::Player(p2));

    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, p1));
    assert_eq!(s.turn().passes(), 0);
    choose(&t, &mut s, &mut x, &d, |o| o == Opt::Pass);
    pass(&t, &mut s, &mut x, p2);
    pass(&t, &mut s, &mut x, p0);

    // Watcher's trigger resolved; P0 now receives priority with P1's Hold still on the stack.
    let d = decide(&t, &mut s, &mut x);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, p0));
    assert_eq!(s.player(p2).life(), 22);
}
