//! Abilities that trigger as a permanent becomes renowned ([CR 702.112b]): each permanent that was
//! not renowned and now is makes them trigger once, for whoever controls it then.
//!
//! [CR 702.112b]: https://yawgatog.com/resources/magic-rules/#R702112b

use vellum_card::prelude::*;
use vellum_card::{DesignationEffect, KeywordEffect, Subject, TriggerEvent};
use vellum_kernel::memos::ObjectMarks;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{Reason, move_one};
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "{0}: This creature becomes renowned. When this creature becomes renowned, you gain 1 life." It
/// gets no counter, as when an effect stops the counter that renown would put on it.
static SQUIRE: CardDef = card(
    "Test Squire",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::Keyword(&KeywordEffect::Designation(
                DesignationEffect::BecomeRenowned(Objects::This),
            ))),
            Ability::triggered(&Trigger::BECOMES_RENOWNED).effect(&gain_life(you(), 1)),
        ])],
);

/// "Whenever a creature you control becomes renowned, you gain 10 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::BecomesRenowned,
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&gain_life(you(), 10))])],
);

/// "Each creature becomes renowned."
static KNIGHTING: CardDef = card(
    "Test Knighting",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::Designation(
                DesignationEffect::BecomeRenowned(permanents(Filter::Types(Types::CREATURE))),
            ))),
        ])],
);

/// "Gain control of all creatures your opponents control until end of turn."
static SEIZE: CardDef = card(
    "Test Seize",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::Control],
            Duration::EndOfTurn,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SQUIRE, &WATCHER, &KNIGHTING, &SEIZE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, SQUIRE.name),
    (3, WATCHER.name),
    (1, KNIGHTING.name),
    (1, SEIZE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn activate(game: &mut Game, squire: Slot) {
    game.pick(Opt::Activate {
        slot: squire,
        ability: ObjectAbility::own(0),
    });
}

/// Resolves everything on the stack and everything it triggers, in any order.
fn settle(game: &mut Game) {
    for _ in 0..40 {
        let decision = game.current();
        if game.s.stack().is_empty() && game.s.triggers().is_empty() {
            return;
        }
        assert!(!decision.is_empty(), "the stack waits for a decision");
        game.choose(crate::facade::Choice(0));
    }
    panic!("the stack does not empty");
}

fn becomes_renowned(game: &mut Game, squire: Slot) {
    activate(game, squire);
    settle(game);
}

fn life(game: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(game.s.player(player).life())
}

fn renowned(game: &Game, slot: Slot) -> bool {
    game.s.marks(slot).contains(ObjectMarks::RENOWNED)
}

/// The creature's own ability and those of two watchers each trigger once, though no counter was
/// put on it. Becoming renowned again changes nothing, so nothing triggers (CR 603.2e).
#[test]
fn becoming_renowned_triggers_each_ability_once_and_never_again() {
    let mut game = game();
    let (me, them) = (game.me, game.them);
    let squire = game.give(me, SQUIRE.name, Zone::Battlefield);
    game.give(me, WATCHER.name, Zone::Battlefield);
    game.give(me, WATCHER.name, Zone::Battlefield);
    game.give(them, WATCHER.name, Zone::Battlefield);
    let (mine, theirs) = (life(&game, me), life(&game, them));

    becomes_renowned(&mut game, squire);

    assert!(renowned(&game, squire));
    assert_eq!(game.s.counters_of(squire, CounterKind::PlusOne), 0);
    assert_eq!(life(&game, me), mine + 21);
    assert_eq!(
        life(&game, them),
        theirs,
        "only its controller's watchers hear it"
    );

    becomes_renowned(&mut game, squire);
    assert_eq!(life(&game, me), mine + 21);
}

/// Creatures that become renowned together are each an occurrence of the event (CR 603.2c), and
/// one that was renowned already is not among them.
#[test]
fn only_the_creatures_that_change_trigger_abilities() {
    let mut game = game();
    let me = game.me;
    let first = game.give(me, SQUIRE.name, Zone::Battlefield);
    becomes_renowned(&mut game, first);
    game.give(me, SQUIRE.name, Zone::Battlefield);
    game.give(me, SQUIRE.name, Zone::Battlefield);
    game.give(me, WATCHER.name, Zone::Battlefield);
    let knighting = game.give(me, KNIGHTING.name, Zone::Hand);
    let before = life(&game, me);

    game.pick(cast(knighting));
    settle(&mut game);

    assert_eq!(life(&game, me), before + 22);
}

/// The player who took the creature controls its ability, and their watcher hears it.
#[test]
fn a_taken_creature_becomes_renowned_for_the_player_who_took_it() {
    let mut game = game();
    let (me, them) = (game.me, game.them);
    let squire = game.give(them, SQUIRE.name, Zone::Battlefield);
    game.give(me, WATCHER.name, Zone::Battlefield);
    game.give(them, WATCHER.name, Zone::Battlefield);
    let seize = game.give(me, SEIZE.name, Zone::Hand);
    let (mine, theirs) = (life(&game, me), life(&game, them));

    game.pick(cast(seize));
    settle(&mut game);
    becomes_renowned(&mut game, squire);

    assert_eq!(life(&game, me), mine + 11);
    assert_eq!(life(&game, them), theirs);
}

/// A creature that left before the instruction does not become renowned (CR 702.112b). When it is
/// back it is a new object, which becomes renowned and triggers, and leaves the status behind when
/// it leaves again.
#[test]
fn a_creature_that_left_triggers_nothing_and_a_new_object_triggers_again() {
    let mut game = game();
    let me = game.me;
    let squire = game.give(me, SQUIRE.name, Zone::Battlefield);
    let before = life(&game, me);
    let move_to = |game: &mut Game, slot, zone| {
        move_one(
            &mut game.s,
            &game.t,
            &mut game.x.events,
            slot,
            zone,
            Reason::Effect,
        )
        .unwrap();
    };

    activate(&mut game, squire);
    move_to(&mut game, squire, Zone::Exile);
    settle(&mut game);
    assert_eq!(life(&game, me), before);

    for gained in 1..=2 {
        move_to(&mut game, squire, Zone::Battlefield);
        assert!(!renowned(&game, squire));
        becomes_renowned(&mut game, squire);
        assert!(renowned(&game, squire));
        assert_eq!(life(&game, me), before + gained);
        move_to(&mut game, squire, Zone::Exile);
    }
}

/// Renowned is no copiable value (CR 702.112b): a creature that becomes a copy of a renowned one
/// is not renowned, and triggers the copied ability as it becomes so itself.
#[test]
fn a_copy_of_a_renowned_creature_becomes_renowned_itself() {
    let mut game = game();
    let me = game.me;
    let original = game.give(me, SQUIRE.name, Zone::Battlefield);
    becomes_renowned(&mut game, original);
    let copy = game.give(me, SQUIRE.name, Zone::Battlefield);
    let values = game.s.copiable(original);
    let printed = game.s.copiable(copy).record(&game.t).0;
    let permanent = game.s.permanent_at(copy).unwrap();
    game.s
        .become_copy(
            &game.t,
            printed,
            permanent,
            values,
            crate::facade::state::Duration::Indefinite,
        )
        .unwrap();
    game.current();
    assert!(!renowned(&game, copy));
    let before = life(&game, me);

    becomes_renowned(&mut game, copy);

    assert_eq!(life(&game, me), before + 1);
}
