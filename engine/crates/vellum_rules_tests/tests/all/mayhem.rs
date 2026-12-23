//! Mayhem ([CR 702.187b]): a card its owner discarded this turn is cast from the graveyard for
//! its mayhem cost, and no other card in a graveyard is.
//!
//! [CR 702.187b]: https://yawgatog.com/resources/magic-rules/#R702187b

use vellum_card::effect::build::{discard, gain_life, mill, sequence, you};
use vellum_card::{Cost, CostPart};

use super::cast::{Game, cast, index_of};
use super::{LAND, begin};
use crate::Other as _;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, CostKeyword, Face, FaceIx, ManaCost, Players,
    Trigger, Types,
};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::state::{State, TurnStep, Zone, ZoneKey};
use crate::facade::table::Capability;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Profile, Scratch};
use vellum_kernel::format::Format;

const MAYHEM: CastingOption = CastingOption::keyed(CostKeyword::Mayhem, ManaCost::generic(1));

/// A 2/2 creature that costs {4}, with "Mayhem {1}".
static GOBLIN: CardDef = vellum_card::card(
    "Test Mayhem Goblin",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(4),
        power: Some(2),
        toughness: Some(2),
        casting: &[MAYHEM],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An instant that costs {4}, with "You gain 1 life." and "Mayhem {1}".
static BOLT: CardDef = vellum_card::card(
    "Test Mayhem Bolt",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::generic(4),
        casting: &[MAYHEM],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {0} Instant: "Discard a card, then you gain 1 life."
static OUTLET: CardDef = vellum_card::card(
    "Test Mayhem Outlet",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[
            Ability::spell().effect(&sequence(&[discard(you(), 1), gain_life(you(), 1)]))
        ])],
);

/// {0} Instant: "Mill a card."
static MILL: CardDef = vellum_card::card(
    "Test Mayhem Mill",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&mill(you(), 1))])],
);

/// An enchantment with "Discard a card: You gain 1 life." and "Whenever you discard a card, you
/// gain 1 life."
static ENGINE: CardDef = vellum_card::card(
    "Test Mayhem Engine",
    &[Face {
        types: Types::ENCHANTMENT,
        cost: ManaCost::NONE,
        abilities: &[
            Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
                .effect(&gain_life(you(), 1)),
            Ability::triggered(&Trigger::discards(Players::You)).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &GOBLIN, &BOLT, &OUTLET, &MILL, &ENGINE]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Mayhem Goblin"),
    (2, "Test Mayhem Bolt"),
    (2, "Test Mayhem Outlet"),
    (2, "Test Mayhem Mill"),
    (1, "Test Mayhem Engine"),
];

/// The cast of `slot` for its mayhem cost, the one option its face lists.
const fn for_mayhem(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Whether the player with priority is offered `slot` for its mayhem cost.
fn offered(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), for_mayhem(slot)).is_some()
}

/// A game where each player has two lands, so that a {4} spell is cast only for mayhem's {1}.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, LAND.name, Zone::Battlefield);
        g.give(player, LAND.name, Zone::Battlefield);
    }
    g
}

/// Answers each decision with its first candidate until a player has priority.
fn settle(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

/// `player`, who has priority, casts and resolves the free instant `name`.
fn cast_free(g: &mut Game, player: Seat, name: &str) {
    let slot = g.give(player, name, Zone::Hand);
    g.pick(cast(slot));
    settle(g);
    g.pass_both();
    settle(g);
}

/// A game where `me` discarded their only card in hand, `name`, to a spell this turn.
fn discarded(name: &str) -> (Game, Slot) {
    let mut g = game();
    let card = g.give(g.me, name, Zone::Hand);
    let me = g.me;
    cast_free(&mut g, me, OUTLET.name);
    assert_eq!(g.s.object(card).zone(), Zone::Graveyard);
    (g, card)
}

#[test]
fn a_card_discarded_this_turn_is_cast_for_its_mayhem_cost() {
    let (mut g, goblin) = discarded(GOBLIN.name);
    assert!(g.t.can(Capability::Mayhem));
    assert!(offered(&mut g, goblin));
    assert!(castable_from_graveyard(&g.s, &g.t, g.me).contains(goblin));
    assert!(
        index_of(&g.current(), cast(goblin)).is_none(),
        "only its mayhem cost casts it from the graveyard"
    );
    g.pick(for_mayhem(goblin));
    settle(&mut g);
    assert_eq!(g.s.object(goblin).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.object(goblin).zone(), Zone::Battlefield);
}

#[test]
fn a_card_in_hand_is_not_cast_for_its_mayhem_cost() {
    let mut g = game();
    let goblin = g.give(g.me, GOBLIN.name, Zone::Hand);
    assert!(!offered(&mut g, goblin));
}

#[test]
fn a_card_discarded_last_turn_is_not_cast() {
    let (mut g, bolt) = discarded(BOLT.name);
    assert!(offered(&mut g, bolt));
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn {
        assert_eq!(g.decide().kind, DecisionKind::Priority);
        g.choose(Choice(0));
    }
    // The same player with priority and mana: only the turn differs.
    g.main(g.me);
    assert!(!offered(&mut g, bolt));
    assert!(!castable_from_graveyard(&g.s, &g.t, g.me).contains(bolt));
    assert_eq!(g.s.memos(bolt).iter().count(), 0, "the memo ended");
}

#[test]
fn a_milled_card_is_not_cast() {
    let mut g = game();
    let bolt = g.on_top(g.me, BOLT.name);
    let spell = g.give(g.me, MILL.name, Zone::Hand);
    g.pick(cast(spell));
    settle(&mut g);
    g.pass_both();
    assert_eq!(g.s.object(bolt).zone(), Zone::Graveyard);
    assert!(!offered(&mut g, bolt));
}

/// See CR 400.7: a card that left the graveyard and came back is a new object, which nobody
/// discarded.
#[test]
fn a_discarded_card_put_back_from_exile_is_not_cast() {
    let (mut g, bolt) = discarded(BOLT.name);
    assert!(offered(&mut g, bolt));
    for zone in [Zone::Exile, Zone::Graveyard] {
        (g.s.move_object(&mut Sink::off(), bolt, zone, Place::Top)).unwrap();
    }
    assert!(!offered(&mut g, bolt));
}

/// "Timing rules still apply": mayhem lets a creature card be cast only when a creature could.
#[test]
fn a_discard_on_the_opponents_turn_gives_a_creature_card_no_flash() {
    for (name, castable) in [(GOBLIN.name, false), (BOLT.name, true)] {
        let mut g = game();
        let card = g.give(g.me, name, Zone::Hand);
        let (me, them) = (g.me, g.them);
        g.main(them);
        g.s.board().set_priority(me);
        cast_free(&mut g, me, OUTLET.name);
        g.s.board().set_priority(me);
        assert_eq!(g.s.discarded_this_turn_by(card), Some(me));
        assert_eq!(offered(&mut g, card), castable, "{name}");
    }
}

#[test]
fn a_discard_to_pay_a_cost_counts() {
    let mut g = game();
    let engine = g.give(g.me, ENGINE.name, Zone::Battlefield);
    let goblin = g.give(g.me, GOBLIN.name, Zone::Hand);
    let d = g.current();
    let activation = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == engine)
        })
        .expect("the discard ability is offered");
    g.choose(activation);
    settle(&mut g);
    assert_eq!(g.s.object(goblin).zone(), Zone::Graveyard);
    while !g.s.stack().is_empty() {
        g.pass_both();
        settle(&mut g);
    }
    assert!(offered(&mut g, goblin));
}

