//! "This ability triggers only twice each turn." (`Limit::TwiceEachTurn`) on an ability that
//! permanents grant, as Nadu, Winged Wisdom's does, and the limit of an ability that another
//! card grants beside it. Each time an ability triggers, its controller gains 1 life. The same limit
//! on an activated ability says "Activate no more than twice each turn."

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[creature(), yours()]));

/// "Creatures you control have [the first ability granted]."
static GRANT: LayerSpec = LayerSpec {
    affected: CREATURES_YOU_CONTROL,
    condition: None,
    modifications: &[Modification::grant(0)],
};
static GAIN: Effect = gain_life(Players::You, 1);

/// "Whenever this creature becomes the target of a spell or ability, you gain 1 life."
const TARGETED: Ability =
    Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&GAIN);

/// "Creatures you control have '... This ability triggers only twice each turn.'"
static TWICE: CardDef = card(
    "Test Twice Each Turn",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&GRANT)])
        .grants(&[TARGETED.triggers_twice_each_turn()])],
);
/// "Creatures you control have '... This ability triggers only once each turn.'"
static ONCE: CardDef = card(
    "Test Granted Once Each Turn",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&GRANT)])
        .grants(&[TARGETED.triggers_once_each_turn()])],
);
/// "{0}: You gain 1 life. Activate no more than twice each turn."
static OUTLET: CardDef = card(
    "Test Twice Outlet",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&GAIN)
            .activate_twice_each_turn()])],
);
static CREATURE: CardDef = card(
    "Test Twice Creature",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);
/// "Target creature's controller loses no life."
static AIM: CardDef = card(
    "Test Twice Aim",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&gain_life(Players::You, 0))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &TWICE, &ONCE, &OUTLET, &CREATURE, &AIM]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, TWICE.name),
    (1, ONCE.name),
    (2, OUTLET.name),
    (2, CREATURE.name),
    (9, AIM.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Targets `creature` with a spell of mine, lets everything resolve, and returns how much life
/// I gained: how many times abilities triggered.
fn aim(g: &mut Game, creature: Slot) -> i32 {
    let before = g.s.player(g.me).life();
    let spell = g.give(g.me, AIM.name, Zone::Hand);
    g.s.board().set_priority(g.me);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(creature);
    }
    for _ in 0..64 {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            return i32::from(g.s.player(g.me).life()) - i32::from(before);
        }
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            let pass = index_of(&d, Opt::Pass).expect("a pass");
            g.choose(pass);
        } else {
            g.choose(crate::facade::Choice::at(0));
        }
    }
    panic!("the stack never emptied");
}

fn aims(g: &mut Game, creature: Slot) -> [i32; 4] {
    std::array::from_fn(|_| aim(g, creature))
}

#[test]
fn it_triggers_twice_and_again_next_turn() {
    let mut g = game();
    g.give(g.me, TWICE.name, Zone::Battlefield);
    let creature = g.give(g.me, CREATURE.name, Zone::Battlefield);
    assert_eq!(aims(&mut g, creature), [1, 1, 0, 0]);
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.them);
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert_eq!(aims(&mut g, creature), [1, 1, 0, 0]);
}

#[test]
fn each_permanent_that_grants_it_grants_two_more() {
    let mut g = game();
    g.give(g.me, TWICE.name, Zone::Battlefield);
    g.give(g.me, TWICE.name, Zone::Battlefield);
    let creature = g.give(g.me, CREATURE.name, Zone::Battlefield);
    assert_eq!(aims(&mut g, creature), [2, 2, 0, 0]);
}

/// Both cards grant their first ability, and each has the limit it says.
#[test]
fn an_ability_another_card_grants_has_its_own_limit() {
    let mut g = game();
    g.give(g.me, TWICE.name, Zone::Battlefield);
    g.give(g.me, ONCE.name, Zone::Battlefield);
    let creature = g.give(g.me, CREATURE.name, Zone::Battlefield);
    assert_eq!(aims(&mut g, creature), [2, 1, 0, 0]);
}

/// Each of two permanents counts its own activations, one still on the stack included, and the
/// count starts again on each player's turn.
#[test]
fn an_activated_ability_is_offered_twice_each_turn() {
    let mut g = game();
    let outlets: [Slot; 2] = std::array::from_fn(|_| g.give(g.me, OUTLET.name, Zone::Battlefield));
    let [first, second] = outlets.map(|slot| Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    g.pick(first);
    g.pick(first);
    assert!(index_of(&g.current(), first).is_none());
    assert!(index_of(&g.current(), second).is_some());
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.them);
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    g.pick(first);
    assert!(index_of(&g.current(), first).is_some());
}
