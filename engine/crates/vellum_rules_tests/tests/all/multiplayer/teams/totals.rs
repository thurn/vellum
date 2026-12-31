//! One life total and one number of poison counters for a team ([CR 810.9]): "Damage, loss of life,
//! and gaining life happen to each player individually. The result is applied to the team's shared
//! life total." And [CR 810.10]: "The poison counters are shared by the team."
//!
//! [CR 810.9]: https://yawgatog.com/resources/magic-rules/#R8109
//! [CR 810.10]: https://yawgatog.com/resources/magic-rules/#R81010

use vellum_card::definition::{FaceIx, Shape, card_with_shape};
use vellum_card::effect::build::{add_player_counters, deal_damage_to, lose_life};
use vellum_card::{
    Ability, CardDef, CounterKind, Effect, Face, Keywords, Players, Replaced, Replacement, Rewrite,
    Span, Trigger, Types, card,
};
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;
use vellum_kernel::trackers::Count;
use vellum_module_testing::teams::{THREE_HEADED_GIANT, TWO_HEADED_GIANT};

use super::{Slot, Table};
use crate::LAND;
use crate::facade::card::ManaCost;
use crate::facade::combat::damage;
use crate::facade::game::Game;
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, Large, Opt, Outcome, PlayerSet, Replay,
    Step, apply, next,
};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const P2: Seat = Seat::P2;
const P3: Seat = Seat::P3;

const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(abilities)
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::ENCHANTMENT).abilities(abilities)
}

/// As Flame Rift: "This spell deals 4 damage to each player."
static RIFT: CardDef = card(
    "Test Rift",
    &[sorcery(&[
        Ability::spell().effect(&deal_damage_to(Players::EachPlayer, 4))
    ])],
);
/// "Each player loses 4 life."
static DRAIN: CardDef = card(
    "Test Drain",
    &[sorcery(&[
        Ability::spell().effect(&lose_life(Players::EachPlayer, 4))
    ])],
);
/// "Each player loses 1 life. Storm"
static STORM: CardDef = card(
    "Test Storm",
    &[sorcery(&[
        Ability::spell().effect(&lose_life(Players::EachPlayer, 1)),
        Ability::storm(),
    ])],
);
/// "Proliferate."
static SPREAD: CardDef = card(
    "Test Spread",
    &[sorcery(&[Ability::spell().effect(&Effect::Proliferate)])],
);
static VAMPIRE: CardDef = card(
    "Test Vampire",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .keywords(Keywords::LIFELINK)],
);
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(5, 5)],
);
/// "Whenever you gain life, you get {E}. Whenever you lose life, you get an experience counter."
static LEDGER: CardDef = card(
    "Test Ledger",
    &[enchantment(&[
        Ability::triggered(&Trigger::gains_life(Players::You)).effect(&add_player_counters(
            Players::You,
            CounterKind::Energy,
            1,
        )),
        Ability::triggered(&Trigger::loses_life(Players::You)).effect(&add_player_counters(
            Players::You,
            CounterKind::Experience,
            1,
        )),
    ])],
);
/// "Damage that would reduce your life total to less than 7 reduces it to 7 instead."
static FLOOR: CardDef = card(
    "Test Floor",
    &[enchantment(&[Ability::replacing(
        &Replacement::damage_life_floor(7),
    )])],
);
/// As Enduring Angel: "If your life total would be reduced to 0 or less, instead transform this
/// creature and your life total becomes 3. Then if this creature didn't transform this way, you
/// lose the game."
static SAVER: CardDef = card_with_shape(
    "Test Saver",
    Shape::Transforming,
    &[
        (Face::EMPTY.types(Types::CREATURE).power_toughness(3, 3))
            .for_shape(Shape::Transforming, FaceIx::FRONT)
            .abilities(&[Ability::replacing(&Replacement {
                replaces: Replaced::LifeReducedToZeroOrLess,
                rewrite: Rewrite::TransformAndSetLifeOrLose(3),
            })]),
        (Face::EMPTY.types(Types::CREATURE).power_toughness(3, 9))
            .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &RIFT, &DRAIN, &STORM, &SPREAD, &VAMPIRE, &OGRE, &LEDGER, &FLOOR, &SAVER,
]);
const DECK: &Decklist = &[
    (40, LAND.name),
    (2, RIFT.name),
    (2, DRAIN.name),
    (2, STORM.name),
    (2, SPREAD.name),
    (2, VAMPIRE.name),
    (2, OGRE.name),
    (2, LEDGER.name),
    (2, FLOOR.name),
    (2, SAVER.name),
];

