//! "Choose an opponent. [Instructions about that player]" asks afresh each time, and "for each
//! opponent who does" counts the acceptances before creating your tokens (see CR 608.2c,
//! CR 608.2d). Four seats need the large layout, so every game here is large.

use vellum_card::{Amount, ChoiceEffect, Cost, Effect, Objects, Players, Recipients};
use vellum_kernel::format::Format;

use crate::facade::card::{Ability, CardDef, Castings, Face, FaceIx, Purpose, Types};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State,
    Step, apply, next,
};

use super::chosen::LAND;

type Game = State<Large>;
type Slot = <Large as crate::facade::Layout>::Slot;
type Decision = crate::facade::Decision<Large>;

static TOKEN: CardDef = CardDef {
    name: "Test Coin",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static LOSE_ONE: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::Chosen),
    amount: Amount::Fixed(1),
};

static LOSE_TWO: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::Chosen),
    amount: Amount::Fixed(2),
};

static TWICE: [Effect; 2] = [
    Effect::Choice(ChoiceEffect::WithOpponent {
        eligible: Players::EachOpponent,
        then: &LOSE_ONE,
    }),
    Effect::Choice(ChoiceEffect::WithOpponent {
        eligible: Players::EachOpponent,
        then: &LOSE_TWO,
    }),
];

static TWICE_SPELL: CardDef = CardDef {
    name: "Test Two Choices",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::Sequence(&TWICE))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static OFFER: Effect = Effect::Choice(ChoiceEffect::OfferTokensTogether {
    token: &TOKEN,
    count: Amount::Fixed(1),
});

static OFFER_SPELL: CardDef = CardDef {
    name: "Test Offer",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&OFFER)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&TOKEN],
};

/// "Choose an opponent who controls more lands than you. This spell deals 1 damage to that
/// player."
static BEHIND_SPELL: CardDef = CardDef {
    name: "Test Behind",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&Effect::Choice(ChoiceEffect::WithOpponent {
                eligible: Players::OpponentsControllingMore(Types::LAND),
                then: &LOSE_ONE,
            })),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{0}: This artifact's owner draws a card."
static GIFT: CardDef = CardDef {
    name: "Test Gift",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&Effect::Draw {
            player: Players::OwnerOf(Objects::This),
            count: Amount::Fixed(1),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable =
    CardTable::new(&[&TWICE_SPELL, &OFFER_SPELL, &BEHIND_SPELL, &GIFT, &LAND]);

const DECK: &[(u8, &str)] = &[
    (4, "Test Two Choices"),
    (4, "Test Offer"),
    (4, "Test Behind"),
    (4, "Test Gift"),
    (24, "Test Plain Land"),
];

/// A four-player game at P0's first precombat main phase.
fn game() -> (GameTable, Game) {
    let decks = [DECK; 4];
    let sideboards: [&[(u8, &str)]; 4] = [&[]; 4];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = Game::deal(&t, 5, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    (t, s)
}

/// Moves a copy of `name` from `player`'s library to `zone`.
fn fetch(t: &GameTable, s: &mut Game, player: Seat, name: &str, zone: Zone) -> Slot {
    let slot = (crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library))))
        .find(|&slot| s.definition_name(t, slot) == name)
        .unwrap();
    s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        zone,
        Place::Top,
    )
    .unwrap();
    crate::facade::rederive(s, t).unwrap();
    slot
}

