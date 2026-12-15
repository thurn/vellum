//! A prohibition wins over an instruction or a state-based loss (see CR 101.2).
//! A concession still ends the game, and shroud protects only the player.

use super::{
    LAND,
    cast::{Game, cast, index_of},
};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{
    CardTable, Decklist, GameTable, Large, Opt, Outcome, Profile, State, TurnStep,
};
use vellum_card::prelude::{
    Ability, CardDef, CounterKind, Face, Governed, ManaCost, PlayerRules, Players, RuleChange,
    TargetSpec, Types, When, card, deal_damage_to_any_target, draw, lose_game, target_player,
    win_game, you,
};
use vellum_kernel::format::Format;
use vellum_rules::{engine::concede, sba};

const fn restriction(players: Players, bit: PlayerRules) -> RuleChange {
    RuleChange {
        players,
        what: Governed::Player(bit),
        when: When::AsUsual,
    }
}

static LOCK: CardDef = card(
    "Prevent loss",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[
            Ability::rule_change(&restriction(Players::You, PlayerRules::CANT_LOSE_GAME)),
            Ability::rule_change(&restriction(
                Players::EachOpponent,
                PlayerRules::CANT_WIN_GAME,
            )),
        ])],
);
// Isolate the win restriction. If the other player also cannot lose, a broken win
// check can go unnoticed in a two-player game.
static NO_WIN: CardDef = card(
    "Prevent winning",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&restriction(
            Players::You,
            PlayerRules::CANT_WIN_GAME,
        ))])],
);
static NO_LOSS: CardDef = card(
    "Prevent losing",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&restriction(
            Players::You,
            PlayerRules::CANT_LOSE_GAME,
        ))])],
);
static SHROUD: CardDef = card(
    "Protect player",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::rule_change(&restriction(
            Players::You,
            PlayerRules::SHROUD,
        ))])],
);

const fn instant(name: &'static str) -> Face {
    Face::EMPTY
        .named(name)
        .types(Types::INSTANT)
        .cost(ManaCost::NONE)
}

static WIN: CardDef = instant("Win now")
    .abilities(&[Ability::spell().effect(&win_game(you()))])
    .card();
static LOSE: CardDef = instant("Lose now")
    .abilities(&[Ability::spell().effect(&lose_game(you()))])
    .card();
static DRAW: CardDef = instant("Draw one")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 1))])
    .card();
static BOLT: CardDef = instant("Deal three")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
static TOXIC: CardDef = card(
    "Toxic",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::toxic(1)])],
);
static CARDS: CardTable = CardTable::new(&[
    &LAND, &LOCK, &NO_WIN, &NO_LOSS, &WIN, &LOSE, &SHROUD, &DRAW, &BOLT, &TOXIC,
]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (1, LOCK.name),
    (1, NO_WIN.name),
    (1, NO_LOSS.name),
    (1, WIN.name),
    (1, LOSE.name),
    (1, SHROUD.name),
    (1, DRAW.name),
    (1, BOLT.name),
    (1, TOXIC.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn check(g: &mut Game) -> bool {
    sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap()
}

#[test]
fn zero_life_and_ten_poison_each_lose_only_when_the_lock_leaves() {
    for poison in [false, true] {
        let mut g = game();
        let source = g.give(g.me, LOCK.name, Zone::Battlefield);
        if poison {
            g.s.add_player_counters(g.me, CounterKind::Poison, 10)
                .unwrap();
        } else {
            g.s.lose_life(g.me, 20).unwrap();
        }
        assert!(!check(&mut g));
        g.s.check_invariants(&g.t).unwrap();
        g.s.board().place(source, Zone::Graveyard).unwrap();
        assert!(check(&mut g));
        assert_eq!(g.s.outcome(), Some(Outcome::Win(g.them)));
    }
}

#[test]
fn a_failed_draw_counts_only_until_the_next_check() {
    let mut g = game();
    let source = g.give(g.me, LOCK.name, Zone::Battlefield);
    while g.s.draw(&mut g.x.events, g.me).unwrap().is_some() {}
    assert!(!check(&mut g));
    g.s.board().place(source, Zone::Graveyard).unwrap();
    assert!(!check(&mut g));
    assert_eq!(g.s.draw(&mut g.x.events, g.me).unwrap(), None);
    assert!(check(&mut g));
    assert_eq!(g.s.outcome(), Some(Outcome::Win(g.them)));
}

#[test]
fn a_loss_or_win_instruction_respects_the_corresponding_prohibition() {
    for (spell, restriction) in [(&LOSE, &LOCK), (&WIN, &NO_WIN)] {
        let mut g = game();
        g.give(g.me, restriction.name, Zone::Battlefield);
        let slot = g.give(g.me, spell.name, Zone::Hand);
        g.pick(cast(slot));
        g.pass_both();
        assert_eq!(g.s.outcome(), None);
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    }
}

#[test]
fn preventing_a_loss_alone_does_not_prevent_an_opponents_win() {
    let mut g = game();
    g.give(g.them, NO_LOSS.name, Zone::Battlefield);
    let spell = g.give(g.me, WIN.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.s.outcome(), Some(Outcome::Win(g.me)));
}

#[test]
fn concession_overrides_both_prohibitions() {
    let mut g = game();
    g.give(g.me, LOCK.name, Zone::Battlefield);
    assert!(!check(&mut g));
    concede(&mut g.s, &g.t, &mut g.x, g.me);
    assert_eq!(g.s.outcome(), Some(Outcome::Win(g.them)));
}

#[test]
fn a_simultaneous_loss_spares_only_the_protected_player_in_a_pod() {
    let sideboards: [&Decklist; 3] = [&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 3], &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    let p = Seat::P0;
    s.board().begin_at(1, p, TurnStep::PrecombatMain);
    let cards = s.zone(ZoneKey::Of(p, Zone::Library)) | s.zone(ZoneKey::Of(p, Zone::Hand));
    let slot = crate::fixture_slots(cards)
        .find(|&slot| s.definition_name(&t, slot) == LOCK.name)
        .unwrap();
    s.board().place(slot, Zone::Battlefield).unwrap();
    for seat in s.players().in_seat_order() {
        s.lose_life(seat, 20).unwrap();
    }
    assert!(sba::check(&mut s, &t, &mut Sink::off()).unwrap());
    assert_eq!(s.outcome(), Some(Outcome::Win(p)));
}

#[test]
fn player_shroud_excludes_both_casters_but_leaves_the_creature_legal() {
    let mut g = game();
    let creature = g.give(g.them, SHROUD.name, Zone::Battlefield);
    let bolt = g.give(g.me, BOLT.name, Zone::Hand);
    g.pick(cast(bolt));
    let targets = g.current();
    assert!(index_of(&targets, Opt::Player(g.them)).is_none());
    assert!(index_of(&targets, Opt::Player(g.me)).is_some());
    assert!(index_of(&targets, Opt::Object(creature)).is_some());

    let mut g = game();
    g.give(g.me, SHROUD.name, Zone::Battlefield);
    let spell = g.give(g.me, DRAW.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(
        g.s.stack().last().unwrap().targets.as_slice()[0].as_player(),
        Some(g.them)
    );
}
