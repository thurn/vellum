//! An offer to cast that limits a spell whose text defines X, in a game of three: the opponents'
//! graveyards hold different numbers of cards, so X has two values, and the limit and the counters
//! paid are those of the X announced (see CR 202.3e).

use vellum_card::effect::build::{cards_in, may_cast_on, you};
use vellum_card::{Amount, CastTerms, Players, RuleChange};
use vellum_kernel::format::Format;

use crate::LAND;
use crate::facade::card::{Ability, CardDef, Cost, Face, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::state::{CounterKind, TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, next,
};

const ENERGY: CounterKind = CounterKind::Energy;

/// "{X}{B}. X is the number of cards in an opponent's graveyard as you cast this spell. You gain
/// X life."
static LOOT: CardDef = vellum_card::card(
    "Test Offered Loot",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{X}{B}"),
        has_mana_cost: true,
        abilities: &[
            Ability::rule_change(&RuleChange::spell_x_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::ChosenForCost,
                Filter::Any,
            ))))
            .on_the_stack(),
            Ability::spell().effect(&vellum_card::Effect::GainLife {
                player: you(),
                amount: Amount::X,
            }),
        ],
        ..Face::EMPTY
    }],
);
/// "{4}. Cascade."
static CASCADER: CardDef = vellum_card::card(
    "Test Offered Cascade",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{4}"),
        has_mana_cost: true,
        abilities: &[Ability::cascade()],
        ..Face::EMPTY
    }],
);
/// "{0}: You may cast a sorcery spell from your hand by paying an amount of {E} equal to its mana
/// value rather than paying its mana cost."
static RAPTOR: CardDef = vellum_card::card(
    "Test Offered Raptor",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::NONE).effect(&may_cast_on(
            Players::You,
            cards_in(Zone::Hand, &Players::You, Filter::Types(Types::SORCERY)),
            &CastTerms::PLAIN.paying_counters_for_mana_value(ENERGY),
        ))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &LOOT, &CASCADER, &RAPTOR]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (1, "Test Offered Loot"),
    (1, "Test Offered Cascade"),
    (1, "Test Offered Raptor"),
];

struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Table {
    /// P0's postcombat main phase, with every hand empty, one card in P1's graveyard and five in
    /// P2's.
    fn new() -> Table {
        let sideboards: [&Decklist; 3] = [&[]; 3];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 3], &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PostcombatMain);
        for player in [Seat::P0, Seat::P1, Seat::P2] {
            let hand = s.zone(ZoneKey::Of(player, Zone::Hand));
            for slot in crate::fixture_slots(hand) {
                s.board().place(slot, Zone::Library).unwrap();
            }
        }
        let mut g = Table {
            t,
            s,
            x: Scratch::recording(),
        };
        g.put(Seat::P1, "Test Land", 1, Zone::Graveyard);
        g.put(Seat::P2, "Test Land", 5, Zone::Graveyard);
        g
    }

    fn put(&mut self, owner: Seat, name: &str, count: usize, zone: Zone) {
        let library = self.s.zone(ZoneKey::Of(owner, Zone::Library));
        let slots: Vec<_> = crate::fixture_slots(library)
            .filter(|&slot| self.s.definition_name(&self.t, slot) == name)
            .take(count)
            .collect();
        assert_eq!(slots.len(), count, "{count} of {name} in the library");
        for slot in slots {
            self.s.board().place(slot, zone).unwrap();
        }
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn answer(&mut self, wanted: impl Fn(Opt<Large>) -> bool) {
        let d = self.decide();
        let found = d.candidates.options().position(wanted);
        let at = found.unwrap_or_else(|| panic!("not offered: {d:?}"));
        apply(
            &mut self.s,
            &self.t,
            &mut self.x,
            &mut Replay,
            Choice::at(at),
        );
    }

    /// Passes priority until a player is asked something of `kind`.
    fn until(&mut self, kind: DecisionKind) -> Decision<Large> {
        for _ in 0..20 {
            let d = self.decide();
            if d.kind == kind {
                return d;
            }
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
        }
        panic!("nobody was asked for {kind:?}");
    }

    fn xs(&mut self) -> Vec<Opt<Large>> {
        self.until(DecisionKind::X).candidates.options().collect()
    }

    /// Passes priority until the Loot resolves, and returns the life it gained. A lone X is
    /// taken without asking, so no question comes first.
    fn gained(&mut self) -> i64 {
        for _ in 0..20 {
            let d = self.decide();
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            let gained = crate::facade::layout::Number::to_i64(self.s.player(Seat::P0).life()) - 20;
            if gained != 0 {
                return gained;
            }
            apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
        }
        panic!("the Loot never resolved");
    }

    /// Activates the Raptor and takes its offer to cast the Loot, with `energy`.
    fn offered_for_energy(energy: u8) -> Table {
        let mut g = Table::new();
        g.put(Seat::P0, "Test Offered Raptor", 1, Zone::Battlefield);
        g.put(Seat::P0, "Test Offered Loot", 1, Zone::Hand);
        g.s.add_player_counters(Seat::P0, ENERGY, energy.into())
            .unwrap();
        g.answer(|o| matches!(o, Opt::Activate { .. }));
        g.until(DecisionKind::CastOffer);
        g.answer(|o| matches!(o, Opt::Cast { .. }));
        g
    }
}

/// Cascade's spell must have a mana value less than 4 (see CR 702.85a): X = 5 would make it 6.
#[test]
fn a_cascade_offers_only_the_x_within_its_mana_value() {
    let mut g = Table::new();
    g.put(Seat::P0, "Test Offered Cascade", 1, Zone::Hand);
    // The other nonland card that cascade could find before the Loot.
    g.put(Seat::P0, "Test Offered Raptor", 1, Zone::Graveyard);
    let added =
        g.s.add_mana(Seat::P0, None, vellum_card::ManaColor::White, 4)
            .unwrap();
    g.x.events.push(added);
    g.answer(|o| matches!(o, Opt::Cast { .. }));
    g.until(DecisionKind::CastOffer);
    g.answer(|o| matches!(o, Opt::Cast { .. }));
    assert_eq!(g.gained(), 1);
}

/// The energy is the mana value with the X announced, not with the smallest.
#[test]
fn a_cast_for_energy_pays_for_the_x_announced() {
    let mut g = Table::offered_for_energy(10);
    assert_eq!(g.xs(), [Opt::Number(1), Opt::Number(5)]);
    g.answer(|o| o == Opt::Number(5));
    assert_eq!(g.s.player_counters_of(Seat::P0, ENERGY), 4);

    let mut g = Table::offered_for_energy(3);
    assert_eq!(g.gained(), 1);
    assert_eq!(g.s.player_counters_of(Seat::P0, ENERGY), 1);
}
