//! "If damage would be dealt to this creature, prevent that damage and an opponent of your choice
//! gains control of it" (see [CR 615.5]): "The prevention takes place at the time the original event
//! would have happened; the rest of the effect takes place immediately afterward." So damage that the
//! same spell deals later is dealt under the new controller, who chooses an opponent of their own.
//! "When you lose control of this creature, draw two cards" shows who controlled it before each
//! change. Seats past the second need the large layout, so every game here is large.
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::effect::build::{draw, permanents, sequence, you};
use vellum_card::prelude::{Governed, RuleChange, When, card};
use vellum_card::{
    Amount, Effect, Filter, ManaCost, Objects, Players, Recipients, Replacement, Trigger,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::batched_triggers::create_tokens_via_rules;
use crate::facade::card::{Ability, CardDef, Castings, Face, FaceIx, Purpose, Types};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch,
    Seat, State, Step, apply, concede, next,
};

type Slot = <Large as crate::facade::Layout>::Slot;
type Decision = crate::facade::Decision<Large>;

const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

/// The 5/1 creature that changes hands.
const TRAITOR_FACE: Face = Face {
    types: Types::CREATURE,
    power: Some(5),
    toughness: Some(1),
    has_mana_cost: true,
    abilities: &[
        Ability::triggered(&Trigger::LOSES_CONTROL).effect(&draw(you(), 2)),
        Ability::replacing(&Replacement::prevents_damage_and_gives_to_opponent()),
    ],
    ..Face::EMPTY
};

const fn free_sorcery(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::SORCERY,
        abilities,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
}

const ONE_TO_EACH: Effect = Effect::DealDamage {
    to: Recipients::Permanents(CREATURES),
    amount: Amount::Fixed(1),
};

static TRAITOR_TOKEN: CardDef = card("Test Traitor Token", &[TRAITOR_FACE]);
static TRAITOR: CardDef = card("Test Traitor", &[TRAITOR_FACE]).creating(&[&TRAITOR_TOKEN]);
/// "This deals 1 damage to each creature."
static ONCE: CardDef = card(
    "Test Once",
    &[free_sorcery(&[Ability::spell().effect(&ONE_TO_EACH)])],
);
/// "This deals 1 damage to each creature. Then this deals 1 damage to each creature."
static TWICE: CardDef = card(
    "Test Twice",
    &[free_sorcery(&[
        Ability::spell().effect(&sequence(&[ONE_TO_EACH, ONE_TO_EACH]))
    ])],
);
/// "Damage can't be prevented."
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        })],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &TRAITOR, &ONCE, &TWICE, &UNPREVENTABLE]);
const DECK: &Decklist = &[
    (32, LAND.name),
    (2, TRAITOR.name),
    (2, ONCE.name),
    (2, TWICE.name),
    (2, UNPREVENTABLE.name),
];

const P0: Seat = Seat::P0;

struct Game {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Game {
    /// A game of `seats` players at P0's first precombat main phase.
    fn new(seats: usize) -> Game {
        let sideboards: Vec<&Decklist> = vec![&[]; seats];
        let decks = vec![DECK; seats];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
        s.board().begin_at(1, P0, TurnStep::PrecombatMain);
        crate::facade::rederive(&mut s, &t).unwrap();
        let x = Scratch::recording();
        Game { t, s, x }
    }

