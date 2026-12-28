//! With several opponents: "players can cast spells only during their own turns"
//! (`When::OnlyOnOwnTurn`), and a power and toughness that count the cards of the opponent with the
//! most (`Amount::Most` of `Players::EachOpponent`).

use vellum_card::effect::build::{gain_life, hand_of, you};
use vellum_card::phrases::pt_are;
use vellum_card::{
    Ability, Amount, CardDef, Face, Filter, Governed, LayerSpec, Objects, Players, RuleChange,
    Types, When,
};
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;

use crate::LAND;
use crate::facade::ids::Seat;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, next,
};

type Slot = <Large as crate::facade::Layout>::Slot;

/// "Players can cast spells only during their own turns."
static MONK: CardDef = vellum_card::card(
    "Test Monk",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Any),
            when: When::OnlyOnOwnTurn,
        })])
        .power_toughness(2, 2)],
);

static MOST: Amount = Amount::Most(
    Players::EachOpponent,
    &Amount::Count(&hand_of(&Players::You)),
);

/// "This creature's power and toughness are each equal to the number of cards in the hand of the
/// opponent with the most cards in hand."
static HOARDER: CardDef = vellum_card::card(
    "Test Hoarder",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&MOST, &MOST)],
        })])
        .power_toughness(0, 0)],
);

/// "You gain 1 life." It costs nothing.
static INSTANT: CardDef = vellum_card::card(
    "Test Free Instant",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MONK, &HOARDER, &INSTANT]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Monk"),
    (2, "Test Hoarder"),
    (16, "Test Free Instant"),
];

struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Table {
    /// Three seats with empty hands, at `active`'s first precombat main phase.
    fn at(active: Seat) -> Self {
        let none: &Decklist = &[];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 3], &[none; 3]).unwrap();
        let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
        s.board().begin_at(1, active, TurnStep::PrecombatMain);
        for seat in [Seat::P0, Seat::P1, Seat::P2] {
            let held = s.zone(ZoneKey::Of(seat, Zone::Hand));
            for slot in crate::fixture_slots(held) {
                s.board().place(slot, Zone::Library).unwrap();
            }
        }
        Self {
            t,
            s,
            x: Scratch::new(),
        }
    }

    /// Moves a card named `name` of `owner`'s from their library to `zone`.
    fn put(&mut self, owner: Seat, name: &str, zone: Zone) -> Slot {
        let library = self.s.zone(ZoneKey::Of(owner, Zone::Library));
        let slot = (crate::fixture_slots(library))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, zone).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn pick(&mut self, d: &Decision<Large>, opt: Opt<Large>) {
        let i = (0..d.len() as u16)
            .find(|&i| d.candidates.option(Choice(i)) == Some(opt))
            .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(i));
    }

    fn size(&self, slot: Slot) -> (i64, i64) {
        (
            self.s.power(&self.t, slot).to_i64(),
            self.s.toughness(&self.t, slot).to_i64(),
        )
    }
}

/// Every player holds an instant that costs nothing. On each player's turn only that player may
/// cast one, whoever controls the Monk, and without it everyone may.
#[test]
fn only_the_player_whose_turn_it_is_may_cast_spells() {
    let seats = [Seat::P0, Seat::P1, Seat::P2];
    for active in seats {
        for monk in [true, false] {
            let mut g = Table::at(active);
            if monk {
                g.put(Seat::P0, "Test Monk", Zone::Battlefield);
            }
            for seat in seats {
                g.put(seat, "Test Free Instant", Zone::Hand);
            }
            let mut may_cast = Vec::new();
            loop {
                let d = g.decide();
                // A player who could only pass is not asked.
                if g.s.turn().step() != TurnStep::PrecombatMain {
                    break;
                }
                assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
                if d.candidates
                    .options()
                    .any(|o| matches!(o, Opt::Cast { .. }))
                {
                    may_cast.push(d.player);
                }
                g.pick(&d, Opt::Pass);
            }
            let expected = if monk { 1 } else { 3 };
            assert_eq!(may_cast.len(), expected, "{active:?}, {monk}: {may_cast:?}");
            assert_eq!(may_cast[0], active);
        }
    }
}

/// The most cards that one opponent holds, not all of theirs together, and never its controller's.
/// In a hand it counts for its owner, whose opponents are the others.
#[test]
fn the_opponent_with_the_most_cards_sets_the_size() {
    let mut g = Table::at(Seat::P0);
    let hoarder = g.put(Seat::P0, "Test Hoarder", Zone::Battlefield);
    let held = g.put(Seat::P1, "Test Hoarder", Zone::Hand);
    for (seat, cards) in [(Seat::P0, 5), (Seat::P1, 1), (Seat::P2, 3)] {
        for _ in 0..cards {
            g.put(seat, "Test Land", Zone::Hand);
        }
    }
    assert_eq!(g.size(hoarder), (3, 3), "P1 holds two cards and P2 three");
    assert_eq!(g.size(held), (5, 5), "of P1's opponents, P0 holds the most");
    g.put(Seat::P1, "Test Land", Zone::Hand);
    g.put(Seat::P1, "Test Land", Zone::Hand);
    assert_eq!(
        g.size(hoarder),
        (4, 4),
        "a card drawn by another opponent counts at once"
    );
}
