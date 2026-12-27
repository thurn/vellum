//! Edge cases for `PickLimit::Distinct(Quality)`, `Effect::FirstWilling`, and `Players::Who`.
//!
//! Covers zero picks, two zero-cost cards, `{X}` in a graveyard treated as mana value 0,
//! simultaneous return before putting a spell on the bottom, empty library, a second opponent
//! accepting in a three-player game, all declining, a simultaneous draw, a protected player,
//! and both modes of the life-loss spell.

use vellum_card::effect::build::{
    cards_in, gain_life, lose_game, lose_life, put_into_graveyard, put_into_library,
    return_to_hand, reveal, sequence, this, those, top_of_library, you,
};
use vellum_card::{
    Ability, Amount, CardDef, Comparison, Condition, Cost, Effect, Face, Filter, Governed,
    LibraryPosition, ManaCost, Modal, Mode, PickLimit, PlayerRules, Players, Prompt, Purpose,
    Quality, Recipients, RuleChange, Types, When, Zone as CardZone,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{State, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Outcome, Profile,
    Replay, Scratch, Step, TurnStep, apply, next,
};

type Slot = <Large as crate::facade::Layout>::Slot;

static ZERO_ARTIFACT: CardDef = vellum_card::definition::card(
    "Test Zero Artifact",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(0))],
);

static X_SPELL: CardDef = vellum_card::definition::card(
    "Test X Spell",
    &[Face::EMPTY.types(Types::SORCERY).cost(ManaCost::X)],
);

static ONE_DROP: CardDef = vellum_card::definition::card(
    "Test One Drop",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(1))],
);

static SIX_DROP: CardDef = vellum_card::definition::card(
    "Test Six Drop",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(6, 6)
        .cost(ManaCost::generic(6))],
);

static SEASONS: CardDef = vellum_card::definition::card(
    "Test Seasons Past",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .cost(ManaCost::NONE)
        .abilities(&[Ability::spell().effect(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: cards_in(CardZone::Graveyard, &you(), Filter::Any),
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::Distinct(Quality::ManaValue),
                prompt: Prompt::new(Purpose::Choose),
            },
            return_to_hand(those()),
            put_into_library(this(), LibraryPosition::Bottom),
        ]))])],
);

static PRODDER: CardDef = vellum_card::definition::card(
    "Test Sin Prodder",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 2)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            Effect::FirstWilling(
                Players::EachOpponent,
                &sequence(&[
                    put_into_graveyard(those()),
                    Effect::DealDamage {
                        to: Recipients::Players(Players::ThatPlayer),
                        amount: Amount::ManaValue(those()),
                    },
                ]),
                &return_to_hand(those()),
            ),
        ]))])],
);

const AT_13_LIFE: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::Life(Players::You),
        Comparison::Equal,
        Amount::Fixed(13),
    ),
);

static TRISK: CardDef = vellum_card::definition::card(
    "Test Triskaidekaphobia",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated_modal(
            Cost::NONE,
            &Modal::choose_one(&[
                Mode::new(
                    &sequence(&[lose_game(AT_13_LIFE), gain_life(Players::EachPlayer, 1)]),
                    &[],
                ),
                Mode::new(
                    &sequence(&[lose_game(AT_13_LIFE), lose_life(Players::EachPlayer, 1)]),
                    &[],
                ),
            ]),
        )])],
);

static ANGEL: CardDef = vellum_card::definition::card(
    "Test Angel",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ZERO_ARTIFACT,
    &X_SPELL,
    &ONE_DROP,
    &SIX_DROP,
    &SEASONS,
    &PRODDER,
    &TRISK,
    &ANGEL,
]);

const DECK: &Decklist = &[
    (12, LAND.name),
    (2, ZERO_ARTIFACT.name),
    (2, X_SPELL.name),
    (2, ONE_DROP.name),
    (2, SIX_DROP.name),
    (2, SEASONS.name),
    (2, PRODDER.name),
    (2, TRISK.name),
    (2, ANGEL.name),
];

fn two_player() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn offered_objects<L: crate::facade::Layout>(d: &Decision<L>) -> Vec<L::Slot> {
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Object(slot)) => Some(slot),
            _ => None,
        })
        .collect()
}