    /// Moves a copy of `name` from P0's library to `zone`.
    fn give(&mut self, name: &str, zone: Zone) -> Slot {
        let slot = crate::fixture_slots(self.s.zone(ZoneKey::Of(P0, Zone::Library)))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .unwrap();
        let mut sink = crate::facade::replacement::event::Sink::off();
        (self.s.move_object(&mut sink, slot, zone, Place::Top)).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn decide(&mut self) -> Decision {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn pick(&mut self, d: &Decision, opt: Opt<Large>) {
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(opt))
            .expect("an option offered");
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
    }

    /// Has P0 cast the sorcery `name` and passes until everything has resolved. `opponents` answers
    /// each question about who gains control, in the order asked. Returns who was asked and whom
    /// they could choose.
    fn cast(&mut self, name: &str, opponents: &[Seat]) -> Vec<(Seat, Vec<Seat>)> {
        let slot = self.give(name, Zone::Hand);
        let d = self.decide();
        self.pick(
            &d,
            Opt::Cast {
                slot,
                face: FaceIx::FRONT,
                costs: Castings::NONE,
            },
        );
        let mut answers = opponents.iter();
        let mut asked = Vec::new();
        loop {
            let d = self.decide();
            if d.prompt.purpose == Purpose::ChoosePlayer {
                let offered = (0..d.len()).map(|i| match d.candidates.option(Choice::at(i)) {
                    Some(Opt::Player(seat)) => seat,
                    other => panic!("{other:?}"),
                });
                asked.push((d.player, offered.collect()));
                let opponent = *answers.next().expect("one question for each answer");
                self.pick(&d, Opt::Player(opponent));
            } else if d.kind == DecisionKind::Priority && !self.s.stack().is_empty() {
                self.pick(&d, Opt::Pass);
            } else if d.kind == DecisionKind::Priority {
                assert!(answers.next().is_none(), "an answer nobody asked for");
                return asked;
            } else {
                apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
            }
        }
    }

    /// How many cards each player has in hand.
    fn hands(&self) -> Vec<usize> {
        (self.s.players().in_seat_order())
            .map(|seat| crate::fixture_slots(self.s.zone(ZoneKey::Of(seat, Zone::Hand))).count())
            .collect()
    }

    fn opponents(&self, of: Seat) -> Vec<Seat> {
        (self.s)
            .players_in_turn_order_from(of, self.s.opponents_of(of))
            .collect()
    }
}

#[test]
fn a_player_with_one_opponent_gives_it_to_them_without_being_asked() {
    let mut g = Game::new(2);
    let traitor = g.give(TRAITOR.name, Zone::Battlefield);
    let them = g.opponents(P0)[0];
    assert_eq!(g.cast(ONCE.name, &[]), []);
    assert_eq!(g.s.controller(traitor), them);
    assert_eq!(g.s.object(traitor).damage(), 0);
    assert_eq!(g.hands(), [2, 0]);
}

#[test]
fn its_controller_chooses_any_one_of_several_opponents() {
    for seats in 3..=6 {
        let mut g = Game::new(seats);
        let traitor = g.give(TRAITOR.name, Zone::Battlefield);
        let opponents = g.opponents(P0);
        let last = *opponents.last().unwrap();
        assert_eq!(g.cast(ONCE.name, &[last]), [(P0, opponents)]);
        assert_eq!(g.s.controller(traitor), last);
        let mut hands = vec![0; seats];
        hands[0] = 2;
        assert_eq!(g.hands(), hands);
    }
}

/// "In that case, a new player gains control of it each time, its ability triggers once each time,
/// and the appropriate players control those triggers."
#[test]
fn a_second_instruction_of_the_same_spell_finds_it_under_its_new_controller() {
    let mut g = Game::new(3);
    let traitor = g.give(TRAITOR.name, Zone::Battlefield);
    let first = g.opponents(P0)[0];
    let theirs = g.opponents(first);
    let asked = g.cast(TWICE.name, &[first, P0]);
    assert_eq!(asked, [(P0, g.opponents(P0)), (first, theirs)]);
    assert_eq!(g.s.controller(traitor), P0);
    assert_eq!(g.hands(), [2, 2, 0]);
}

/// Damage that can't be prevented is dealt, and the rest of the effect takes place all the same (see
/// CR 615.12). The creature dies under its new controller, who loses control of it too.
#[test]
fn damage_that_cant_be_prevented_is_dealt_and_gives_it_away() {
    let mut g = Game::new(2);
    let traitor = g.give(TRAITOR.name, Zone::Battlefield);
    g.give(UNPREVENTABLE.name, Zone::Battlefield);
    assert_eq!(g.cast(ONCE.name, &[]), []);
    assert_eq!(g.s.object(traitor).zone(), Zone::Graveyard);
    assert_eq!(g.hands(), [2, 2]);
}

#[test]
fn a_player_who_left_the_game_is_not_offered() {
    let mut g = Game::new(4);
    let traitor = g.give(TRAITOR.name, Zone::Battlefield);
    let gone = g.opponents(P0)[0];
    concede(&mut g.s, &g.t, &mut g.x, gone);
    let left = g.opponents(P0);
    assert_eq!(left.len(), 2);
    assert_eq!(g.cast(ONCE.name, &[left[1]]), [(P0, left.clone())]);
    assert_eq!(g.s.controller(traitor), left[1]);
}

/// Two alike tokens that the engine keeps as one object are two creatures, and each may go to
/// another opponent.
#[test]
fn each_token_of_a_stack_goes_to_an_opponent_chosen_for_it() {
    let mut g = Game::new(3);
    create_tokens_via_rules(&g.t, &mut g.s, P0, &TRAITOR_TOKEN, 2);
    let opponents = g.opponents(P0);
    let asked = g.cast(ONCE.name, &opponents);
    assert_eq!(asked, [(P0, opponents.clone()), (P0, opponents)]);
    assert_eq!(g.hands(), [4, 0, 0]);
    let controllers: Vec<Seat> = (g.s.battlefield().iter())
        .map(|&slot| g.s.controller(slot))
        .collect();
    assert_eq!(controllers.len(), 2);
    assert_ne!(controllers[0], controllers[1]);
    assert!(!controllers.contains(&P0));
}

/// A blocker that goes from one defending player to another has changed controller, so it is removed
/// from combat (see CR 506.4).
#[test]
fn a_blocker_given_to_another_defending_player_leaves_combat() {
    let mut g = Game::new(3);
    let source = g.give(UNPREVENTABLE.name, Zone::Graveyard);
    let blocking = g.opponents(P0)[0];
    create_tokens_via_rules(&g.t, &mut g.s, blocking, &TRAITOR_TOKEN, 1);
    let traitor = *g.s.battlefield().last().unwrap();
    g.s.declare_blocker(g.s.permanent_at(traitor).unwrap());
    assert!(g.s.object(traitor).is_blocking());
    let to = crate::facade::replacement::event::Recipient::Permanent(g.s.object_ref(traitor));
    let source = g.s.object_ref(source);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, 1_u8.into(), true).unwrap();
    // Nothing can ask here, so the first opponent in turn order is chosen.
    assert_eq!(g.s.controller(traitor), g.opponents(blocking)[0]);
    assert_ne!(g.s.controller(traitor), P0);
    assert!(!g.s.object(traitor).is_blocking());
}
