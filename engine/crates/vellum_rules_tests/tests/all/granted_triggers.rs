//! Triggered abilities that an Aura grants to the creature it enchants (CR 113.2c), for the
//! events matched as they happen: becoming tapped and untapped, gaining and losing life,
//! counters being put, damage being dealt, and the permanent's own sacrifice, which looks back
//! (CR 603.10a). A grant whose event the engine reads only of a face's own abilities is
//! refused when the game's table is built.
//!
//! Each Aura's granted ability gives its controller's opponent a way to see it trigger: the
//! creature gets +1/+1 counters, or the opponent loses life, so the counts below say how many
//! times it triggered and for how much.

use vellum_card::effect::build::add_counters;
use vellum_card::{
    Ability, Amount, CardDef, CounterKind, Effect, Face, Keywords, LayerSpec, Modification,
    Objects, Players, Subject, Trigger, TriggerEvent, Types,
};
use vellum_kernel::event::Recipient;
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, Profile, TurnStep};

/// "Enchanted creature has '[trigger], [effect].'" An Aura of the test pool, which the tests
/// attach by hand.
macro_rules! aura {
    ($name:expr, $trigger:expr, $effect:expr $(,)?) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::ENCHANTMENT,
                abilities: &[Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::grant(0)],
                })],
                grants: &[Ability::triggered(&$trigger).effect(&$effect)],
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

/// "Put that many +1/+1 counters on this creature."
const THAT_MANY: Effect = Effect::AddCounters {
    objects: Objects::This,
    kind: CounterKind::PlusOne,
    count: Amount::Carried,
};
/// "Each opponent loses 1 life."
const DRAIN: Effect = Effect::LoseLife {
    player: Players::EachOpponent,
    amount: Amount::Fixed(1),
};

/// "Whenever you gain life, put that many +1/+1 counters on this creature."
static BOND: CardDef = aura!("Test Bond", Trigger::YOU_GAIN_LIFE, THAT_MANY,);
/// "Whenever this creature becomes tapped, each opponent loses 1 life."
static TAPPING: CardDef = aura!("Test Tapping", Trigger::BECOMES_TAPPED, DRAIN);
/// "Whenever this creature becomes untapped, each opponent loses 1 life."
static UNTAPPING: CardDef = aura!("Test Untapping", Trigger::BECOMES_UNTAPPED, DRAIN);
/// "Whenever you lose life, put a +1/+1 counter on this creature."
static BLEEDING: CardDef = aura!(
    "Test Bleeding",
    Trigger::loses_life(Players::You),
    add_counters(Objects::This, CounterKind::PlusOne, 1),
);
/// "Whenever this creature is dealt damage, put that many +1/+1 counters on this creature."
static HURT: CardDef = aura!("Test Hurt", Trigger::IS_DEALT_DAMAGE, THAT_MANY,);
/// "Whenever one or more +1/+1 counters are put on this creature, each opponent loses 1 life."
static BRAND: CardDef = aura!(
    "Test Brand",
    Trigger::counters_put(Some(CounterKind::PlusOne), Subject::This).batched(),
    DRAIN,
);
/// "When you sacrifice this creature, each opponent loses 1 life."
static OFFERING: CardDef = aura!(
    "Test Offering",
    Trigger::sacrifices(Players::You, Subject::This),
    DRAIN,
);
/// "When the last time counter is removed from this creature, each opponent loses 1 life."
static COUNTDOWN: CardDef = aura!(
    "Test Countdown",
    Trigger::last_counter_removed(CounterKind::Time),
    DRAIN,
);
static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(9),
        keywords: Keywords::NONE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A creature with its own "When you sacrifice this creature, each opponent loses 1 life.",
/// matched by the same look-back as the granted one.
static MARTYR: CardDef = vellum_card::definition::card(
    "Test Martyr",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(
            &const { Trigger::sacrifices(Players::You, Subject::This) },
        )
        .effect(&DRAIN)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &BOND, &TAPPING, &UNTAPPING, &BLEEDING, &HURT, &BRAND, &OFFERING, &MARTYR,
    &COUNTDOWN,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (3, BEAR.name),
    (2, BOND.name),
    (1, TAPPING.name),
    (1, UNTAPPING.name),
    (1, BLEEDING.name),
    (1, HURT.name),
    (1, BRAND.name),
    (1, OFFERING.name),
    (1, MARTYR.name),
    (2, COUNTDOWN.name),
];

