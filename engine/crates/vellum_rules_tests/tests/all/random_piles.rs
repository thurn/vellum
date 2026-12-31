//! "Starting with you, each player separates all permanents they control into three piles. Then
//! each player chooses one of their piles at random and sacrifices those permanents": each player
//! says which permanents go into the first pile and then into the second, the rest are the third
//! (CR 700.3a), and only then does chance choose. The random choices are given to the game as a
//! save's record is, but where a test is about chance itself.

use std::collections::BTreeSet;

use vellum_card::effect::build::{gain_life, sacrifice_random_pile, sequence, you};
use vellum_card::{
    Ability, Amount, CardDef, ChoiceEffect, Effect, Face, Filter, Keywords, ManaCost, Players,
    Purpose, Span, Subject, Tally, Trigger, TriggerEvent, Types,
};
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;

use super::LAND;
use super::stacks::put_token_stack_on_battlefield;
use crate::facade::chance::{Chance, Random};
use crate::facade::ids::{LargeSlot, Seat};
use crate::facade::state::{Count, TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};

const fn free(types: Types) -> Face {
    Face::EMPTY.cost(ManaCost::NONE).types(types)
}

static WHIMS: CardDef = vellum_card::card(
    "Test Whims",
    &[
        free(Types::INSTANT).abilities(&[Ability::spell().effect(&sacrifice_random_pile(
            3,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))]),
    ],
);
/// "Separate all nonland permanents each player controls into two piles, and choose one", twice: one
/// spell, however often it has permanents separated.
static TWICE: CardDef = vellum_card::card(
    "Test Twice Separated",
    &[free(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[EACH_SEPARATED, EACH_SEPARATED]))])],
);
const EACH_SEPARATED: Effect = Effect::Choice(ChoiceEffect::SeparatePermanents {
    separator: Players::You,
    whose: Players::EachPlayer,
    among: Filter::Not(&Filter::Types(Types::LAND)),
    chooser: Players::You,
    consequence: None,
});
/// "You gain 1 life for each spell or ability that caused one or more players to guess or to group
/// cards or permanents into a pile this turn", so the game keeps that count.
static READER: CardDef = vellum_card::card(
    "Test Pile Reader",
    &[
        free(Types::SORCERY).abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Tally(Players::EachPlayer, Tally::GuessesAndPiles, Span::ThisTurn),
        })]),
    ],
);
static BEAR: CardDef =
    vellum_card::card("Test Bear", &[free(Types::CREATURE).power_toughness(2, 2)]);
