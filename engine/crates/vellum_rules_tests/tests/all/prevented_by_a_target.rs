//! Shields about one target with something that follows for the damage they prevent ([CR 615.5]):
//! life for the damage a target creature or spell would deal, and counters on a target creature for
//! the damage it would be dealt. Also combat damage to a player that is dealt to a target instead.
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::effect::build::{
    counters_for_prevented, deal_damage_to, deal_damage_to_any_target, gain_prevented_life,
    prevent_damage, prevent_damage_by_target_then, prevent_next_to_target_then, target,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, CardDef, Cost, CostPart, DamageMatch, Duration, Effect, Face, Filter, ManaCost,
    Players, PreventSide, Prevention, Recipients, Replacement, Rewrite, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use super::shield_counters::settle;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{CounterKind, Zone, ZoneKey};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

const GAINS: Ability =
    Ability::replacing(&Replacement::IF_PREVENTED).effect(&gain_prevented_life());

/// "The next time target creature would deal damage this turn, prevent that damage. You gain life
/// equal to the damage prevented this way."
static CALM: CardDef = card(
    "Test Calm",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_damage_by_target_then(Prevention::NextTime, 1)),
        GAINS,
    ])],
);
/// The same, with no life gained.
static DAZE: CardDef = card(
    "Test Daze",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::NextTime,
            None,
            PreventSide::By,
            false,
        ))])],
);
/// "Prevent all damage target spell would deal this turn. You gain life equal to the damage
/// prevented this way."
static HUSH: CardDef = card(
    "Test Hush",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&prevent_damage_by_target_then(Prevention::All, 1)),
        GAINS,
    ])],
);
/// "Prevent the next 3 damage that would be dealt to target creature this turn. For each 1 damage
/// prevented this way, put a +1/+1 counter on that creature."
static TRIAL: CardDef = card(
    "Test Trial",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_next_to_target_then(3, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED)
            .effect(&counters_for_prevented(CounterKind::PlusOne)),
    ])],
);
static COMBAT_DAMAGE_TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Players(Players::You)),
    combat: Some(true),
};
/// "All combat damage that would be dealt to you this turn is dealt to target creature instead."
static TURNED: CardDef = card(
    "Test Turned",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &COMBAT_DAMAGE_TO_YOU,
            rewrite: Rewrite::DealtTo(target()),
            duration: Duration::EndOfTurn,
        })])],
);
/// "{0}: This creature deals 2 damage to each player." "Sacrifice this creature: It deals 2 damage
/// to any target."
static BURNER: CardDef = card(
    "Test Burner",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&deal_damage_to(Players::EachPlayer, 2)),
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
                .target(&TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(2)),
        ])],
);
static JOLT: CardDef = card(
    "Test Jolt",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])],
);
static BLAST: CardDef = card(
    "Test Blast",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(6))])],
);
static CARDS: CardTable = CardTable::new(&[
    &LAND, &CALM, &DAZE, &HUSH, &TRIAL, &TURNED, &BURNER, &JOLT, &BLAST,
]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (2, CALM.name),
    (2, DAZE.name),
    (2, HUSH.name),
    (2, TRIAL.name),
    (2, TURNED.name),
    (3, BURNER.name),
    (3, JOLT.name),
    (1, BLAST.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Chooses `at` as the target, unless it was the only one and so nothing is asked.
fn aim(g: &mut Game, at: Opt) {
    let asked = g.current();
    if asked.kind == DecisionKind::Target {
        match at {
            Opt::Object(slot) if index_of(&asked, at).is_none() => g.pick_object(slot),
            offered => g.pick(offered),
        }
    }
}

/// Casts my spell of that name at `at`, and leaves it on the stack.
fn start(g: &mut Game, name: &str, at: Opt) -> Slot {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    aim(g, at);
    spell
}

fn resolve(g: &mut Game, name: &str, at: Opt) {
    start(g, name, at);
    g.pass_both();
    settle(g);
}

fn burn(g: &mut Game, burner: Slot) {
    g.pick(Opt::Activate {
        slot: burner,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    settle(g);
}

fn burner(g: &mut Game) -> Slot {
    let slot = g.give(g.me, BURNER.name, Zone::Battlefield);
    settle(g);
    slot
}

fn in_graveyard(g: &Game, name: &str) -> Slot {
    crate::fixture_slots(g.s.zone(ZoneKey::Of(g.me, Zone::Graveyard)))
        .find(|&slot| g.s.definition_name(&g.t, slot) == name)
        .expect("a card in my graveyard")
}

fn lives(g: &mut Game) -> (i64, i64) {
    g.current();
    let life = |p| i64::from(g.s.player(p).life());
    (life(g.me), life(g.them))
}

/// What one source deals to several recipients at one time is one instance of damage (see
/// [CR 615.8]), and the life is gained for all of it.
///
/// [CR 615.8]: https://yawgatog.com/resources/magic-rules/#R6158
#[test]
fn the_next_damage_a_creature_deals_is_prevented_for_every_recipient() {
    let mut g = game();
    let burner = burner(&mut g);
    resolve(&mut g, CALM.name, Opt::Object(burner));
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (24, 20), "4 damage prevented, and 4 gained");
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (22, 18), "the shield is used up");
}

#[test]
fn a_shield_with_nothing_that_follows_covers_every_recipient_too() {
    let mut g = game();
    let burner = burner(&mut g);
    resolve(&mut g, DAZE.name, Opt::Object(burner));
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (20, 20));
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (18, 18));
}

