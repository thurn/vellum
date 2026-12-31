//! A triggered ability whose target another player chooses
//! ([`TargetSpec::creature_chosen_by_that_player`]): "When enchanted creature dies, its controller
//! chooses target creature one of their opponents controls. Return this card ... attached to that
//! creature." The dying creature's last controller answers, and the controller of the Aura still
//! controls the ability ([CR 603.3a]): "A triggered ability is controlled by the player who
//! controlled its source at the time it triggered".
//!
//! [CR 603.3a]: https://yawgatog.com/resources/magic-rules/#R6033a

use vellum_card::effect::build::{
    deal_damage_to_any_target, destroy, nth_target, onto_battlefield_under, put_onto_attached,
    target, this_card_in_graveyard, you,
};
use vellum_card::{
    Ability, CardDef, Colors, Cost, Face, Filter, Keywords, LayerSpec, Modification, Objects,
    Players, Protection, Subject, Subtype, SubtypeWords, Subtypes, TargetSpec, Trigger,
    TriggerEvent, Types,
};
use vellum_kernel::format::Format;

use super::LAND;
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::{Event, Sink};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};

pub(super) type Slot = <Large as crate::facade::Layout>::Slot;

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};

static BEAR: CardDef = vellum_card::card("Test Bear", &[CREATURE]);

/// A creature with protection from black.
static KNIGHT: CardDef = vellum_card::card(
    "Test Knight",
    &[Face {
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        })],
        ..CREATURE
    }],
);

/// A black Aura that comes back attached to a creature the dying creature's controller chooses.
static PLAGUE: CardDef = vellum_card::card(
    "Test Plague",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        colors: Colors::BLACK,
        has_mana_cost: true,
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::AttachedTo) })
                .target(&TargetSpec::creature_chosen_by_that_player())
                .effect(&put_onto_attached(
                    &onto_battlefield_under(this_card_in_graveyard(), you()),
                    &Filter::OneOf(&target()),
                )),
        ],
        ..Face::EMPTY
    }],
);

/// "{0}: Destroy target creature."
static KILLER: CardDef = vellum_card::card(
    "Test Killer",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))],
        ..Face::EMPTY
    }],
);

/// "When this creature dies, it deals 1 damage to any target of an opponent's choice."
static GRUDGE: CardDef = vellum_card::card(
    "Test Grudge",
    &[Face {
        abilities: &[
            Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::This) })
                .target(&TargetSpec::any_target_of_opponents_choice())
                .effect(&deal_damage_to_any_target(1)),
        ],
        ..CREATURE
    }],
);

static WARDED: CardDef = vellum_card::card(
    "Test Warded",
    &[Face {
        keywords: Keywords::HEXPROOF,
        ..CREATURE
    }],
);

/// "{0}: You choose target creature an opponent controls, and that opponent chooses target
/// creature. Destroy both."
static DUEL: CardDef = vellum_card::card(
    "Test Duel",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::NONE)
            .targeting(&[
                TargetSpec::permanent(Filter::Whose(&Players::EachOpponent)),
                TargetSpec::chosen_by_controller_of_first(),
            ])
            .effect(&destroy(target()))],
        ..Face::EMPTY
    }],
);

/// "Destroy target creature you don't control and target creature of an opponent's choice you
/// don't control."
static OFFERING: CardDef = vellum_card::card(
    "Test Offering",
    &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(NOT_YOURS),
                TargetSpec::permanent_of_opponents_choice(NOT_YOURS),
            ])
            .effect(&destroy(Objects::And(&target(), &nth_target(1))))],
        ..Face::EMPTY
    }],
);

const NOT_YOURS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&vellum_card::prelude::yours()),
]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &KNIGHT, &PLAGUE, &KILLER, &GRUDGE, &WARDED, &DUEL, &OFFERING,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (8, BEAR.name),
    (4, KNIGHT.name),
    (4, PLAGUE.name),
    (4, KILLER.name),
    (4, GRUDGE.name),
    (4, WARDED.name),
    (4, DUEL.name),
    (4, OFFERING.name),
];

/// A game of two or more players, set up position by position.
pub(super) struct Pod {
    pub(super) t: GameTable,
    pub(super) s: State<Large>,
    x: Scratch<Large>,
}

impl Pod {
    /// A game of `seats` mirrors of `deck` in P0's precombat main phase.
    pub(super) fn of(cards: &'static CardTable, deck: &'static Decklist, seats: usize) -> Pod {
        Pod::of_decks(cards, &vec![deck; seats])
    }

