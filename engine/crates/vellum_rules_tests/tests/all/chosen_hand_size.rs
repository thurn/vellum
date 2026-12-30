//! "The chosen player's maximum hand size is four." (see CR 607.2d): the player chosen as the
//! artifact entered, whoever controls it now, with the other effects on the size applied in
//! timestamp order (see CR 613.11). The table here also serves the other files of this kind,
//! whose games need a third seat and so the large layout.

use vellum_card::FaceAbility;
use vellum_card::FaceIx;
use vellum_card::{
    ChosenKind, Cost, Effect, Governed, HandSize, Modification, Players, RuleChange, SpecIx,
    TargetKind, When,
};
use vellum_kernel::format::Format;

use crate::LAND;
use crate::facade::card::{
    Ability, CardDef, Castings, Face, Objects, Replacement, TargetSpec, Types,
};
use crate::facade::continuous::rule_change::maximum_hand;
use crate::facade::filter::Filter;
use crate::facade::game::Game;
use crate::facade::ids::Seat;
use crate::facade::resolution::Resolution;
use crate::facade::state::{AbilityRef, StackEntry, StackItem, Target, TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};

type Slot = <Large as crate::facade::Layout>::Slot;

/// A game of `deck` mirrors, at P0's first precombat main phase.
pub(super) struct Table {
    pub t: GameTable,
    pub s: State<Large>,
    pub x: Scratch<Large>,
}

impl Table {
    pub(super) fn new(cards: &'static CardTable, deck: &'static Decklist, seats: usize) -> Table {
        let decks = vec![deck; seats];
        let sideboards: Vec<&Decklist> = vec![&[]; seats];
        let t = GameTable::for_seats(Format::CONSTRUCTED, cards, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        crate::facade::rederive(&mut s, &t).unwrap();
        Table {
            t,
            s,
            x: Scratch::new(),
        }
    }

    fn slot_of(&self, owner: Seat, name: &str) -> Slot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand));
        (crate::fixture_slots(cards))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name")
    }

    /// Puts a card named `name` of `owner`'s onto the battlefield, with no choice made as it
    /// enters and no summoning sickness.
    pub(super) fn put(&mut self, owner: Seat, name: &str) -> Slot {
        let slot = self.slot_of(owner, name);
        self.s.board().place(slot, Zone::Battlefield).unwrap();
        self.rederive();
        slot
    }

    pub(super) fn rederive(&mut self) {
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    pub(super) fn put_into_graveyard(&mut self, slot: Slot) {
        self.s.board().place(slot, Zone::Graveyard).unwrap();
        self.rederive();
    }

    pub(super) fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    /// Passes priority until a decision of `kind`.
    pub(super) fn pass_until(&mut self, kind: DecisionKind) -> Decision<Large> {
        loop {
            let d = self.decide();
            if d.kind == kind {
                return d;
            }
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            self.pick(&d, Opt::Pass);
        }
    }

    pub(super) fn pick(&mut self, d: &Decision<Large>, opt: Opt<Large>) {
        let i = (0..d.len() as u16)
            .find(|&i| d.candidates.option(Choice(i)) == Some(opt))
            .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(i));
    }

    /// Casts `name`, a spell with no cost, from P0's cards, choosing `player` as it enters.
    fn cast_choosing(&mut self, name: &str, player: Seat) -> Slot {
        let slot = self.slot_of(Seat::P0, name);
        self.s
            .move_object(
                &mut crate::facade::replacement::event::Sink::off(),
                slot,
                Zone::Hand,
                Place::Top,
            )
            .unwrap();
        let d = self.decide();
        let cast = Opt::Cast {
            slot,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        };
        self.pick(&d, cast);
        loop {
            let d = self.decide();
            if d.kind == DecisionKind::Priority && !self.s.stack().is_empty() {
                self.pick(&d, Opt::Pass);
                continue;
            }
            if d.kind != DecisionKind::Priority {
                self.pick(&d, Opt::Player(player));
            }
            break;
        }
        self.rederive();
        slot
    }

    /// Resolves the activated ability `ability` of `source`, controlled by its owner, with
    /// `target`, if any, its one object target.
    pub(super) fn resolve(
        &mut self,
        source: Slot,
        ability: &'static Ability,
        target: Option<Slot>,
    ) {
        let target = target.map(|slot| Target::object(SpecIx::new(0), self.s.object_ref(slot)));
        let source = self.s.object_ref(source);
        let mut entry = StackEntry::<Large>::new(StackItem::Activated {
            of: AbilityRef {
                source: Some(source),
                card: self.s.copiable(source.slot).record(&self.t).0,
                face: FaceIx::default(),
                ability: FaceAbility::own(0),
                controller: self.s.object(source.slot).owner().unwrap().into(),
            },
            modes: vellum_card::ModePicks::default(),
            paid: None,
        });
        if let Some(target) = target {
            entry.targets.push(target);
        }
        let legal = crate::facade::stack::resolve::legal_targets(&self.s, &self.t, &entry, ability);
        let mut resolution = Resolution::new(entry, ability, legal, None);
        let mut game = Game::new(&mut self.s, &self.t, &mut self.x.events);
        let flow = crate::facade::interpret::resolve(&mut game, &mut resolution);
        assert!(resolution.question.is_none());
        assert_eq!(crate::facade::interpret::finish(&mut game, flow), Ok(false));
        self.rederive();
    }

    fn hands(&self) -> Vec<u32> {
        (self.s.players().in_seat_order())
            .map(|player| maximum_hand(&self.s, &self.t, player))
            .collect()
    }
}