impl Table {
    /// The life total on the record of each player.
    fn lives(&self) -> Vec<i64> {
        (self.s.seated().in_seat_order())
            .map(|player| self.s.player(player).life().to_i64())
            .collect()
    }

    /// `source` deals `victim` `amount` damage that is no combat damage.
    fn deal(&mut self, source: Slot, victim: Seat, amount: u64) {
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        let source = self.s.object_ref(source);
        let mut game = Game::new(&mut self.s, &self.t, &mut self.x.events);
        damage::deal(&mut game, source, Recipient::Player(victim), amount, false).unwrap();
    }

    /// The next question, or none once the game is over. The kernel's invariants hold at each.
    fn ask(&mut self) -> Option<Decision<Large>> {
        let step = next(&mut self.s, &self.t, &mut self.x, &mut Replay);
        self.s.check_invariants(&self.t).unwrap();
        match step {
            Step::Decide(d) => Some(d),
            Step::Over(_) => None,
        }
    }

    fn answer(&mut self, choice: Choice) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
    }

    /// P0 casts the card named `name`, which costs nothing, and [`Table::settle`]s.
    fn resolve(&mut self, name: &str) -> Option<Outcome> {
        self.put(Seat::P0, name, Zone::Hand);
        let d = self.ask().expect("a question");
        // Copies of a card in one hand are one option, whichever of them it names.
        let cast = d.candidates.options().position(|option| {
            matches!(option, Opt::Cast { slot, .. }
                if self.s.definition_name(&self.t, slot) == name)
        });
        self.answer(Choice::at(cast.expect("the spell is offered")));
        self.settle()
    }

    /// Everyone passes, and answers any other question with its last option, until the stack is
    /// empty and P0 has priority again, which needs a spell in their hand that they can cast.
    /// Returns the outcome if the game ended.
    fn settle(&mut self) -> Option<Outcome> {
        for _ in 0..200 {
            let Some(d) = self.ask() else {
                return self.s.outcome();
            };
            if d.kind == DecisionKind::Priority {
                if self.s.stack().is_empty() {
                    let step = self.s.turn().step();
                    assert_eq!(step, TurnStep::PrecombatMain, "P0 could cast nothing");
                    return None;
                }
                let pass = d.candidates.options().position(|o| o == Opt::Pass);
                self.answer(Choice::at(pass.expect("a player may pass")));
            } else {
                self.answer(Choice::at(d.len() - 1));
            }
        }
        panic!("the stack never emptied");
    }
}

/// A game in which P0 always has a spell to cast, so that they get priority in their main phase.
fn table(format: Format) -> Table {
    let seats = usize::from(format.seats().max);
    let mut g = super::deal(format, seats, &CARDS, DECK, (5, P0));
    g.put(P0, SPREAD.name, Zone::Hand);
    g
}

fn counters(g: &Table, player: Seat, kind: CounterKind) -> i64 {
    g.s.player_counters_of(player, kind).to_i64()
}

fn poison(g: &Table) -> [i64; 4] {
    [P0, P1, P2, P3].map(|player| counters(g, player, CounterKind::Poison))
}

fn lost_this_turn(g: &Table, player: Seat) -> i64 {
    (g.s.counted(&g.t, Count::LifeLost, Span::ThisTurn, player)).to_i64()
}

/// The example of CR 810.9: "Flame Rift deals 4 damage to each player." "Each team is dealt a total
/// of 8 damage."
#[test]
fn damage_to_each_player_is_dealt_to_a_team_once_for_each_of_its_players() {
    for (format, total) in [(TWO_HEADED_GIANT, 30 - 8), (THREE_HEADED_GIANT, 45 - 12)] {
        let mut g = table(format);
        g.put(P1, LEDGER.name, Zone::Battlefield);
        assert_eq!(g.resolve(RIFT.name), None);
        for (player, life) in g.s.seated().in_seat_order().zip(g.lives()) {
            assert_eq!((life, lost_this_turn(&g, player)), (total, 4), "{player:?}");
        }
        assert_eq!(counters(&g, P1, CounterKind::Experience), 1);
    }
}