static OX: CardDef = vellum_card::card("Test Ox", &[free(Types::CREATURE).power_toughness(2, 4)]);
static GOD: CardDef = vellum_card::card(
    "Test God",
    &[free(Types::CREATURE)
        .power_toughness(5, 5)
        .keywords(Keywords::INDESTRUCTIBLE)],
);
const DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::A(Filter::Any)).batched();
/// "Whenever one or more permanents are put into a graveyard from the battlefield, you gain 1
/// life": it counts how many times permanents leave, and leaves with them.
static WATCHER: CardDef = vellum_card::card(
    "Test Watcher",
    &[free(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&DIES).effect(&gain_life(you(), 1))])],
);
static TOKEN: CardDef = vellum_card::card(
    "Test Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);
static MAKER: CardDef = CardDef {
    tokens: &[&TOKEN],
    ..vellum_card::card("Test Maker", &[free(Types::SORCERY)])
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WHIMS, &TWICE, &READER, &BEAR, &OX, &GOD, &WATCHER, &MAKER,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Whims"),
    (3, "Test Bear"),
    (3, "Test Ox"),
    (2, "Test God"),
    (2, "Test Watcher"),
    (1, "Test Maker"),
    (1, "Test Twice Separated"),
    (1, "Test Pile Reader"),
];

const P: [Seat; 4] = [Seat::P0, Seat::P1, Seat::P2, Seat::P3];

struct Game {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Game {
    /// A game of `seats` in the main phase of P0's turn, whose random choices come up `piles`,
    /// each a player and the number of the pile that chance chooses for them.
    fn new(seats: usize, piles: &[(Seat, u32)]) -> Game {
        let sideboards: [&Decklist; 4] = [&[]; 4];
        let t = GameTable::for_seats(
            Format::CONSTRUCTED,
            &CARDS,
            &[DECK; 4][..seats],
            &sideboards[..seats],
        )
        .unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        let mut x = Scratch::recording();
        let mut chance = Chance::default();
        chance.replay(piles.iter().map(|&(player, result)| Random::Number {
            player,
            min: 1,
            max: 3,
            result,
        }));
        x.events.set_chance(Some(chance));
        Game { t, s, x }
    }

    fn put(&mut self, owner: Seat, name: &str, zone: Zone) -> LargeSlot {
        let library = self.s.zone(ZoneKey::Of(owner, Zone::Library));
        let slot = crate::fixture_slots(library)
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .unwrap_or_else(|| panic!("{name} in the library"));
        self.s.board().place(slot, zone).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn permanents<const N: usize>(&mut self, owner: Seat, names: [&str; N]) -> [LargeSlot; N] {
        names.map(|name| self.put(owner, name, Zone::Battlefield))
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn choose(&mut self, answer: impl Fn(Opt<Large>) -> bool) {
        let d = self.decide();
        let at = (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c).is_some_and(&answer))
            .unwrap_or_else(|| panic!("not offered in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, at);
    }

    /// `caster` casts the spell, and it resolves as far as its first question, if it has any.
    fn cast(&mut self, caster: Seat) {
        self.cast_named(caster, "Test Whims");
    }

    /// [`Game::cast`] of the spell named `name`.
    fn cast_named(&mut self, caster: Seat, name: &str) {
        let spell = self.put(caster, name, Zone::Hand);
        while self.decide().player != caster {
            self.choose(|opt| opt == Opt::Pass);
        }
        self.choose(|opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell));
        while !self.s.stack().is_empty() && self.decide().kind == DecisionKind::Priority {
            self.choose(|opt| opt == Opt::Pass);
        }
    }

    /// `player`, whom the game asks, puts `pile` into the next pile, and ends it if `ends`: the
    /// question ends by itself with the last permanent.
    fn piles(&mut self, player: Seat, pile: &[LargeSlot], ends: bool) {
        for &slot in pile {
            let d = self.decide();
            assert_eq!(
                (d.player, d.prompt.purpose),
                (player, Purpose::SeparateRevealed)
            );
            self.choose(|opt| opt == Opt::Object(slot));
        }
        if ends {
            let d = self.decide();
            assert_eq!(
                (d.player, d.prompt.purpose),
                (player, Purpose::SeparateRevealed)
            );
            self.choose(|opt| opt == Opt::Done);
        }
    }

    fn sacrificed(&self, slots: &[LargeSlot]) -> Vec<bool> {
        slots
            .iter()
            .map(|&slot| self.s.object(slot).zone() == Zone::Graveyard)
            .collect()
    }

    /// Chance chose as the record says, no more and no less, and nothing more is separated.
    fn settled(&mut self) {
        let chance = self.x.events.chance.as_deref_mut().unwrap();
        assert!(chance.take_mismatch().is_none());
        assert_eq!(chance.next_recorded(), None);
        assert_ne!(self.decide().prompt.purpose, Purpose::SeparateRevealed);
    }
}

/// Each pile is what the player put there, and the third is what is left.
#[test]
fn chance_chooses_which_of_three_piles_is_sacrificed() {
    for chosen in 1..=3 {
        let mut g = Game::new(2, &[(P[0], chosen)]);
        let mine = g.permanents(P[0], ["Test Bear", "Test Ox", "Test God"]);
        let land = g.put(P[1], "Test Land", Zone::Battlefield);
        g.cast(P[0]);
        g.piles(P[0], &mine[..1], true);
        assert_eq!(g.decide().prompt.count, 2, "what the first pile left");
        g.piles(P[0], &mine[1..2], true);
        // An indestructible permanent is sacrificed too, and the opponent controls no permanent
        // to separate, so nothing is asked of them.
        let expected: Vec<bool> = (1..=3).map(|pile| pile == chosen).collect();
        assert_eq!(g.sacrificed(&mine), expected);
        assert_eq!(g.sacrificed(&[land]), [false]);
        g.settled();
    }
}

/// CR 700.3d: any pile may be empty. With everything in one pile, one choice in three sacrifices
/// it all and the others nothing.
#[test]
fn everything_in_one_pile_is_sacrificed_only_when_it_is_chosen() {
    for (pile, chosen) in (1..=3).flat_map(|pile| (1..=3).map(move |n| (pile, n))) {
        let mut g = Game::new(2, &[(P[0], chosen)]);
        let mine = g.permanents(P[0], ["Test Bear", "Test Ox"]);
        g.cast(P[0]);
        for empty in 1..=2 {
            if empty < pile {
                g.piles(P[0], &[], true);
            }
        }
        if pile < 3 {
            // Once nothing is left, the later piles are empty and nothing is asked.
            g.piles(P[0], &mine, false);
        }
        assert_eq!(g.sacrificed(&mine), [pile == chosen; 2], "{pile} {chosen}");
        g.settled();
    }
}

/// The spell's controller separates first, also on another player's turn, and the others follow
/// in turn order. No pile is chosen before the last player is done, and then all are sacrificed
/// at once, so an enchantment that leaves with the rest sees them leave once.
#[test]
fn everyone_separates_from_the_controller_on_and_then_sacrifices_together() {
    let mut g = Game::new(4, &[(P[2], 1), (P[0], 3), (P[1], 2)]);
    let theirs = [P[0], P[1], P[2]].map(|p| g.permanents(p, ["Test Bear", "Test Ox"]));
    let [watcher] = g.permanents(P[0], ["Test Watcher"]);
    let life = g.s.player(P[0]).life();
    g.cast(P[2]);
    g.piles(P[2], &theirs[2][..1], true);
    g.piles(P[2], &theirs[2][1..], false);
    // P3 controls nothing to separate.
    g.piles(P[0], &[], true);
    g.piles(P[0], &theirs[0][..1], true);
    g.piles(P[1], &theirs[1][..1], true);
    assert_eq!(g.sacrificed(&theirs.concat()), [false; 6]);
    assert_eq!(g.x.events.chance.as_deref().unwrap().happened(), []);
    g.piles(P[1], &theirs[1][1..], false);
    let gone = [[false, true], [false, true], [true, false]].concat();
    assert_eq!(g.sacrificed(&theirs.concat()), gone);
    assert_eq!(g.sacrificed(&[watcher]), [true]);
    g.settled();
    while !g.s.stack().is_empty() {
        g.choose(|opt| opt == Opt::Pass);
    }
    assert_eq!(g.s.player(P[0]).life(), life + 1);
}

/// A player who has separated their permanents leaves while another separates theirs (CR 800.4a):
/// theirs leave with them, and the others go on.
#[test]
fn a_player_who_leaves_takes_their_piles_with_them() {
    let mut g = Game::new(4, &[(P[0], 3), (P[2], 1)]);
    let theirs = [P[0], P[1], P[2]].map(|p| g.permanents(p, ["Test Bear", "Test Ox"]));
    g.cast(P[0]);
    g.piles(P[0], &theirs[0][..1], true);
    g.piles(P[0], &[], true);
    g.piles(P[1], &theirs[1][..1], true);
    g.piles(P[1], &[], true);
    g.piles(P[2], &theirs[2][..1], false);
    concede(&mut g.s, &g.t, &mut g.x, P[1]);
    g.piles(P[2], &[], true);
    g.piles(P[2], &[], true);
    assert_eq!(g.sacrificed(&theirs[0]), [false, true]);
    assert_eq!(g.sacrificed(&theirs[2]), [true, false]);
    g.settled();
}

/// The tokens of one stack go into different piles one by one, and each pile has as many as were
/// put there.
#[test]
fn tokens_that_are_alike_are_divided_between_the_piles() {
    for (chosen, left) in [(1, 9), (2, 8), (3, 3)] {
        let mut g = Game::new(2, &[(P[0], chosen)]);
        put_token_stack_on_battlefield(&g.t, &mut g.s, P[0], &TOKEN, 10);
        g.cast(P[0]);
        let mut take = |count: usize| {
            for _ in 0..count {
                g.choose(|opt| matches!(opt, Opt::Object(_)));
            }
            g.choose(|opt| opt == Opt::Done);
        };
        take(1);
        take(2);
        let tokens = g.s.each_token(g.s.in_zone(Zone::Battlefield)).count();
        assert_eq!(tokens, left, "pile {chosen}");
        g.settled();
    }
}

/// The game's own randomness chooses each pile for some seed.
#[test]
fn every_pile_can_be_chosen() {
    let mut seen = BTreeSet::new();
    for seed in 0..32 {
        let mut g = Game::new(2, &[]);
        g.s = State::<Large>::deal(&g.t, seed, Profile::EXACT).unwrap();
        g.s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        g.x = Scratch::recording();
        let mine = g.permanents(P[0], ["Test Bear", "Test Ox", "Test God"]);
        g.cast(P[0]);
        g.piles(P[0], &mine[..1], true);
        g.piles(P[0], &mine[1..2], true);
        seen.insert(g.sacrificed(&mine));
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
    assert!(
        seen.iter()
            .all(|gone| gone.iter().filter(|&&gone| gone).count() == 1)
    );
}

/// A spell counts once among those that had piles made, for its controller, whether several players
/// separate their permanents or it has them do so twice. One that finds no permanent to separate is
/// not counted.
#[test]
fn a_spell_that_has_piles_made_counts_once() {
    let counted = |g: &Game| {
        let of = |player| {
            (g.s.counted(&g.t, Count::GuessesAndPiles, Span::ThisTurn, player)).to_i64()
        };
        P.map(of)
    };
    let mut g = Game::new(4, &[]);
    g.cast(P[2]);
    assert_eq!(
        counted(&g),
        [0; 4],
        "nobody controls a permanent to separate"
    );
    g.permanents(P[0], ["Test Bear", "Test Ox"]);
    g.permanents(P[1], ["Test Bear", "Test Ox"]);
    g.cast_named(P[1], "Test Twice Separated");
    let mut piles = 0;
    while !g.s.stack().is_empty() {
        if g.decide().prompt.purpose == Purpose::SeparateRevealed {
            g.choose(|opt| opt == Opt::Done);
        } else {
            piles += 1;
            g.choose(|opt| matches!(opt, Opt::Number(_)));
        }
        g.decide();
    }
    assert_eq!(piles, 4, "two players' permanents, twice");
    assert_eq!(counted(&g), [0, 1, 0, 0]);
}
