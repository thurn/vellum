//! Which hands teammates see (CR 808.5, CR 811.5), and what stays their owner's alone. Each game
//! seats four players, P0 to P3, dealt from the same small library.

use vellum_card::effect::build::{draw, return_to_hand, scry, search, shuffle_into, target, you};
use vellum_card::{Found, Objects};
use vellum_kernel::format::{
    DeckRoles, Format, FormatRules, SeatRange, TeamHands, TeamRules, Teams,
};

use crate::LAND;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Face, FaceAbility, FaceIx, SpecIx, TargetSpec, Types};
use crate::facade::filter::Filter;
use crate::facade::game::Game;
use crate::facade::ids::Seat;
use crate::facade::resolution::Resolution;
use crate::facade::state::{
    AbilityRef, ObjectRef, StackEntry, StackItem, Target, TurnStep, Zone, ZoneKey,
};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};
use vellum_card::Purpose;

type Slot = <Large as crate::facade::Layout>::Slot;

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR]);

const DECK: &Decklist = &[(30, "Test Land"), (30, "Test Bear")];

static DRAW: Ability = Ability::activated(vellum_card::Cost::NONE).effect(&draw(you(), 1));
static SCRY: Ability = Ability::activated(vellum_card::Cost::NONE).effect(&scry(you(), 2));
static SEARCH: Ability = Ability::activated(vellum_card::Cost::NONE).effect(&search(
    you(),
    Filter::Any,
    Found::OnTopAfterShuffle,
));
static BOUNCE: Ability = Ability::activated(vellum_card::Cost::NONE)
    .targeting(&[TargetSpec::creature()])
    .effect(&return_to_hand(target()));
static SHUFFLE_HAND: Ability = Ability::activated(vellum_card::Cost::NONE).effect(&shuffle_into(
    you(),
    Objects::CardsIn {
        players: &you(),
        zones: &[Zone::Hand],
    },
));

/// Two teams of two, seats 0 to 3 on the teams `of_seat` names, whose hands are open as
/// `hands` says.
fn teams_of(of_seat: [u8; Seat::MAX], hands: TeamHands) -> Format {
    Format::new(FormatRules {
        decks: DeckRoles::Library,
        maximum_sideboard: 0,
        seats: SeatRange { min: 4, max: 4 },
        teams: Teams::Of(TeamRules {
            of_seat,
            leaders: [false; Seat::MAX],
            shared_turns: false,
            shared_totals: false,
            hands,
            first_team_skips_draw: false,
            deploy_creatures: false,
        }),
        ..Format::CONSTRUCTED.rules()
    })
}

/// P0 and P1 against P2 and P3, who see their teammate's hand.
fn side_by_side() -> Format {
    teams_of([0, 0, 1, 1, 0, 0], TeamHands::All)
}

struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

/// A game of `format` at the first precombat main phase, in which P0 and P2 took two mulligans, the
/// first of them free in a game of four.
fn start(format: Format) -> Table {
    let decks = vec![DECK; 4];
    let sideboards: Vec<&Decklist> = vec![&[]; 4];
    let t = GameTable::for_seats(format, &CARDS, &decks, &sideboards).unwrap();
    let s = State::<Large>::deal(&t, 11, Profile::EXACT).unwrap();
    let mut g = Table {
        t,
        s,
        x: Scratch::new(),
    };
    loop {
        let d = g.decide();
        let mulligan = d.prompt.purpose == Purpose::Mulligan
            && matches!(d.player, Seat::P0 | Seat::P2)
            && g.s.player(d.player).mulligans() < 2;
        if d.kind == DecisionKind::Priority && g.s.turn().step() == TurnStep::PrecombatMain {
            return g;
        }
        let choice = Choice(u16::from(mulligan));
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, choice);
    }
}

impl Table {
    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn zone(&self, owner: Seat, zone: Zone) -> Vec<Slot> {
        crate::fixture_slots(self.s.zone(ZoneKey::Of(owner, zone))).collect()
    }

