//! Saddle ([`Ability::saddle`]) with test-only creatures: what pays it, how long a permanent
//! stays saddled, and that "attacks while saddled" is asked as the creature attacks.

use vellum_card::prelude::*;
use vellum_kernel::memos::ObjectMarks;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Duration;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};
use vellum_card::ObjectAbility;

/// A 2/2 Mount with "Whenever this creature attacks while saddled, you gain 3 life." and
/// "Saddle 3".
static MOUNT: CardDef = card(
    "Test Mount",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::triggered(&Trigger::ATTACKS)
                .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
                .effect(&gain_life(Players::You, 3)),
            Ability::saddle(3),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A vanilla 3/3.
static OX: CardDef = card(
    "Test Ox",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A vanilla 2/2.
static CALF: CardDef = card(
    "Test Calf",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A -1/2 creature that crews and saddles as though its power were 3 greater.
static WEAKLING: CardDef = card(
    "Test Weakling",
    &[Face {
        types: Types::CREATURE,
        power: Some(-1),
        toughness: Some(2),
        abilities: &[Ability::rule_change(&crews_with(
            Objects::This,
            CrewPower::Plus(3),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 0/1 creature with both ways to crew with more than its power.
static STALWART: CardDef = card(
    "Test Stalwart",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[
            Ability::rule_change(&crews_with(Objects::This, CrewPower::Toughness)),
            Ability::rule_change(&crews_with(Objects::This, CrewPower::Plus(2))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 that crews, but does not saddle, as though its power were 2 greater.
static CREWER: CardDef = card(
    "Test Crewer",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::rule_change(&crews_with(
            Objects::This,
            CrewPower::PlusToCrew(2),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 0/3 that crews, but does not saddle, with its toughness.
static HAULER: CardDef = card(
    "Test Hauler",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(3),
        abilities: &[Ability::rule_change(&crews_with(
            Objects::This,
            CrewPower::ToughnessToCrew,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A Vehicle with crew 3.
static VEHICLE: CardDef = card(
    "Test Vehicle",
    &[Face {
        types: Types::ARTIFACT,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::crew(3)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MOUNT, &OX, &CALF]);
static PILOT_CARDS: CardTable = CardTable::new(&[
    &LAND, &MOUNT, &WEAKLING, &STALWART, &CREWER, &HAULER, &VEHICLE,
]);
const PILOT_DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Mount"),
    (4, "Test Weakling"),
    (4, "Test Stalwart"),
    (4, "Test Crewer"),
    (1, "Test Hauler"),
    (1, "Test Vehicle"),
];
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Mount"),
    (4, "Test Ox"),
    (4, "Test Calf"),
];

/// The saddle ability of the Mount in `slot`.
const fn saddle(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(1),
    }
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority
        && (0..d.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(opt))
}

fn saddled(g: &Game, slot: Slot) -> bool {
    g.s.marks(slot).contains(ObjectMarks::SADDLED)
}

/// Saddles the Mount in `slot` with the creatures in `with`, picked in order where the
/// payment asks, and resolves the ability.
fn saddles(g: &mut Game, mount: Slot, with: &[Slot]) {
    g.pick(saddle(mount));
    for &creature in with {
        let d = g.current();
        if d.kind == DecisionKind::ChooseObject {
            assert_eq!(d.prompt.purpose, Purpose::Saddle, "{d:?}");
            g.pick_object(creature);
        }
    }
    g.pass_both();
}

/// Attacks with `attacker` alone and passes through the attack's triggers to the end of combat.
/// `before_trigger` runs as attackers have been declared.
fn attack(g: &mut Game, attacker: Slot, mut before_trigger: impl FnMut(&mut Game)) {
    let mut declared = false;
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Attacker if !declared => {
                declared = true;
                g.pick(Opt::attack(attacker));
                before_trigger(g);
            }
            DecisionKind::Attacker => g.pick(Opt::Done),
            _ if g.s.turn().step() >= TurnStep::EndOfCombat => return,
            _ => g.choose(Choice(0)),
        }
    }
}

fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let mount = g.give(me, MOUNT.name, Zone::Battlefield);
    (g, mount)
}

#[test]
fn saddle_is_paid_with_exactly_n_power_or_more_and_never_with_less() {
    let (mut g, mount) = game();
    let me = g.me;
    let calf = g.give(me, CALF.name, Zone::Battlefield);
    assert!(
        !offers(&mut g, saddle(mount)),
        "2 power doesn't pay saddle 3"
    );
    let ox = g.give(me, OX.name, Zone::Battlefield);
    assert!(offers(&mut g, saddle(mount)));
    // The Ox alone pays exactly 3; it is the first pick here.
    saddles(&mut g, mount, &[ox]);
    assert!(saddled(&g, mount));
    assert!(
        !g.s.object(calf).is_tapped(),
        "the payment stops once 3 is met"
    );
}

#[test]
fn a_saddled_mount_can_be_saddled_again() {
    let (mut g, mount) = game();
    let me = g.me;
    let first = g.give(me, OX.name, Zone::Battlefield);
    let second = g.give(me, OX.name, Zone::Battlefield);
    saddles(&mut g, mount, &[first]);
    assert!(saddled(&g, mount));
    assert!(offers(&mut g, saddle(mount)));
    saddles(&mut g, mount, &[second]);
    assert!(saddled(&g, mount));
    // The two Oxen are alike, so either may pay first; both are tapped now.
    assert!(g.s.object(first).is_tapped() && g.s.object(second).is_tapped());
}

#[test]
fn saddled_ends_at_end_of_turn_and_as_the_mount_leaves() {
    let (mut g, mount) = game();
    let me = g.me;
    let ox = g.give(me, OX.name, Zone::Battlefield);
    saddles(&mut g, mount, &[ox]);
    assert!(saddled(&g, mount));
    g.s.expire(Duration::EndOfTurn);
    assert!(!saddled(&g, mount));

    g.s.board().set_tapped(ox, false);
    saddles(&mut g, mount, &[ox]);
    assert!(saddled(&g, mount));
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        mount,
        Zone::Hand,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert!(
        !saddled(&g, mount),
        "a new object is not saddled (CR 400.7)"
    );
}

#[test]
fn attacks_while_saddled_triggers_only_if_saddled_as_it_attacks() {
    let (mut g, mount) = game();
    let me = g.me;
    let ox = g.give(me, OX.name, Zone::Battlefield);
    saddles(&mut g, mount, &[ox]);
    attack(&mut g, mount, |_| {});
    assert_eq!(g.s.player(me).life(), 23);

    // Unsaddled as it attacks: becoming saddled once attackers are declared is too late.
    let (mut g, mount) = game();
    let me = g.me;
    attack(&mut g, mount, |g| {
        g.s.mark(mount, ObjectMarks::SADDLED).unwrap();
    });
    assert_eq!(g.s.player(me).life(), 20);
}

#[test]
fn saddle_renders_its_keyword() {
    assert_eq!(
        vellum_card_text::render_face(&MOUNT, vellum_card::FaceIx::FRONT),
        "Whenever this creature attacks while saddled, you gain 3 life.\nSaddle 3"
    );
}

/// A creature with power -1 that saddles as though its power were 3 greater counts as 2, so one
/// can't pay saddle 3 and two can: the bonus is added before a total below 0 becomes 0.
#[test]
fn a_bonus_to_crew_power_is_added_to_a_power_below_zero() {
    let mut g = Game::with(&PILOT_CARDS, PILOT_DECK, Profile::EXACT);
    let me = g.me;
    let mount = g.give(me, MOUNT.name, Zone::Battlefield);
    g.give(me, WEAKLING.name, Zone::Battlefield);
    assert!(!offers(&mut g, saddle(mount)));
    g.give(me, WEAKLING.name, Zone::Battlefield);
    assert!(offers(&mut g, saddle(mount)));
}

/// "Crews Vehicles as though its power were 2 greater" says nothing of Mounts (see CR 609.4): the
/// 1/1 pays crew 3 alone, and saddle 3 takes three of them.
#[test]
fn a_bonus_to_crewing_alone_does_not_saddle() {
    let mut g = Game::with(&PILOT_CARDS, PILOT_DECK, Profile::EXACT);
    let me = g.me;
    let mount = g.give(me, MOUNT.name, Zone::Battlefield);
    let vehicle = g.give(me, VEHICLE.name, Zone::Battlefield);
    let crew = Opt::Activate {
        slot: vehicle,
        ability: ObjectAbility::own(0),
    };
    let first = g.give(me, CREWER.name, Zone::Battlefield);
    assert!(offers(&mut g, crew));
    assert!(!offers(&mut g, saddle(mount)));
    let second = g.give(me, CREWER.name, Zone::Battlefield);
    assert!(!offers(&mut g, saddle(mount)));
    let third = g.give(me, CREWER.name, Zone::Battlefield);
    assert!(offers(&mut g, saddle(mount)));
    saddles(&mut g, mount, &[first, second, third]);
    assert!(saddled(&g, mount));
    for slot in [first, second, third] {
        assert!(
            g.s.object(slot).is_tapped(),
            "each one's 1 power was needed"
        );
    }
}

/// Both "as though" effects apply (see CR 609.4a): the 0/1 counts as its toughness of 1 and 2
/// more, which pays saddle 3 alone.
#[test]
fn crewing_with_toughness_and_a_bonus_adds_the_bonus_to_the_toughness() {
    let mut g = Game::with(&PILOT_CARDS, PILOT_DECK, Profile::EXACT);
    let me = g.me;
    let mount = g.give(me, MOUNT.name, Zone::Battlefield);
    let stalwart = g.give(me, STALWART.name, Zone::Battlefield);
    assert!(offers(&mut g, saddle(mount)));
    saddles(&mut g, mount, &[stalwart]);
    assert!(saddled(&g, mount));
}

/// "Crews Vehicles using its toughness rather than its power" says nothing of Mounts (see
/// CR 609.4): the 0/3 pays crew 3 alone, and saddles with its power of 0.
#[test]
fn a_toughness_for_crewing_alone_does_not_saddle() {
    let mut g = Game::with(&PILOT_CARDS, PILOT_DECK, Profile::EXACT);
    let me = g.me;
    let mount = g.give(me, MOUNT.name, Zone::Battlefield);
    let vehicle = g.give(me, VEHICLE.name, Zone::Battlefield);
    g.give(me, HAULER.name, Zone::Battlefield);
    let crew = Opt::Activate {
        slot: vehicle,
        ability: ObjectAbility::own(0),
    };
    assert!(offers(&mut g, crew));
    assert!(!offers(&mut g, saddle(mount)));
}

/// A 1/1 Mount with "Saddle 3", matching Brightfield Glider's saddle cost and power.
static SMALL_MOUNT: CardDef = card(
    "Test Small Mount",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::saddle(3)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static STACK_CARDS: CardTable = CardTable::new(&[&LAND, &SMALL_MOUNT, &HAULER]);
const STACK_DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Small Mount"),
    (4, "Test Hauler"),
];

fn offers_saddle_large(t: &'static CardTable, deck: &Decklist, hauler: bool) -> bool {
    let (t, mut s) = super::batched_triggers::large_game_of(t, deck);
    let p0 = crate::facade::ids::Seat::P0;
    super::batched_triggers::create_tokens_via_rules(&t, &mut s, p0, &SMALL_MOUNT, 3);
    if hauler {
        super::batched_triggers::create_tokens_via_rules(&t, &mut s, p0, &HAULER, 1);
    }
    let mount = s
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| t.def(s.definition(slot).record(&t).0).name == SMALL_MOUNT.name)
        .expect("stacked mount tokens");
    let mut x = crate::facade::Scratch::new();
    let crate::facade::Step::Decide(d) =
        crate::facade::next(&mut s, &t, &mut x, &mut crate::facade::Replay)
    else {
        panic!("expected priority decision");
    };
    let crate::facade::Candidates::Options(options) = d.candidates else {
        panic!("expected option candidates");
    };
    let want = Opt::Activate {
        slot: mount,
        ability: ObjectAbility::own(0),
    };
    options.iter().any(|&opt| opt == want)
}

/// Three 1/1 Mount tokens in one stack can only tap the other two (total power 2) to saddle 3,
/// so saddle must not be offered (CR 702.171a).
#[test]
fn stacked_mounts_do_not_count_themselves_toward_saddle() {
    assert!(!offers_saddle_large(&STACK_CARDS, STACK_DECK, false));
}

/// With a `CrewsWith` rule change in play, `enough_crew` runs instead of the fast path and must
/// likewise exclude the saddling token itself when summing total power.
#[test]
fn stacked_mounts_do_not_count_themselves_toward_saddle_with_crew_rules() {
    assert!(!offers_saddle_large(&STACK_CARDS, STACK_DECK, true));
}