#[test]
fn lifelink_raises_the_teams_total_and_only_its_controller_gained_life() {
    let mut g = table(TWO_HEADED_GIANT);
    let vampire = g.put(P0, VAMPIRE.name, Zone::Battlefield);
    for player in [P0, P1, P2, P3] {
        g.put(player, LEDGER.name, Zone::Battlefield);
    }
    g.deal(vampire, P2, 3);
    assert_eq!(g.settle(), None);
    assert_eq!(g.lives(), [33, 33, 27, 27]);
    let of = |kind| [P0, P1, P2, P3].map(|player| counters(&g, player, kind));
    assert_eq!(of(CounterKind::Energy), [1, 0, 0, 0]);
    assert_eq!(of(CounterKind::Experience), [0, 0, 1, 0]);
}

#[test]
fn a_team_loses_with_the_formats_number_of_poison_counters_whoever_gets_the_last() {
    for last in [P2, P3] {
        let mut g = table(TWO_HEADED_GIANT);
        for player in [P2, P3] {
            (g.s.add_player_counters(player, CounterKind::Poison, 5)).unwrap();
        }
        assert_eq!(poison(&g), [0, 0, 10, 10]);
        assert_eq!(g.settle(), None);
        (g.s.add_player_counters(P2, CounterKind::Poison, 4)).unwrap();
        assert_eq!(g.settle(), None);
        (g.s.add_player_counters(last, CounterKind::Poison, 1)).unwrap();
        assert_eq!(g.settle(), Some(Outcome::Win(P0)));
        assert_eq!(g.s.winners(), PlayerSet::of([P0, P1]));
    }
}

/// CR 810.10b: counters taken from one player are taken from the team, and other kinds are each
/// player's own.
#[test]
fn poison_counters_leave_the_team_and_other_counters_stay_with_a_player() {
    let mut g = table(TWO_HEADED_GIANT);
    (g.s.add_player_counters(P1, CounterKind::Poison, 3)).unwrap();
    (g.s.add_player_counters(P1, CounterKind::Energy, 2)).unwrap();
    g.s.remove_player_counters(P0, CounterKind::Poison, 1);
    assert_eq!(poison(&g), [2, 2, 0, 0]);
    assert_eq!(counters(&g, P0, CounterKind::Energy), 0);
    g.s.remove_player_counters(P1, CounterKind::Poison, 2);
    assert_eq!(poison(&g), [0; 4]);
}

/// CR 701.34b: "If more than one player on a team is chosen this way, only one of those players can
/// be given an additional poison counter."
#[test]
fn proliferating_both_teammates_gives_the_team_one_poison_counter() {
    let mut g = table(TWO_HEADED_GIANT);
    for player in [P0, P2] {
        (g.s.add_player_counters(player, CounterKind::Poison, 2)).unwrap();
    }
    (g.s.add_player_counters(P3, CounterKind::Energy, 1)).unwrap();
    // The last option is a player until every one of them is chosen.
    assert_eq!(g.resolve(SPREAD.name), None);
    assert_eq!(poison(&g), [3; 4]);
    assert_eq!(counters(&g, P3, CounterKind::Energy), 2);
}

#[test]
fn a_team_at_0_life_loses_with_the_player_who_took_no_damage() {
    let mut g = table(TWO_HEADED_GIANT);
    let ogre = g.put(P0, OGRE.name, Zone::Battlefield);
    g.deal(ogre, P2, 30);
    assert_eq!(g.lives(), [30, 30, 0, 0]);
    assert_eq!(g.settle(), Some(Outcome::Win(P0)));
    assert_eq!(g.s.winners(), PlayerSet::of([P0, P1]));
}