/// Each of two shields prevents one time that the creature deals damage.
#[test]
fn two_shields_about_one_creature_prevent_two_times() {
    let mut g = game();
    let burner = burner(&mut g);
    resolve(&mut g, CALM.name, Opt::Object(burner));
    resolve(&mut g, CALM.name, Opt::Object(burner));
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (24, 20));
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (28, 20));
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (26, 18));
}

/// One instance of damage uses up one shield, though each player it would be dealt to could choose
/// another.
#[test]
fn one_time_uses_up_one_of_two_different_shields() {
    let mut g = game();
    let burner = burner(&mut g);
    resolve(&mut g, CALM.name, Opt::Object(burner));
    resolve(&mut g, DAZE.name, Opt::Object(burner));
    let calm = in_graveyard(&g, CALM.name);
    g.pick(Opt::Activate {
        slot: burner,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    g.pick(Opt::Object(calm));
    assert_eq!(lives(&mut g), (24, 20), "the first choice covers both");
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (24, 20), "the other shield was left");
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (22, 18));
}

/// A creature sacrificed to deal damage is still the source of it (see CR 608.2h).
#[test]
fn a_creature_sacrificed_to_deal_its_damage_is_still_the_target() {
    let mut g = game();
    let burner = burner(&mut g);
    resolve(&mut g, CALM.name, Opt::Object(burner));
    let them = Opt::Player(g.them);
    g.pick(Opt::Activate {
        slot: burner,
        ability: ObjectAbility::own(1),
    });
    aim(&mut g, them);
    g.pass_both();
    assert_eq!(lives(&mut g), (22, 20));
}

#[test]
fn a_target_spells_damage_is_prevented_and_no_other() {
    let mut g = game();
    let them = Opt::Player(g.them);
    let jolt = start(&mut g, JOLT.name, them);
    resolve(&mut g, HUSH.name, Opt::Object(jolt));
    g.pass_both();
    assert_eq!(lives(&mut g), (22, 20));
    resolve(&mut g, JOLT.name, them);
    assert_eq!(lives(&mut g), (22, 18), "another spell");
}

/// A permanent spell is still the source once it is a permanent ([CR 400.7c]).
///
/// [CR 400.7c]: https://yawgatog.com/resources/magic-rules/#R4007c
#[test]
fn a_creature_spells_damage_is_prevented_once_it_is_a_creature() {
    let mut g = game();
    let burner = g.give(g.me, BURNER.name, Zone::Hand);
    g.pick(cast(burner));
    resolve(&mut g, HUSH.name, Opt::Object(burner));
    g.pass_both();
    settle(&mut g);
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (24, 20));
    burn(&mut g, burner);
    assert_eq!(lives(&mut g), (28, 20), "all of it, all turn");
}

/// The ruling: "If a 1/1 creature would be dealt 6 damage, 3 damage is prevented and three +1/+1
/// counters are put on the creature. The creature ends up as a 4/4 creature with 3 damage marked on
/// it."
#[test]
fn counters_for_prevented_damage_save_the_creature_from_the_rest() {
    let mut g = game();
    let burner = burner(&mut g);
    resolve(&mut g, TRIAL.name, Opt::Object(burner));
    resolve(&mut g, BLAST.name, Opt::Object(burner));
    g.current();
    assert_eq!(g.s.object(burner).zone(), Zone::Battlefield);
    assert_eq!(g.s.counters_of(burner, CounterKind::PlusOne), 3);
    assert_eq!(g.s.object(burner).damage(), 3);
}

#[test]
fn counters_are_put_each_time_until_the_amount_is_used_up() {
    let mut g = game();
    let burner = burner(&mut g);
    resolve(&mut g, TRIAL.name, Opt::Object(burner));
    for (counters, damage) in [(2, 0), (3, 1), (3, 3)] {
        resolve(&mut g, JOLT.name, Opt::Object(burner));
        g.current();
        assert_eq!(g.s.counters_of(burner, CounterKind::PlusOne), counters);
        assert_eq!(g.s.object(burner).damage(), damage);
    }
}

/// Deals 1 damage from `source` to me.
fn hit_me(g: &mut Game, source: Slot, combat: bool) {
    let source = g.s.object_ref(source);
    let to = Recipient::Player(g.me);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, 1, combat).unwrap();
}

/// Only combat damage to me is dealt to the target, and to nothing else once the target has left
/// (see CR 614.9).
#[test]
fn combat_damage_to_you_is_dealt_to_the_target_while_it_is_there() {
    let mut g = game();
    let shield = burner(&mut g);
    resolve(&mut g, TRIAL.name, Opt::Object(shield));
    // Two alike would be offered as one.
    let source = burner(&mut g);
    resolve(&mut g, TURNED.name, Opt::Object(shield));
    hit_me(&mut g, source, true);
    assert_eq!(g.s.counters_of(shield, CounterKind::PlusOne), 1);
    assert_eq!(lives(&mut g), (20, 20));
    hit_me(&mut g, source, false);
    assert_eq!(lives(&mut g), (19, 20), "not combat damage");
    let them = Opt::Player(g.them);
    g.pick(Opt::Activate {
        slot: shield,
        ability: ObjectAbility::own(1),
    });
    aim(&mut g, them);
    g.pass_both();
    settle(&mut g);
    hit_me(&mut g, source, true);
    assert_eq!(lives(&mut g), (18, 18), "the target has left");
}