fn find_option<L: crate::facade::Layout>(
    d: &Decision<L>,
    mut pred: impl FnMut(Opt<L>) -> bool,
) -> Option<Choice> {
    (0..d.len()).find_map(|i| {
        let choice = Choice::at(i);
        d.candidates
            .option(choice)
            .filter(|&opt| pred(opt))
            .map(|_| choice)
    })
}

fn pass_until_prompt(g: &mut Game) -> Decision<crate::facade::Small> {
    loop {
        let d = g.current();
        if d.kind != DecisionKind::Priority || g.s.stack().is_empty() {
            return d;
        }
        g.choose(Choice::at(0));
    }
}

#[test]
fn seasons_past_zero_picks_puts_itself_on_bottom() {
    let mut g = two_player();
    let land = g.give(g.me, LAND.name, Zone::Graveyard);
    let spell = g.give(g.me, SEASONS.name, Zone::Hand);
    g.pick(cast(spell));
    let d = pass_until_prompt(&mut g);
    let done = find_option(&d, |opt| matches!(opt, Opt::Done)).expect("may pick zero");
    g.choose(done);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Library);
}

#[test]
fn seasons_past_excludes_second_zero_mv_and_x_in_graveyard() {
    let mut g = two_player();
    let land = g.give(g.me, LAND.name, Zone::Graveyard);
    let zero = g.give(g.me, ZERO_ARTIFACT.name, Zone::Graveyard);
    let x_card = g.give(g.me, X_SPELL.name, Zone::Graveyard);
    let one = g.give(g.me, ONE_DROP.name, Zone::Graveyard);
    let six = g.give(g.me, SIX_DROP.name, Zone::Graveyard);
    let spell = g.give(g.me, SEASONS.name, Zone::Hand);
    g.pick(cast(spell));

    // Picking the land (MV 0) removes both the {0} artifact and the {X} spell.
    let d = pass_until_prompt(&mut g);
    let offered = offered_objects(&d);
    assert!(offered.contains(&land));
    assert!(offered.contains(&zero));
    assert!(offered.contains(&x_card));
    g.pick(Opt::Object(land));

    let d = pass_until_prompt(&mut g);
    let offered = offered_objects(&d);
    assert!(
        !offered.contains(&zero) && !offered.contains(&x_card),
        "zero-cost and X cards share MV 0 with a land"
    );
    assert!(offered.contains(&one) && offered.contains(&six));
    g.pick(Opt::Object(one));

    let _d = pass_until_prompt(&mut g);
    g.pick(Opt::Object(six));
    // All remaining graveyard cards share MV 0 with the land, so resolution completes.
    assert_eq!(g.s.object(land).zone(), Zone::Hand);
    assert_eq!(g.s.object(one).zone(), Zone::Hand);
    assert_eq!(g.s.object(six).zone(), Zone::Hand);
    assert_eq!(g.s.object(zero).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(x_card).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Library);
}

struct Pod {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Pod {
    fn new(seats: usize) -> Self {
        let decks = vec![DECK; seats];
        let sideboards: Vec<&Decklist> = vec![&[]; seats];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        Self {
            t,
            s,
            x: Scratch::recording(),
        }
    }

    fn put(&mut self, owner: Seat, name: &str, zone: Zone) -> Slot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand))
            | self.s.zone(ZoneKey::Of(owner, Zone::Exile));
        let slot = crate::fixture_slots(cards)
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("card of that name");
        self.s
            .move_object(&mut Sink::off(), slot, zone, Place::Top)
            .unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn clear_library(&mut self, player: Seat) {
        let rest: Vec<Slot> = self.s.library(player).to_vec();
        for slot in rest {
            self.s
                .move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
                .unwrap();
        }
    }

    fn step(&mut self) -> Step<Large> {
        next(&mut self.s, &self.t, &mut self.x, &mut Replay)
    }

    fn choose(&mut self, c: Choice) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, c);
    }

    fn activate(&mut self, source: Slot) {
        let d = match self.step() {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        };
        let choice = find_option(
            &d,
            |opt| matches!(opt, Opt::Activate { slot: s, .. } if s == source),
        )
        .expect("activate option");
        self.choose(choice);
    }
}