/// A copy kept to undo to, and the same game moved into a layout anew, keep the totals of all the
/// players, and the game goes on from each.
#[test]
fn undoing_and_changing_the_layout_keep_the_totals_equal() {
    let mut g = table(TWO_HEADED_GIANT);
    let ogre = g.put(P0, OGRE.name, Zone::Battlefield);
    g.deal(ogre, P3, 5);
    (g.s.add_player_counters(P3, CounterKind::Poison, 2)).unwrap();
    assert_eq!(g.settle(), None);
    let (lives, poisoned) = ([30, 30, 25, 25], [0, 0, 2, 2]);
    let before = g.s.clone();
    g.deal(ogre, P2, 5);
    (g.s.add_player_counters(P2, CounterKind::Poison, 2)).unwrap();
    assert_eq!(g.lives(), [30, 30, 20, 20]);
    let moved = before.try_relayout::<Large>(&g.t).unwrap();
    for state in [Box::new(before), Box::new(moved)] {
        g.s = *state;
        g.s.check_invariants(&g.t).unwrap();
        assert_eq!(g.lives(), lives);
        assert_eq!(poison(&g), poisoned);
        g.deal(ogre, P2, 1);
        assert_eq!(g.lives(), [30, 30, 24, 24]);
    }
}

/// A position set up by hand gives a team its total through any one of its players.
#[test]
fn setting_one_players_life_sets_the_teams() {
    let mut g = table(TWO_HEADED_GIANT);
    g.s.board().set_life(P1, 12);
    g.s.check_invariants(&g.t).unwrap();
    assert_eq!(g.lives(), [12, 12, 30, 30]);
}

/// "Damage that would reduce your life total to less than 7" counts what a teammate is dealt in the
/// same event, and damage dealt to the teammate alone, since it is the one total of the team.
#[test]
fn a_floor_under_one_players_total_is_under_the_teams() {
    for holder in [P0, P1] {
        let mut g = table(TWO_HEADED_GIANT);
        g.put(holder, FLOOR.name, Zone::Battlefield);
        let ogre = g.put(P2, OGRE.name, Zone::Battlefield);
        g.s.board().set_life(P0, 10);
        assert_eq!(g.resolve(RIFT.name), None);
        assert_eq!(g.lives(), [7, 7, 22, 22], "{holder:?}");
        for victim in [P0, P1] {
            g.deal(ogre, victim, 5);
            assert_eq!(g.lives(), [7, 7, 22, 22], "{holder:?}, {victim:?}");
        }
        // A total already below the number falls further.
        g.s.board().set_life(P0, 6);
        g.deal(ogre, P1, 5);
        assert_eq!(g.lives(), [1, 1, 22, 22]);
    }
}

/// What both teammates lose in one event is compared with their total before it, and an effect that
/// has the total become 3 instead has replaced both losses: neither the 3 life left after the
/// second loss nor a second loss from the new total.
#[test]
fn a_replaced_lethal_loss_is_the_whole_teams() {
    for holder in [P0, P1] {
        for spell in [RIFT.name, DRAIN.name] {
            // Lethal for the first alone, for both together, and for neither.
            for (life, left) in [(3, 3), (5, 3), (8, 3), (9, 1)] {
                let what = format!("{holder:?} at {life} life, {spell}");
                let mut g = table(TWO_HEADED_GIANT);
                g.put(holder, SAVER.name, Zone::Battlefield);
                g.s.board().set_life(P0, life);
                assert_eq!(g.resolve(spell), None, "{what}");
                assert_eq!(g.lives(), [left, left, 22, 22], "{what}");
            }
        }
    }
}

/// Copies of a spell resolve together only until one of them leaves a team at 0 life, which is half
/// as many as for a player alone: the team at 20 loses to the tenth, before the other's 30 are gone.
#[test]
fn copies_that_resolve_together_stop_as_the_first_team_dies() {
    let mut g = table(TWO_HEADED_GIANT);
    g.s.board().set_life(P2, 20);
    (g.s.board()).set_counted(&g.t, P0, Count::SpellsCast, 40);
    assert_eq!(g.resolve(STORM.name), Some(Outcome::Win(P0)));
    assert_eq!(g.lives(), [10, 10, 0, 0]);
}
