//! "That player" under step, draw and player-attack triggers: the player the event names is the
//! active player of the step, the player who drew, or the attacking player.

use vellum_card::Malformed;
use vellum_card::prelude::{
    Ability, CardDef, Face, Players, Trigger, TurnStep, Types, card, deal_damage_to, draw,
    each_opponent, lose_life, that_player, you,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Event, Reason};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

/// Copper Tablet: "At the beginning of each player's upkeep, this artifact deals 1 damage to
/// that player."
static TABLET: CardDef = card(
    "Test Tablet",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .effect(&deal_damage_to(that_player(), 1)),
        ])],
);

/// Underworld Dreams: "Whenever an opponent draws a card, this enchantment deals 1 damage to
/// that player."
static DREAMS: CardDef = card(
    "Test Dreams",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::draws(Players::EachOpponent))
            .effect(&deal_damage_to(that_player(), 1))])],
);

/// "Whenever a player attacks, that player loses 1 life."
static TOLL: CardDef = card(
    "Test Attack Toll",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::attack(Players::EachPlayer))
            .effect(&lose_life(that_player(), 1))])],
);

/// "Each opponent draws three cards."
static OPPONENTS_DRAW: CardDef = card(
    "Test Opponents Draw Three",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&draw(each_opponent(), 3))])],
);

/// "Draw a card."
static DRAW_ONE: CardDef = card(
    "Test Draw One",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&draw(you(), 1))])],
);

/// A 2/2 creature with no abilities.
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TABLET,
    &DREAMS,
    &TOLL,
    &OPPONENTS_DRAW,
    &DRAW_ONE,
    &BEAR,
]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Tablet"),
    (1, "Test Dreams"),
    (1, "Test Attack Toll"),
    (2, "Test Opponents Draw Three"),
    (2, "Test Draw One"),
    (2, "Test Bear"),
];

/// Casts the spell in `slot` and passes until the stack is empty, its triggers resolved too.
fn resolve(g: &mut Game, slot: Slot) {
    g.pick(cast(slot));
    while {
        g.current();
        !g.s.stack().is_empty()
    } {
        g.pass_both();
    }
}

/// Passes priority until it is `active`'s precombat main phase of the next turn.
fn next_main(g: &mut Game, active: Seat) {
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn || g.s.turn().step() != TurnStep::PrecombatMain {
        assert_eq!(g.decide().kind, DecisionKind::Priority);
        g.choose(Choice(0));
    }
    assert_eq!(g.s.turn().active(), active);
}

#[test]
fn an_upkeep_trigger_damages_the_active_player_including_its_controller() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Tablet", Zone::Battlefield);

    next_main(&mut g, them);
    assert_eq!(g.s.player(them).life(), 19);
    assert_eq!(g.s.player(me).life(), 20);

    next_main(&mut g, me);
    assert_eq!(g.s.player(them).life(), 19);
    assert_eq!(g.s.player(me).life(), 19);
}

#[test]
fn a_draw_trigger_fires_once_per_card_and_names_the_drawer() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Dreams", Zone::Battlefield);

    // See CR 121.2: "Cards may only be drawn one at a time."
    let spell = g.give(me, "Test Opponents Draw Three", Zone::Hand);
    resolve(&mut g, spell);
    assert_eq!(g.s.player(them).life(), 17);
    assert_eq!(g.s.player(me).life(), 20);

    // Its controller's own draw does not trigger it.
    let spell = g.give(me, "Test Draw One", Zone::Hand);
    resolve(&mut g, spell);
    assert_eq!(g.s.player(me).life(), 20);
    assert_eq!(g.s.player(them).life(), 17);
}

/// The ruling: "If a spell or ability causes you to put cards into your hand without
/// specifically using the word 'draw,' it's not a card drawn."
#[test]
fn a_card_put_into_a_hand_without_drawing_does_not_trigger() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Dreams", Zone::Battlefield);
    let card = g.give(them, "Test Bear", Zone::Graveyard);
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(card),
        Zone::Hand,
        Reason::Return,
        Entry::default(),
    )
    .unwrap();
    assert!(g.s.zone(ZoneKey::Of(them, Zone::Hand)).contains(card));
    assert!(g.s.triggers().is_empty());
    assert_eq!(g.s.player(them).life(), 20);
}

#[test]
fn a_player_attacks_trigger_names_the_attacking_player() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(them, "Test Attack Toll", Zone::Battlefield);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let permanent = g.s.permanent_at(bear).unwrap();
    g.s.declare_attacker(permanent, them);
    event::settle(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Event::Attack {
            player: me,
            attackers: Bitboard::single(bear),
        },
    )
    .unwrap();
    assert_eq!(g.s.triggers().len(), 1);
    assert_eq!(g.s.triggers()[0].info.player(), me);
}

#[test]
fn that_player_is_refused_under_a_creature_attacking_or_entering() {
    static CHECKED: [(&Trigger, bool); 7] = [
        (&Trigger::step(TurnStep::Upkeep, Players::EachPlayer), true),
        (
            &Trigger::first_step(TurnStep::Draw, Players::EachOpponent),
            true,
        ),
        (&Trigger::main_phase(Players::EachPlayer), true),
        (&Trigger::draws(Players::EachOpponent), true),
        (&Trigger::attack(Players::EachOpponent), true),
        (&Trigger::ATTACKS, false),
        (&Trigger::ENTERS, false),
    ];
    for (trigger, allowed) in &CHECKED {
        let abilities: &'static [Ability] =
            Box::leak(Box::new([Ability::triggered(trigger).effect(&LOSE_ONE)]));
        let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(abilities)));
        // `card` would panic on the refused definitions, so the test builds the `CardDef`.
        let checked = CardDef {
            name: "Test That Player",
            shape: vellum_card::definition::Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check();
        let expected = if *allowed {
            Ok(())
        } else {
            Err(Malformed::ThatPlayer)
        };
        assert_eq!(checked, expected, "{:?}", trigger.event);
    }
}

static LOSE_ONE: vellum_card::Effect = lose_life(that_player(), 1);