/// A game in the starting player's first main phase. Each player has a land in hand, so
/// priority in a main phase is a decision (passing never plays it) and the game stops there.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, LAND.name, Zone::Hand);
    }
    g
}

/// A creature of `player`'s on the battlefield.
fn creature(g: &mut Game, player: Seat) -> Slot {
    g.give(player, BEAR.name, Zone::Battlefield)
}

/// The Aura `name` of `player`'s on the battlefield, attached to `to`.
fn enchant(g: &mut Game, player: Seat, name: &str, to: Slot) -> Slot {
    let aura = g.give(player, name, Zone::Battlefield);
    g.s.board().attach(aura, to);
    aura
}

fn counters(g: &Game, slot: Slot) -> u64 {
    u64::from(g.s.counters_of(slot, CounterKind::PlusOne))
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

/// Runs `body` as the rules do between two decisions, with the layers applied first, so the
/// table of grants says what each permanent has.
fn act(g: &mut Game, body: impl FnOnce(&mut crate::facade::game::Game<'_>)) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    body(&mut game);
}

/// Puts every waiting trigger on the stack and resolves the stack, from the active player's
/// main phase. With nothing waiting, the game stays where it is.
fn resolve(g: &mut Game) {
    loop {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            return;
        }
        let d = g.decide();
        assert!(
            matches!(d.kind, DecisionKind::Priority | DecisionKind::TriggerOrder),
            "{d:?}"
        );
        g.choose(crate::facade::Choice(0));
    }
}

fn gain(g: &mut Game, player: Seat, amount: i16) {
    act(g, |game| {
        crate::facade::game::life::gain(game, player, amount).unwrap();
    });
}

fn tap(g: &mut Game, slot: Slot) {
    act(g, |game| {
        let it = game.state().object_ref(slot);
        let permanent = game.state().permanent(it).unwrap();
        crate::facade::actions::tap::tap(game, permanent).unwrap();
    });
}

/// "Whenever you gain life" granted to a creature triggers for its controller's gain, and
/// "that many" reads the event's amount (CR 119.9: "these abilities won't trigger" only for a
/// gain of 0); the creature next to it, which has no grant, gets nothing.
#[test]
fn a_granted_life_gain_trigger_reads_the_amount_gained() {
    let mut g = game();
    let me = g.me;
    let enchanted = creature(&mut g, me);
    let other = creature(&mut g, me);
    enchant(&mut g, me, BOND.name, enchanted);
    gain(&mut g, me, 3);
    resolve(&mut g);
    assert_eq!(counters(&g, enchanted), 3);
    assert_eq!(counters(&g, other), 0, "only the enchanted creature has it");
}

/// "You" is the controller of the creature with the ability, so an opponent's gain does not
/// trigger it.
#[test]
fn a_granted_life_gain_trigger_ignores_an_opponents_gain() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let enchanted = creature(&mut g, me);
    enchant(&mut g, me, BOND.name, enchanted);
    gain(&mut g, them, 4);
    resolve(&mut g);
    assert_eq!(counters(&g, enchanted), 0);
}

/// Two creatures with the granted ability are two abilities, so one gain triggers both.
#[test]
fn a_granted_life_gain_trigger_on_two_creatures_triggers_twice() {
    let mut g = game();
    let me = g.me;
    let first = creature(&mut g, me);
    let second = creature(&mut g, me);
    enchant(&mut g, me, BOND.name, first);
    enchant(&mut g, me, BOND.name, second);
    gain(&mut g, me, 2);
    resolve(&mut g);
    assert_eq!((counters(&g, first), counters(&g, second)), (2, 2));
}

/// The grant lasts only while the Aura is on the battlefield (CR 613.1f applies the effect
/// that adds the ability, and it ends with its source), so once the Aura has left, a gain
/// triggers nothing.
#[test]
fn a_granted_trigger_ends_when_the_aura_leaves() {
    let mut g = game();
    let me = g.me;
    let enchanted = creature(&mut g, me);
    let aura = enchant(&mut g, me, BOND.name, enchanted);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        aura,
        Zone::Hand,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    gain(&mut g, me, 3);
    resolve(&mut g);
    assert_eq!(counters(&g, enchanted), 0);
}