#[test]
fn sin_prodder_empty_library_asks_no_opponent() {
    let mut g = Pod::new(3);
    let prodder = g.put(Seat::P0, PRODDER.name, Zone::Battlefield);
    g.clear_library(Seat::P0);
    g.activate(prodder);
    let mut asked = false;
    while !g.s.stack().is_empty() {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Priority => g.choose(Choice::at(0)),
            Step::Decide(_) => {
                asked = true;
                break;
            }
            Step::Over(_) => break,
        }
    }
    assert!(!asked, "empty library must not ask any opponent");
}

#[test]
fn sin_prodder_second_opponent_accepts_and_all_decline() {
    // Second opponent (P2) accepts after P1 declines.
    let mut g = Pod::new(3);
    let prodder = g.put(Seat::P0, PRODDER.name, Zone::Battlefield);
    g.clear_library(Seat::P0);
    let top = g.put(Seat::P0, SIX_DROP.name, Zone::Library);
    g.activate(prodder);
    let mut offers = Vec::new();
    while !g.s.stack().is_empty() {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Priority => g.choose(Choice::at(0)),
            Step::Decide(d) => {
                offers.push(d.player);
                let target = if d.player == Seat::new(2) {
                    Opt::Yes
                } else {
                    Opt::No
                };
                let choice = find_option(&d, |o| o == target).expect("yes/no option");
                g.choose(choice);
            }
            Step::Over(_) => break,
        }
    }
    assert_eq!(offers, vec![Seat::new(1), Seat::new(2)]);
    assert_eq!(g.s.object(top).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(Seat::new(1)).life(), 20);
    assert_eq!(g.s.player(Seat::new(2)).life(), 14);

    // All opponents decline -> card goes to controller's hand.
    let mut g = Pod::new(3);
    let prodder = g.put(Seat::P0, PRODDER.name, Zone::Battlefield);
    g.clear_library(Seat::P0);
    let top = g.put(Seat::P0, SIX_DROP.name, Zone::Library);
    g.activate(prodder);
    while !g.s.stack().is_empty() {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Priority => g.choose(Choice::at(0)),
            Step::Decide(d) => {
                let no = find_option(&d, |o| o == Opt::No).expect("no option");
                g.choose(no);
            }
            Step::Over(_) => break,
        }
    }
    assert_eq!(g.s.object(top).zone(), Zone::Hand);
    assert_eq!(g.s.player(Seat::new(1)).life(), 20);
    assert_eq!(g.s.player(Seat::new(2)).life(), 20);
}

fn run_trisk(lives: [i32; 2], mode: usize, protect: Option<Seat>) -> Pod {
    let mut g = Pod::new(2);
    let trisk = g.put(Seat::P0, TRISK.name, Zone::Battlefield);
    if let Some(p) = protect {
        g.put(p, ANGEL.name, Zone::Battlefield);
    }
    g.s.board().set_life(Seat::P0, lives[0].into());
    g.s.board().set_life(Seat::new(1), lives[1].into());
    g.activate(trisk);
    loop {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Mode => {
                g.choose(Choice::at(mode));
            }
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                if g.s.stack().is_empty() {
                    break;
                }
                g.choose(Choice::at(0));
            }
            Step::Decide(_) => g.choose(Choice::at(0)),
            Step::Over(_) => break,
        }
    }
    g
}

#[test]
fn triskaidekaphobia_draw_protected_and_both_modes() {
    // Both at 13 -> simultaneous draw in both modes.
    for mode in [0, 1] {
        let g = run_trisk([13, 13], mode, None);
        assert_eq!(g.s.outcome(), Some(Outcome::Draw));
    }

    // Protected player at 13 does not lose and gains/loses 1 life.
    let g = run_trisk([13, 10], 0, Some(Seat::P0));
    assert_eq!(g.s.outcome(), None);
    assert_eq!(g.s.player(Seat::P0).life(), 14);
    assert_eq!(g.s.player(Seat::new(1)).life(), 11);

    let g = run_trisk([13, 10], 1, Some(Seat::P0));
    assert_eq!(g.s.outcome(), None);
    assert_eq!(g.s.player(Seat::P0).life(), 12);
    assert_eq!(g.s.player(Seat::new(1)).life(), 9);

    // Opponent at 13 loses before controller at 1 loses 1 life in mode 1.
    let g = run_trisk([1, 13], 1, None);
    assert_eq!(g.s.outcome(), Some(Outcome::Win(Seat::P0)));
}