/// See CR 514.3a: a trigger on the discard down to the maximum hand size gives the players
/// priority during the cleanup step, when the card may be cast.
#[test]
fn a_discard_at_cleanup_counts() {
    let mut g = game();
    g.give(g.me, ENGINE.name, Zone::Battlefield);
    let bolt = g.give(g.me, BOLT.name, Zone::Hand);
    for _ in 0..7 {
        g.give(g.me, LAND.name, Zone::Hand);
    }
    g.at(g.me, TurnStep::End);
    let turn = g.s.turn().number();
    while g.current().kind == DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.turn().step(), TurnStep::Cleanup);
    g.pick_object(bolt);
    settle(&mut g);
    assert_eq!(g.s.turn().number(), turn);
    assert_eq!(g.s.turn().step(), TurnStep::Cleanup);
    assert!(offered(&mut g, bolt));
}

#[test]
fn the_spell_goes_to_the_graveyard_and_is_not_cast_again() {
    let (mut g, bolt) = discarded(BOLT.name);
    let life = g.s.player(g.me).life();
    g.pick(for_mayhem(bolt));
    settle(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
    assert_eq!(g.s.object(bolt).zone(), Zone::Graveyard);
    // A second land could pay for it again.
    assert!(!offered(&mut g, bolt));
}

/// In a game whose players share a graveyard, "you discarded this card" is asked of the player
/// who would cast it.
#[test]
fn from_a_shared_graveyard_only_the_player_who_discarded_the_card_casts_it() {
    for mine in [true, false] {
        let t = GameTable::new(Format::SHARED_DECK, &CARDS, [DECK, &[]]).unwrap();
        let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
        begin(&t, &mut s);
        let me = s.turn().starting_player();
        let them = me.other();
        for player in [me, them] {
            for slot in super::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Hand))) {
                (s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Bottom)).unwrap();
            }
        }
        let find = |s: &State, name: &str| {
            *(s.library(me).iter())
                .find(|&&slot| s.definition_name(&t, slot) == name)
                .unwrap()
        };
        for player in [me, them] {
            let land = find(&s, LAND.name);
            s.claim(land, player);
            (s.move_object(&mut Sink::off(), land, Zone::Battlefield, Place::Top)).unwrap();
        }
        let discarder = if mine { me } else { them };
        let bolt = find(&s, BOLT.name);
        s.claim(bolt, discarder);
        (s.move_object(&mut Sink::off(), bolt, Zone::Hand, Place::Top)).unwrap();
        event::move_batch_by(
            &mut s,
            &t,
            &mut Sink::off(),
            discarder,
            Bitboard::single(bolt),
            Zone::Graveyard,
            Reason::Discard,
            event::Entry::default(),
        )
        .unwrap();
        assert!(!s.has_owner(bolt));
        let mut g = Game {
            t,
            s,
            x: Scratch::new(),
            me,
            them,
        };
        g.main(me);
        for player in [me, them] {
            g.s.board().set_priority(player);
            assert_eq!(offered(&mut g, bolt), player == discarder);
        }
    }
}

#[test]
fn a_game_with_no_mayhem_card_remembers_no_discard() {
    const PLAIN: &Decklist = &[(40, "Test Land"), (2, "Test Mayhem Outlet")];
    let mut g = Game::with(&CARDS, PLAIN, Profile::EXACT);
    assert!(!g.t.can(Capability::Mayhem));
    let land = g.give(g.me, LAND.name, Zone::Hand);
    let me = g.me;
    cast_free(&mut g, me, OUTLET.name);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
    assert_eq!(g.s.memos(land).iter().count(), 0);
}