    /// Puts a card of `owner`'s library onto the battlefield.
    fn put(&mut self, owner: Seat) -> Slot {
        let slot = self.zone(owner, Zone::Library)[0];
        self.s.board().place(slot, Zone::Battlefield).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    /// Resolves `ability` of a permanent controlled by `player`, up to the first question it
    /// asks, with `target` its one object target if it has one.
    fn resolve(&mut self, player: Seat, ability: &'static Ability, target: Option<Slot>) {
        let source = self.put(player);
        let source = self.s.object_ref(source);
        let mut entry = StackEntry::<Large>::new(StackItem::Activated {
            of: AbilityRef {
                source: Some(source),
                card: self.s.copiable(source.slot).record(&self.t).0,
                face: FaceIx::default(),
                ability: FaceAbility::own(0),
                controller: player.into(),
            },
            modes: vellum_card::ModePicks::default(),
            paid: None,
        });
        if let Some(target) = target {
            let target: ObjectRef<Large> = self.s.object_ref(target);
            entry.targets.push(Target::object(SpecIx::new(0), target));
        }
        let legal = crate::facade::stack::resolve::legal_targets(&self.s, &self.t, &entry, ability);
        let mut resolution = Resolution::new(entry, ability, legal, None);
        let mut game = Game::new(&mut self.s, &self.t, &mut self.x.events);
        let flow = crate::facade::interpret::resolve(&mut game, &mut resolution);
        if resolution.question.is_none() {
            assert_eq!(crate::facade::interpret::finish(&mut game, flow), Ok(false));
        }
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    /// Every player knows the cards in their own hand and in the hand of the player `sees`
    /// pairs them with, and nobody knows another hand.
    fn assert_hands(&self, sees: impl Fn(Seat, Seat) -> bool, when: &str) {
        let players: Vec<Seat> = self.s.players().in_seat_order().collect();
        for &owner in &players {
            let hand = self.zone(owner, Zone::Hand);
            assert!(!hand.is_empty(), "{when}: {owner:?} has no cards");
            for &viewer in &players {
                for &slot in &hand {
                    assert_eq!(
                        self.s.knows(viewer, slot),
                        viewer == owner || sees(viewer, owner),
                        "{when}: whether {viewer:?} knows a card of {owner:?}'s hand"
                    );
                }
            }
        }
    }
}

/// Whether `a` and `b` are teammates in [`side_by_side`].
fn teammates(a: Seat, b: Seat) -> bool {
    a != b && a.index() / 2 == b.index() / 2
}

fn nobody(_: Seat, _: Seat) -> bool {
    false
}

#[test]
fn teammates_see_hands_after_the_deal_a_mulligan_a_draw_and_a_return() {
    let mut g = start(side_by_side());
    g.assert_hands(teammates, "after the deal and the mulligans");
    // A card put on the bottom after a mulligan is as well known to the teammate as to its
    // owner, and to no enemy.
    for owner in [Seat::P0, Seat::P2] {
        let library = g.zone(owner, Zone::Library);
        let bottomed: Vec<Slot> = (library.iter().copied())
            .filter(|&slot| g.s.knows(owner, slot))
            .collect();
        assert_eq!(bottomed.len(), 1, "{owner:?} put one card on the bottom");
        for viewer in Seat::ALL.into_iter().take(4) {
            let sees = viewer == owner || teammates(viewer, owner);
            assert_eq!(g.s.knows(viewer, bottomed[0]), sees, "{viewer:?}");
        }
    }

    let held = g.zone(Seat::P1, Zone::Hand).len();
    g.resolve(Seat::P1, &DRAW, None);
    assert_eq!(g.zone(Seat::P1, Zone::Hand).len(), held + 1);
    g.assert_hands(teammates, "after a draw");

    let bear = g
        .zone(Seat::P2, Zone::Library)
        .into_iter()
        .find(|&slot| g.s.definition_name(&g.t, slot) == "Test Bear")
        .unwrap();
    g.s.board().place(bear, Zone::Battlefield).unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    g.resolve(Seat::P0, &BOUNCE, Some(bear));
    assert!(g.zone(Seat::P2, Zone::Hand).contains(&bear));
    // It was public on the battlefield, so every player knows it.
    for viewer in Seat::ALL.into_iter().take(4) {
        assert!(g.s.knows(viewer, bear));
    }
}

#[test]
fn a_teammate_does_not_see_what_a_player_scries_or_searches() {
    for ability in [&SCRY, &SEARCH] {
        let mut g = start(side_by_side());
        g.resolve(Seat::P1, ability, None);
        let looked: Vec<Slot> = (g.zone(Seat::P1, Zone::Library).into_iter())
            .filter(|&slot| g.s.knows(Seat::P1, slot))
            .collect();
        assert!(!looked.is_empty(), "P1 looked at their library");
        for slot in looked {
            assert!(!g.s.knows(Seat::P0, slot), "P0 saw what P1 looked at");
        }
    }
}

#[test]
fn a_teammate_knows_nothing_of_a_hand_shuffled_into_the_library() {
    let mut g = start(side_by_side());
    g.resolve(Seat::P1, &SHUFFLE_HAND, None);
    assert!(g.zone(Seat::P1, Zone::Hand).is_empty());
    for slot in g.zone(Seat::P1, Zone::Library) {
        assert!(!g.s.knows(Seat::P0, slot));
    }
}

/// A teammate learns neither the order a player arranges their library in (CR 401.4) nor where
/// a card went that was split off it out of sight (CR 406.3).
#[test]
fn a_teammate_forgets_cards_arranged_out_of_their_sight() {
    let mut g = start(side_by_side());
    let public = [g.put(Seat::P1), g.put(Seat::P1)];
    for card in public {
        g.s.board().place(card, Zone::Library).unwrap();
    }
    let cards = Bitboard::single(public[0]) | Bitboard::single(public[1]);
    g.s.hide_library_order(Seat::P1, cards);
    for card in public {
        assert!(g.s.knows(Seat::P1, card));
        assert!(!g.s.knows(Seat::P0, card), "P0 follows the order P1 chose");
    }

    let held = g.zone(Seat::P1, Zone::Hand)[0];
    g.s.board().place(held, Zone::Library).unwrap();
    assert!(g.s.knows(Seat::P0, held), "P0 saw the card leave the hand");
    g.s.forget_library_cards(Seat::P1, Bitboard::single(held));
    assert!(!g.s.knows(Seat::P0, held));
}

/// Teams that sit apart, where only neighbors see hands (CR 811.5).
#[test]
fn neighbors_see_each_others_hands_once_the_enemy_between_them_leaves() {
    let mut g = start(teams_of([0, 1, 0, 1, 0, 0], TeamHands::Neighbors));
    g.assert_hands(nobody, "while an enemy sits between teammates");
    concede(&mut g.s, &g.t, &mut g.x, Seat::P1);
    let beside =
        |a: Seat, b: Seat| [a, b] == [Seat::P0, Seat::P2] || [b, a] == [Seat::P0, Seat::P2];
    g.assert_hands(beside, "once P1 has left");
    g.resolve(Seat::P2, &DRAW, None);
    g.assert_hands(beside, "after a draw with P1 gone");
}

#[test]
fn hidden_hands_stay_hidden_from_teammates() {
    let mut g = start(teams_of([0, 0, 1, 1, 0, 0], TeamHands::Hidden));
    g.assert_hands(nobody, "with hidden hands");
    g.resolve(Seat::P1, &DRAW, None);
    g.assert_hands(nobody, "after a draw with hidden hands");
}