fn decide(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>) -> Decision {
    match next(s, t, x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

fn index_of(d: &Decision, opt: Opt<Large>) -> Option<Choice> {
    (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.option(c) == Some(opt))
}

fn take(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, d: &Decision, opt: Opt<Large>) {
    let choice = index_of(d, opt).expect("offered");
    apply(s, t, x, &mut Replay, choice);
}

/// Passes priority until a decision other than priority comes or the stack is empty.
fn pass(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>) -> Decision {
    loop {
        let d = decide(t, s, x);
        if d.kind != DecisionKind::Priority || s.stack().is_empty() {
            return d;
        }
        take(t, s, x, &d, Opt::Pass);
    }
}

/// Casts a copy of `name`, a spell with no cost, and passes until it asks something or has
/// resolved.
fn cast(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, name: &str) -> Decision {
    let slot = fetch(t, s, Seat::P0, name, Zone::Hand);
    let d = decide(t, s, x);
    let cast = Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    take(t, s, x, &d, cast);
    pass(t, s, x)
}

fn opponents(s: &Game) -> Vec<Seat> {
    s.players_in_turn_order_from(Seat::P0, s.opponents_of(Seat::P0))
        .collect()
}

fn lives(s: &Game) -> Vec<i64> {
    opponents(s)
        .into_iter()
        .map(|p| s.player(p).life())
        .collect()
}

/// The second "choose an opponent" asks again, and its instructions name the second answer,
/// whether or not the first opponent is chosen twice.
#[test]
fn each_choose_an_opponent_asks_again() {
    for (first, second, expected) in [(0, 1, [19, 18, 20]), (2, 2, [20, 20, 17])] {
        let (t, mut s) = game();
        let mut x = Scratch::recording();
        let order = opponents(&s);
        for (pick, d) in [(first, true), (second, false)] {
            let asked = if d {
                cast(&t, &mut s, &mut x, "Test Two Choices")
            } else {
                decide(&t, &mut s, &mut x)
            };
            assert_eq!(
                (asked.prompt.purpose, asked.player, asked.len()),
                (Purpose::ChoosePlayer, Seat::P0, 3)
            );
            take(&t, &mut s, &mut x, &asked, Opt::Player(order[pick]));
        }
        assert_eq!(lives(&s), expected);
    }
}

/// Each opponent is asked in turn order; you get one token for each who accepted, and one who
/// declined gets none.
#[test]
fn an_offer_counts_only_the_opponents_who_accept() {
    let (t, mut s) = game();
    let mut x = Scratch::recording();
    let order = opponents(&s);
    let mut d = cast(&t, &mut s, &mut x, "Test Offer");
    for (player, accepts) in order.iter().zip([true, false, true]) {
        assert_eq!((d.prompt.purpose, d.player), (Purpose::May, *player));
        take(
            &t,
            &mut s,
            &mut x,
            &d,
            if accepts { Opt::Yes } else { Opt::No },
        );
        d = decide(&t, &mut s, &mut x);
    }
    let coins = |s: &Game, player: Seat| {
        crate::fixture_slots(s.in_zone(Zone::Battlefield))
            .filter(|&slot| {
                s.definition_name(&t, slot) == "Test Coin" && s.controller(slot) == player
            })
            .map(|slot| s.multiplicity(slot))
            .sum::<u64>()
    };
    assert_eq!(coins(&s, Seat::P0), 2);
    let theirs: Vec<u64> = order.iter().map(|&p| coins(&s, p)).collect();
    assert_eq!(theirs, [1, 0, 1]);
}

/// Only an opponent with more lands can be chosen: with none nothing happens, and one alone is
/// taken without asking.
#[test]
fn an_opponent_must_control_more_lands_to_be_chosen() {
    for (behind, expected) in [(false, [20, 20, 20]), (true, [20, 19, 20])] {
        let (t, mut s) = game();
        let mut x = Scratch::recording();
        if behind {
            let order = opponents(&s);
            fetch(&t, &mut s, order[1], "Test Plain Land", Zone::Battlefield);
        }
        let d = cast(&t, &mut s, &mut x, "Test Behind");
        assert_eq!(d.kind, DecisionKind::Priority);
        assert_eq!(lives(&s), expected);
    }
}

/// An owner is still "this artifact's owner" after it has left the battlefield with its ability
/// on the stack (see CR 608.2h).
#[test]
fn the_owner_of_a_departed_source_still_draws() {
    let (t, mut s) = game();
    let mut x = Scratch::recording();
    let gift = fetch(&t, &mut s, Seat::P0, "Test Gift", Zone::Battlefield);
    let d = decide(&t, &mut s, &mut x);
    let activate = (0..d.len())
        .map(Choice::at)
        .find(
            |&c| matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == gift),
        )
        .expect("the ability is offered");
    apply(&mut s, &t, &mut x, &mut Replay, activate);
    s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        gift,
        Zone::Graveyard,
        Place::Top,
    )
    .unwrap();
    crate::facade::rederive(&mut s, &t).unwrap();
    let hand = |s: &Game| crate::fixture_slots(s.zone(ZoneKey::Of(Seat::P0, Zone::Hand))).count();
    let before = hand(&s);
    pass(&t, &mut s, &mut x);
    assert_eq!(hand(&s), before + 1);
}