/// A granted "whenever this creature becomes tapped" triggers when it is tapped, and only for
/// the creature that has it.
#[test]
fn a_granted_tapped_trigger_is_of_its_own_creature() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let enchanted = creature(&mut g, me);
    let other = creature(&mut g, me);
    enchant(&mut g, me, TAPPING.name, enchanted);
    tap(&mut g, other);
    resolve(&mut g);
    assert_eq!(life(&g, them), 20, "another creature's tap");
    tap(&mut g, enchanted);
    resolve(&mut g);
    assert_eq!(life(&g, them), 19);
}

/// Attacking taps the attacker (CR 508.1f), so a granted "becomes tapped" triggers as it
/// attacks.
#[test]
fn a_granted_tapped_trigger_triggers_on_attack() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let enchanted = creature(&mut g, me);
    enchant(&mut g, me, TAPPING.name, enchanted);
    g.at(me, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Attacker => break,
            _ => g.choose(crate::facade::Choice(0)),
        }
    }
    g.pick(Opt::Attack {
        slot: enchanted,
        band: None,
    });
    assert!(g.s.object(enchanted).is_tapped());
    while life(&g, them) == 20 && g.s.turn().step() != TurnStep::CombatDamage {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(life(&g, them), 20 - 1, "the trigger, before any damage");
}

/// A granted "becomes untapped" triggers as the creature untaps.
#[test]
fn a_granted_untapped_trigger_triggers_on_untap() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let enchanted = creature(&mut g, me);
    enchant(&mut g, me, UNTAPPING.name, enchanted);
    g.s.board().set_tapped(enchanted, true);
    act(&mut g, |game| {
        let it = game.state().object_ref(enchanted);
        let permanent = game.state().permanent(it).unwrap();
        crate::facade::actions::tap::untap(game, permanent).unwrap();
    });
    resolve(&mut g);
    assert_eq!(life(&g, them), 19);
}

/// A granted "whenever you lose life" triggers for its controller's loss.
#[test]
fn a_granted_life_loss_trigger_triggers_on_its_controllers_loss() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let enchanted = creature(&mut g, me);
    enchant(&mut g, me, BLEEDING.name, enchanted);
    act(&mut g, |game| {
        crate::facade::game::life::lose(game, them, 2).unwrap();
    });
    resolve(&mut g);
    assert_eq!(counters(&g, enchanted), 0, "an opponent's loss");
    act(&mut g, |game| {
        crate::facade::game::life::lose(game, me, 2).unwrap();
    });
    resolve(&mut g);
    assert_eq!(counters(&g, enchanted), 1);
}

/// A granted "is dealt damage" reads the damage dealt as its amount.
#[test]
fn a_granted_dealt_damage_trigger_reads_the_damage() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let enchanted = creature(&mut g, me);
    let source = creature(&mut g, them);
    enchant(&mut g, me, HURT.name, enchanted);
    act(&mut g, |game| {
        let from = game.state().object_ref(source);
        let to = Recipient::Permanent(game.state().object_ref(enchanted));
        crate::facade::combat::damage::deal(game, from, to, 2, false).unwrap();
    });
    resolve(&mut g);
    assert_eq!(counters(&g, enchanted), 2);
}

/// A granted "counters are put on this creature" triggers when another granted ability puts
/// them: a gain of 3 puts three counters at once, one event.
#[test]
fn a_granted_counters_trigger_triggers_once_for_the_counters_put_together() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let enchanted = creature(&mut g, me);
    enchant(&mut g, me, BOND.name, enchanted);
    enchant(&mut g, me, BRAND.name, enchanted);
    gain(&mut g, me, 3);
    resolve(&mut g);
    assert_eq!(counters(&g, enchanted), 3);
    assert_eq!(life(&g, them), 19);
}