const fn artifact(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}

/// "As this artifact enters, choose an opponent. The chosen player's maximum hand size is four."
static RACK: CardDef = artifact(
    "Test Rack",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
            Ability::rule_change(&RuleChange {
                players: Players::Chosen,
                what: Governed::MaximumHandSize(HandSize::Set(4)),
                when: When::AsUsual,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Your maximum hand size is two."
static TWO: CardDef = artifact(
    "Test Two",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(2)),
            when: When::AsUsual,
        })],
        ..Face::EMPTY
    }],
);

static ANY: TargetSpec = TargetSpec::one(TargetKind::Permanent, Filter::Any);
static TAKE: Effect = Effect::Modify {
    objects: Objects::Target(SpecIx::new(0)),
    modifications: &[Modification::ControlBy(&Players::You)],
    duration: vellum_card::Duration::Indefinite,
};
static TAKING: Ability = Ability::activated(Cost::NONE).target(&ANY).effect(&TAKE);
static THIEF: CardDef = artifact(
    "Test Thief",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[TAKING],
        ..Face::EMPTY
    }],
);

static COPY: Effect = Effect::BecomeCopy {
    objects: Objects::This,
    of: Objects::Target(SpecIx::new(0)),
    except: None,
    duration: vellum_card::Duration::Indefinite,
};
static COPYING: Ability = Ability::activated(Cost::NONE).target(&ANY).effect(&COPY);
static MIRROR: CardDef = artifact(
    "Test Mirror",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[COPYING],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&RACK, &TWO, &THIEF, &MIRROR, &LAND]);
const DECK: &Decklist = &[
    (4, "Test Rack"),
    (4, "Test Two"),
    (4, "Test Thief"),
    (4, "Test Mirror"),
    (24, "Test Land"),
];

#[test]
fn only_the_chosen_player_has_the_size_whoever_controls_the_artifact() {
    let mut g = Table::new(&CARDS, DECK, 3);
    let rack = g.cast_choosing("Test Rack", Seat::P2);
    assert_eq!(g.hands(), [7, 7, 4]);
    for taker in [Seat::P2, Seat::P1] {
        let thief = g.put(taker, "Test Thief");
        g.resolve(thief, &TAKING, Some(rack));
        assert_eq!(g.s.derived(rack).controller, taker);
        assert_eq!(g.hands(), [7, 7, 4]);
    }
}

#[test]
fn a_set_size_and_the_chosen_size_apply_in_timestamp_order() {
    let mut g = Table::new(&CARDS, DECK, 3);
    g.put(Seat::P1, "Test Two");
    g.cast_choosing("Test Rack", Seat::P1);
    assert_eq!(g.hands(), [7, 4, 7]);

    let mut g = Table::new(&CARDS, DECK, 3);
    g.cast_choosing("Test Rack", Seat::P1);
    g.put(Seat::P1, "Test Two");
    assert_eq!(g.hands(), [7, 2, 7]);
}

#[test]
fn a_copy_that_chose_nobody_and_a_player_who_left_change_nothing() {
    let mut g = Table::new(&CARDS, DECK, 3);
    let rack = g.cast_choosing("Test Rack", Seat::P2);
    let mirror = g.put(Seat::P0, "Test Mirror");
    g.resolve(mirror, &COPYING, Some(rack));
    assert_eq!(g.hands(), [7, 7, 4]);
    g.put_into_graveyard(rack);
    assert_eq!(g.hands(), [7, 7, 7]);

    let mut g = Table::new(&CARDS, DECK, 3);
    g.cast_choosing("Test Rack", Seat::P2);
    concede(&mut g.s, &g.t, &mut g.x, Seat::P2);
    g.rederive();
    assert_eq!(maximum_hand(&g.s, &g.t, Seat::P1), 7);
    assert_eq!(maximum_hand(&g.s, &g.t, Seat::P0), 7);
}