    /// A game of `decks`, one for each seat, in P0's precombat main phase.
    pub(super) fn of_decks(cards: &'static CardTable, decks: &[&Decklist]) -> Pod {
        let sideboards: Vec<&Decklist> = vec![&[]; decks.len()];
        let t = GameTable::for_seats(Format::CONSTRUCTED, cards, decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        Pod {
            t,
            s,
            x: Scratch::recording(),
        }
    }

    /// Puts a card named `name` of `owner`'s onto the battlefield.
    pub(super) fn put(&mut self, owner: Seat, name: &str) -> Slot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, Zone::Battlefield).unwrap();
        self.refresh();
        slot
    }

    /// Moves a card named `name` of `owner`'s from their library to the top of `zone`.
    pub(super) fn give(&mut self, owner: Seat, name: &str, zone: Zone) -> Slot {
        let slot = (self.s.library(owner).iter().copied())
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name in the library");
        self.s
            .move_object(&mut Sink::off(), slot, zone, Place::Top)
            .unwrap();
        self.refresh();
        slot
    }

    /// Casts `name` for `caster`, who gets priority first, from a copy moved to their hand.
    pub(super) fn cast(&mut self, caster: Seat, name: &str) -> Slot {
        let slot = self.give(caster, name, Zone::Hand);
        self.s.board().set_priority(caster);
        let d = self.decide();
        let opt = Opt::cast(slot, FaceIx::FRONT, Castings::NONE);
        self.pick(&d, opt);
        slot
    }

    pub(super) fn concede(&mut self, player: Seat) {
        concede(&mut self.s, &self.t, &mut self.x, player);
    }

    /// The cards revealed since this was last asked.
    pub(super) fn revealed(&mut self) -> Vec<Slot> {
        (self.x.events.drain())
            .filter_map(|event| match event {
                Event::Reveal { slot, .. } => Some(slot),
                _ => None,
            })
            .collect()
    }

    pub(super) fn refresh(&mut self) {
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    pub(super) fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    pub(super) fn answer(&mut self, choice: Choice) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
    }

    /// Answers `d` with the option `opt`.
    pub(super) fn pick(&mut self, d: &Decision<Large>, opt: Opt<Large>) {
        let i = (0..d.len() as u16)
            .find(|&i| d.candidates.option(Choice(i)) == Some(opt))
            .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        self.answer(Choice(i));
    }

    /// Activates the first ability of `slot` for its controller, who gets priority first.
    pub(super) fn activate(&mut self, slot: Slot) {
        let player = self.s.controller(slot);
        self.s.board().set_priority(player);
        let d = self.decide();
        let ability = vellum_card::ObjectAbility::own(0);
        self.pick(&d, Opt::Activate { slot, ability });
    }

    /// Passes priority until another kind of decision is open or the stack is empty.
    pub(super) fn settle(&mut self) -> Decision<Large> {
        for _ in 0..50 {
            let d = self.decide();
            if d.kind != DecisionKind::Priority || self.s.stack().is_empty() {
                return d;
            }
            self.pick(&d, Opt::Pass);
        }
        panic!("the stack never emptied");
    }
}

/// The objects `d` offers.
pub(super) fn offered(d: &Decision<Large>) -> Vec<Slot> {
    let mut slots: Vec<Slot> = (0..d.len() as u16)
        .filter_map(|i| d.candidates.object(Choice(i)))
        .collect();
    slots.sort();
    slots
}

pub(super) fn choose_object(g: &mut Pod, d: &Decision<Large>, slot: Slot) {
    let i = (0..d.len() as u16)
        .find(|&i| d.candidates.object(Choice(i)) == Some(slot))
        .unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
    g.answer(Choice(i));
}

/// P0's Plague on `host`, which P0's artifact destroys; the decision that is open then.
fn plagued(g: &mut Pod, host: Slot) -> (Slot, Decision<Large>) {
    let plague = g.put(Seat::P0, PLAGUE.name);
    g.s.board().attach(plague, host);
    g.refresh();
    let killer = g.put(Seat::P0, KILLER.name);
    g.activate(killer);
    let d = g.decide();
    if d.kind == DecisionKind::Target {
        choose_object(g, &d, host);
    }
    let d = g.settle();
    assert_ne!(g.s.object(host).zone(), Zone::Battlefield);
    (plague, d)
}