/// A granted "when you sacrifice this creature" looks back at the creature as it was before
/// it left (CR 603.10a), while it still had the grant, so it triggers as the creature is
/// sacrificed (below), and not when the creature is destroyed.
#[test]
fn a_granted_sacrifice_trigger_ignores_destruction() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let destroyed = creature(&mut g, me);
    enchant(&mut g, me, OFFERING.name, destroyed);
    act(&mut g, |game| {
        let it = game.state().object_ref(destroyed);
        let permanent = game.state().permanent(it).unwrap();
        crate::facade::actions::destroy::destroy(game, permanent).unwrap();
    });
    resolve(&mut g);
    assert_eq!(life(&g, them), 20, "destroyed, not sacrificed");
}

#[test]
fn a_granted_sacrifice_trigger_triggers_as_it_is_sacrificed() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = creature(&mut g, me);
    enchant(&mut g, me, OFFERING.name, bear);
    act(&mut g, |game| {
        let it = game.state().object_ref(bear);
        let permanent = game.state().permanent(it).unwrap();
        crate::facade::actions::sacrifice::sacrifice(game, permanent).unwrap();
    });
    resolve(&mut g);
    assert_eq!(life(&g, them), 19);
}

/// Removes one time counter from the permanent in `slot`, as the event of it.
fn remove_time_counter(g: &mut Game, slot: Slot) {
    act(g, |_| {});
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let e = g.s.remove_counters(object, CounterKind::Time, 1, false);
    crate::facade::replacement::event::settle(&mut g.s, &g.t, &mut g.x.events, e).unwrap();
}

/// A granted "when the last time counter is removed from this creature", as vanishing without a
/// number has (see CR 702.63b), triggers for the last counter of the creature it was granted to,
/// once for each grant, and not for an earlier counter or another creature's.
#[test]
fn a_granted_last_counter_trigger_triggers_once_for_each_grant() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let (enchanted, other) = (creature(&mut g, me), creature(&mut g, me));
    enchant(&mut g, me, COUNTDOWN.name, enchanted);
    enchant(&mut g, me, COUNTDOWN.name, enchanted);
    g.s.board()
        .set_counters(enchanted, CounterKind::Time, 2)
        .unwrap();
    g.s.board()
        .set_counters(other, CounterKind::Time, 1)
        .unwrap();
    remove_time_counter(&mut g, enchanted);
    remove_time_counter(&mut g, other);
    resolve(&mut g);
    assert_eq!(life(&g, them), 20);
    remove_time_counter(&mut g, enchanted);
    resolve(&mut g);
    assert_eq!(life(&g, them), 18);
}

/// The engine only matches chapter, exploit, and "whenever you sacrifice one or more creatures"
/// triggers from a face's own abilities. The table refuses grants of those triggers.
#[test]
fn a_table_refuses_a_grant_the_engine_cannot_match() {
    macro_rules! refused {
        ($($name:literal: $trigger:expr),* $(,)?) => {$({
            static AURA: CardDef = aura!($name, $trigger, DRAIN);
            static TABLE: CardTable = CardTable::new(&[&LAND, &BEAR, &AURA]);
            let deck: &Decklist = &[(20, LAND.name), (1, BEAR.name), (1, $name)];
            assert_eq!(
                GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).err(),
                Some(crate::facade::table::TableError::Granted { card: $name }),
                $name
            );
        })*};
    }
    refused!(
        "Test Chapter": Trigger::of(TriggerEvent::Chapter { first: 1, last: 1 }, Subject::This),
        "Test Exploit": Trigger::of(TriggerEvent::Exploits, Subject::This),
        "Test Sacrifice Batch": Trigger::sacrifices(
            Players::You,
            Subject::A(vellum_card::Filter::Types(Types::CREATURE)),
        ).batched(),
    );
}

/// A creature's own "when you sacrifice this creature" triggers as it is sacrificed, and not
/// as it is destroyed.
#[test]
fn a_printed_sacrifice_trigger_of_this_creature_triggers() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let martyr = g.give(me, MARTYR.name, Zone::Battlefield);
    act(&mut g, |game| {
        let it = game.state().object_ref(martyr);
        let permanent = game.state().permanent(it).unwrap();
        crate::facade::actions::sacrifice::sacrifice(game, permanent).unwrap();
    });
    resolve(&mut g);
    assert_eq!(life(&g, them), 19);
}