fn sorted(mut slots: Vec<Slot>) -> Vec<Slot> {
    slots.sort();
    slots
}

#[test]
fn the_dying_creatures_controller_chooses_among_their_opponents_creatures() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    let host = g.put(Seat::P1, BEAR.name);
    let (mine, third) = (g.put(Seat::P0, BEAR.name), g.put(Seat::P2, BEAR.name));
    let own = g.put(Seat::P1, BEAR.name);
    let (plague, d) = plagued(&mut g, host);
    assert_eq!((d.kind, d.player), (DecisionKind::Target, Seat::P1));
    // CR 603.3a: the ability is still P0's.
    assert_eq!(g.s.stack().last().unwrap().controller(), Seat::P0);
    assert_eq!(offered(&d), sorted(vec![mine, third]));
    assert!(!offered(&d).contains(&own));
    choose_object(&mut g, &d, third);
    // Choosing the target gives P1 no priority before the active player.
    assert_eq!(g.s.turn().priority(), Seat::P0);
    g.settle();
    assert_eq!(g.s.object(plague).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(plague).attached_to(), Some(third));
    assert_eq!(g.s.controller(plague), Seat::P0);
}

#[test]
fn on_its_controllers_own_creature_they_choose_an_opponents() {
    let mut g = Pod::of(&CARDS, DECK, 2);
    let host = g.put(Seat::P0, BEAR.name);
    g.put(Seat::P0, BEAR.name);
    let theirs = [g.put(Seat::P1, BEAR.name), g.put(Seat::P1, BEAR.name)];
    // Their two creatures are alike, so the choice between them is made unasked.
    let (plague, _) = plagued(&mut g, host);
    let new_host = g.s.object(plague).attached_to().expect("a new host");
    assert!(theirs.contains(&new_host));
    assert_eq!(g.s.controller(plague), Seat::P0);
}

#[test]
fn the_last_controller_chooses_and_not_the_owner() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    let host = g.put(Seat::P1, BEAR.name);
    g.s.board().set_controller(host, Seat::P2);
    g.refresh();
    let (mine, owners) = (g.put(Seat::P0, BEAR.name), g.put(Seat::P1, BEAR.name));
    let (_, d) = plagued(&mut g, host);
    assert_eq!((d.kind, d.player), (DecisionKind::Target, Seat::P2));
    assert_eq!(offered(&d), sorted(vec![mine, owners]));
}

/// Protection is read for the ability, whose source is black (see CR 702.16b).
#[test]
fn a_creature_with_protection_from_black_is_not_offered() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    let host = g.put(Seat::P1, BEAR.name);
    let knight = g.put(Seat::P0, KNIGHT.name);
    let bears = [g.put(Seat::P0, BEAR.name), g.put(Seat::P2, BEAR.name)];
    let (_, d) = plagued(&mut g, host);
    assert_eq!(offered(&d), sorted(bears.to_vec()));
    assert!(!offered(&d).contains(&knight));
}

#[test]
fn with_no_creature_to_choose_the_aura_stays_in_the_graveyard() {
    let mut g = Pod::of(&CARDS, DECK, 2);
    let host = g.put(Seat::P1, BEAR.name);
    // Only the player who would choose has a creature left.
    g.put(Seat::P1, BEAR.name);
    let (plague, d) = plagued(&mut g, host);
    assert_eq!(d.kind, DecisionKind::Priority);
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(plague).zone(), Zone::Graveyard);
}

/// CR 608.2b: the target is checked again for the player who chose it.
#[test]
fn a_target_that_player_took_control_of_is_illegal() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    let host = g.put(Seat::P1, BEAR.name);
    let (mine, third) = (g.put(Seat::P0, BEAR.name), g.put(Seat::P2, BEAR.name));
    let (plague, d) = plagued(&mut g, host);
    choose_object(&mut g, &d, mine);
    g.s.board().set_controller(mine, Seat::P1);
    g.refresh();
    g.settle();
    assert_eq!(g.s.object(plague).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(third).zone(), Zone::Battlefield);
}

/// CR 800.4g: another opponent of the ability's controller chooses for a player who left.
#[test]
fn another_opponent_chooses_once_the_player_who_was_choosing_leaves() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    let host = g.put(Seat::P1, BEAR.name);
    let (mine, third) = (g.put(Seat::P0, BEAR.name), g.put(Seat::P2, BEAR.name));
    let (plague, d) = plagued(&mut g, host);
    assert_eq!(d.player, Seat::P1);
    concede(&mut g.s, &g.t, &mut g.x, Seat::P1);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Target, Seat::P2));
    assert_eq!(offered(&d), sorted(vec![mine, third]));
    choose_object(&mut g, &d, mine);
    g.settle();
    assert_eq!(g.s.object(plague).attached_to(), Some(mine));
}

/// CR 603.3d: the opponent chooses, but what is legal is read for the ability's controller, so
/// their own hexproof creature is offered and the chooser's is not (see CR 702.11b).
#[test]
fn any_target_of_an_opponents_choice_reads_hexproof_for_the_controller() {
    for seats in [2, 3] {
        let mut g = Pod::of(&CARDS, DECK, seats);
        let grudge = g.put(Seat::P0, GRUDGE.name);
        let mine = g.put(Seat::P0, WARDED.name);
        let theirs = g.put(Seat::P1, WARDED.name);
        let killer = g.put(Seat::P0, KILLER.name);
        g.activate(killer);
        let d = g.decide();
        if d.kind == DecisionKind::Target {
            choose_object(&mut g, &d, grudge);
        }
        let mut d = g.settle();
        if seats > 2 {
            assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, Seat::P0));
            g.pick(&d, Opt::Player(Seat::P1));
            d = g.decide();
        }
        assert_eq!((d.kind, d.player), (DecisionKind::Target, Seat::P1));
        let has = |opt| (0..d.len() as u16).any(|i| d.candidates.option(Choice(i)) == Some(opt));
        assert!(has(Opt::Object(mine)) && !has(Opt::Object(theirs)));
        // Its controller and the chooser are both targets too.
        assert!(has(Opt::Player(Seat::P0)) && has(Opt::Player(Seat::P1)));
    }
}

/// CR 800.4a: the opponent who is to choose the second target leaves and takes the first one
/// with them, so the activation is taken back and nobody is left waiting on them.
#[test]
fn the_activation_is_taken_back_once_that_opponent_leaves_with_the_first_target() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    let duel = g.put(Seat::P0, DUEL.name);
    let first = g.put(Seat::P1, BEAR.name);
    g.put(Seat::P2, BEAR.name);
    g.activate(duel);
    let d = g.decide();
    choose_object(&mut g, &d, first);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Target, Seat::P1));
    concede(&mut g.s, &g.t, &mut g.x, Seat::P1);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, Seat::P0));
}

/// P0 casts the Offering with a creature of each of three opponents on the battlefield, takes
/// the first creature as their own target, and asks `chooser` to choose the other.
fn offering(g: &mut Pod, chooser: Seat) -> ([Slot; 3], Decision<Large>) {
    let creatures = [Seat::P1, Seat::P2, Seat::P3].map(|seat| g.put(seat, BEAR.name));
    g.put(Seat::P0, BEAR.name);
    g.cast(Seat::P0, OFFERING.name);
    let d = g.decide();
    choose_object(g, &d, creatures[0]);
    let d = g.decide();
    g.pick(&d, Opt::Player(chooser));
    let d = g.decide();
    (creatures, d)
}

/// The chosen opponent may take any permanent the caster doesn't control: another player's, or
/// the very one the caster took.
#[test]
fn the_chosen_opponent_targets_anything_the_caster_does_not_control() {
    let mut g = Pod::of(&CARDS, DECK, 4);
    let ([first, second, third], d) = offering(&mut g, Seat::P2);
    assert_eq!(d.player, Seat::P2);
    assert_eq!(offered(&d), sorted(vec![first, second, third]));
    choose_object(&mut g, &d, third);
    g.settle();
    let zones = [first, second, third].map(|slot| g.s.object(slot).zone());
    assert_eq!(zones, [Zone::Graveyard, Zone::Battlefield, Zone::Graveyard]);
}

/// One permanent may be both targets, and a target that has gone leaves the other.
#[test]
fn a_target_that_has_gone_leaves_the_other_target() {
    let mut g = Pod::of(&CARDS, DECK, 4);
    let ([first, second, third], d) = offering(&mut g, Seat::P1);
    choose_object(&mut g, &d, second);
    (g.s.move_object(&mut Sink::off(), first, Zone::Hand, Place::Top)).unwrap();
    g.refresh();
    g.settle();
    assert_eq!(g.s.object(first).zone(), Zone::Hand);
    assert_eq!(g.s.object(second).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(third).zone(), Zone::Battlefield);
}
