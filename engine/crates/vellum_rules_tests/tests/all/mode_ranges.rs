//! Spells that choose "one or both" or "one or more" of their modes, driven through the
//! engine's decisions.

use vellum_card::{
    Ability, Amount, CardDef, Effect, Face, Filter, Malformed, Modal, Mode, ModeCount, Objects,
    Players, SpecIx, TargetSpec, Types, definition::Shape,
};
use vellum_kernel::format::Format;

use crate::facade::profile::Stops;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, GameTable, Opt, Profile, Replay, Scratch, Seat,
    Slot, State, apply,
};

use super::cast::{cast, index_of, object_index};
use super::chosen::to_hand;
use super::{LAND, begin, decide};

const TARGET: Objects = Objects::Target(SpecIx::new(0));
const BOUNCE_CREATURE: Mode = Mode::new(&Effect::ReturnToHand(TARGET), &[TargetSpec::creature()]);
const BURY_LAND: Mode = Mode::new(
    &Effect::PutIntoGraveyard(TARGET),
    &[TargetSpec::permanent(Filter::Types(Types::LAND))],
);
const GAIN_TWO: Mode = Mode::new(
    &Effect::GainLife {
        player: Players::You,
        amount: Amount::Fixed(2),
    },
    &[],
);

const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};

const fn range(modes: &'static [Mode]) -> Modal {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a test spell has a few modes"
    )]
    let every = modes.len() as u8;
    Modal {
        tiered: false,
        choose: ModeCount::range(1, every),
        repeat: false,
        modes,
        extra: None,
        shared: None,
        spree: false,
    }
}

/// "Choose one or both — • Return target creature to its owner's hand. • Put target land into
/// its owner's graveyard."
const ONE_OR_BOTH_MODAL: Modal = range(&[BOUNCE_CREATURE, BURY_LAND]);
/// "Choose one or more —" of three modes.
const ONE_OR_MORE_MODAL: Modal = range(&[BOUNCE_CREATURE, BURY_LAND, GAIN_TWO]);
/// "Choose one or more —" of five modes, more than a casting can hold.
const FIVE_MODAL: Modal = range(&[BOUNCE_CREATURE, BURY_LAND, GAIN_TWO, GAIN_TWO, GAIN_TWO]);
/// "Choose one or two —" of three modes, which no wording says.
const ONE_OR_TWO_OF_THREE_MODAL: Modal = Modal {
    choose: ModeCount::range(1, 2),
    ..ONE_OR_MORE_MODAL
};

static ONE_OR_BOTH: CardDef = CardDef {
    name: "Test One Or Both",
    shape: Shape::Single,
    faces: &[Face {
        abilities: &[Ability::modal(&ONE_OR_BOTH_MODAL)],
        ..INSTANT
    }],
    tokens: &[],
};
static ONE_OR_MORE: CardDef = CardDef {
    name: "Test One Or More",
    faces: &[Face {
        abilities: &[Ability::modal(&ONE_OR_MORE_MODAL)],
        ..INSTANT
    }],
    ..ONE_OR_BOTH
};
static FIVE: CardDef = CardDef {
    name: "Test Five Modes",
    faces: &[Face {
        abilities: &[Ability::modal(&FIVE_MODAL)],
        ..INSTANT
    }],
    ..ONE_OR_BOTH
};
static ONE_OR_TWO_OF_THREE: CardDef = CardDef {
    name: "Test One Or Two Of Three",
    faces: &[Face {
        abilities: &[Ability::modal(&ONE_OR_TWO_OF_THREE_MODAL)],
        ..INSTANT
    }],
    ..ONE_OR_BOTH
};
static BOUNCE: CardDef = CardDef {
    name: "Test Interrupting Bounce",
    shape: Shape::Single,
    faces: &[Face {
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&Effect::ReturnToHand(TARGET))],
        ..INSTANT
    }],
    tokens: &[],
};
static COPY: CardDef = CardDef {
    name: "Test Retargeting Copy",
    shape: Shape::Single,
    faces: &[Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::CopySpell {
                spells: TARGET,
                count: Amount::Fixed(1),
                except: None,
                new_targets: true,
                controller: Players::You,
            })],
        ..INSTANT
    }],
    tokens: &[],
};
static CREATURE_A: CardDef = CardDef {
    name: "Test Creature A",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static CREATURE_B: CardDef = CardDef {
    name: "Test Creature B",
    ..CREATURE_A
};
static CARDS: CardTable = CardTable::new(&[
    &ONE_OR_BOTH,
    &ONE_OR_MORE,
    &BOUNCE,
    &COPY,
    &CREATURE_A,
    &CREATURE_B,
    &LAND,
]);
const DECK: &[(u8, &str)] = &[
    (3, ONE_OR_BOTH.name),
    (3, ONE_OR_MORE.name),
    (3, BOUNCE.name),
    (3, COPY.name),
    (3, CREATURE_A.name),
    (3, CREATURE_B.name),
    (9, LAND.name),
];

struct Game {
    table: GameTable,
    state: State,
    seat: Seat,
}

impl Game {
    fn new() -> Self {
        let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
        let profile = Profile {
            stops: Stops::Forced,
            ..Profile::EXACT
        };
        let mut state = State::new(&table, 5, profile).unwrap();
        let seat = begin(&table, &mut state).player;
        Self { table, state, seat }
    }

    fn hand(&mut self, card: &CardDef) -> Slot {
        crate::fixture_slots(self.state.zone(ZoneKey::Of(self.seat, Zone::Hand)))
            .find(|&slot| self.state.definition_name(&self.table, slot) == card.name)
            .unwrap_or_else(|| to_hand(&self.table, &mut self.state, self.seat, card.name))
    }

    fn permanent(&mut self, card: &CardDef) -> Slot {
        let slot = to_hand(&self.table, &mut self.state, self.seat, card.name);
        self.state
            .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        slot
    }

    fn next(&mut self) -> Decision {
        decide(&self.table, &mut self.state)
    }

    fn answer(&mut self, choice: Choice) {
        apply(
            &mut self.state,
            &self.table,
            &mut Scratch::new(),
            &mut Replay,
            choice,
        );
    }

    fn option(&mut self, kind: DecisionKind, opt: Opt) {
        let decision = self.next();
        assert_eq!(decision.kind, kind);
        let choice = index_of(&decision, opt).expect("offered option");
        self.answer(choice);
    }

    fn target(&mut self, slot: Slot) {
        let decision = self.next();
        assert_eq!(decision.kind, DecisionKind::Target);
        let choice = object_index(&decision, slot)
            .or_else(|| index_of(&decision, Opt::Object(slot)))
            .expect("offered target");
        self.answer(choice);
    }

    fn cast(&mut self, slot: Slot) {
        self.option(DecisionKind::Priority, cast(slot));
    }

    fn mode(&mut self, index: u8) {
        self.option(DecisionKind::Mode, Opt::Number(index));
    }

    fn done(&mut self) {
        self.option(DecisionKind::Mode, Opt::Pass);
    }

    /// The modes the open mode decision offers, in its order, with Done as `None`.
    fn offered(&mut self) -> Vec<Option<u8>> {
        let decision = self.next();
        assert_eq!(decision.kind, DecisionKind::Mode);
        decision
            .candidates
            .options()
            .map(|opt| match opt {
                Opt::Number(n) => Some(n),
                Opt::Pass => None,
                other => panic!("a mode decision offers {other:?}"),
            })
            .collect()
    }

    fn resolve(&mut self) -> Decision {
        loop {
            let decision = self.next();
            if decision.kind != DecisionKind::Priority || self.state.stack().is_empty() {
                return decision;
            }
            self.answer(index_of(&decision, Opt::Pass).expect("pass priority"));
        }
    }

    fn life(&self) -> u8 {
        self.state.player(self.seat).life().try_into().unwrap()
    }
}

#[test]
fn a_range_offers_no_done_before_its_first_mode_and_done_first_after_it() {
    let mut game = Game::new();
    let spell = game.hand(&ONE_OR_MORE);
    game.permanent(&CREATURE_A);
    game.permanent(&LAND);
    game.cast(spell);
    assert_eq!(game.offered(), [Some(0), Some(1), Some(2)]);
    game.mode(2);
    // A mode already chosen is not offered again (CR 700.2d).
    assert_eq!(game.offered(), [None, Some(0), Some(1)]);
}

#[test]
fn a_range_spell_can_choose_one_mode() {
    let mut game = Game::new();
    let spell = game.hand(&ONE_OR_MORE);
    let creature = game.permanent(&CREATURE_A);
    let life = game.life();
    game.cast(spell);
    game.mode(2);
    game.done();
    game.resolve();
    assert_eq!(game.life(), life + 2);
    assert_eq!(game.state.object(creature).zone(), Zone::Battlefield);
}

#[test]
fn a_range_spell_can_choose_every_mode_and_stops_asking_after_the_last() {
    let mut game = Game::new();
    let spell = game.hand(&ONE_OR_MORE);
    let creature = game.permanent(&CREATURE_A);
    let land = game.permanent(&LAND);
    let life = game.life();
    game.cast(spell);
    for index in [0, 1, 2] {
        game.mode(index);
    }
    game.target(creature);
    game.target(land);
    game.resolve();
    assert_eq!(game.state.object(creature).zone(), Zone::Hand);
    assert_eq!(game.state.object(land).zone(), Zone::Graveyard);
    assert_eq!(game.life(), life + 2);
}

#[test]
fn modes_picked_out_of_order_ask_targets_and_resolve_in_printed_order() {
    let mut game = Game::new();
    let spell = game.hand(&ONE_OR_BOTH);
    let creature = game.permanent(&CREATURE_A);
    let land = game.permanent(&LAND);
    game.cast(spell);
    game.mode(1);
    game.mode(0);
    // The creature mode is printed first, so its target is asked first.
    let first = game.next();
    assert_eq!(object_index(&first, land), None);
    game.target(creature);
    game.target(land);
    let modes: Vec<_> = game
        .state
        .spell_modes(spell)
        .iter()
        .map(vellum_card::ModeIx::get)
        .collect();
    assert_eq!(modes, [0, 1]);
    game.resolve();
    assert_eq!(game.state.object(creature).zone(), Zone::Hand);
    assert_eq!(game.state.object(land).zone(), Zone::Graveyard);
}

#[test]
fn a_mode_with_no_legal_target_cannot_be_picked_and_the_other_can() {
    let mut game = Game::new();
    let spell = game.hand(&ONE_OR_BOTH);
    let land = game.permanent(&LAND);
    game.cast(spell);
    assert_eq!(game.offered(), [Some(1)]);
    game.mode(1);
    game.target(land);
    game.resolve();
    assert_eq!(game.state.object(land).zone(), Zone::Graveyard);
}

#[test]
fn a_copy_of_a_range_spell_keeps_its_modes() {
    let mut game = Game::new();
    let (spell, copy) = (game.hand(&ONE_OR_MORE), game.hand(&COPY));
    let (first, second) = (game.permanent(&CREATURE_A), game.permanent(&CREATURE_B));
    let life = game.life();
    game.cast(spell);
    game.mode(0);
    // With no land to target, no other mode is legal, so the choice ends without Done.
    game.mode(2);
    game.target(first);
    game.cast(copy);
    game.target(spell);
    let question = game.resolve();
    assert_eq!(question.kind, DecisionKind::Target);
    game.target(second);
    let copied = game.state.stack().last().unwrap().spell().unwrap().slot;
    assert_ne!(copied, spell);
    assert_eq!(
        game.state.spell_modes(copied),
        game.state.spell_modes(spell)
    );
    game.resolve();
    assert_eq!(game.state.object(first).zone(), Zone::Hand);
    assert_eq!(game.state.object(second).zone(), Zone::Hand);
    assert_eq!(game.life(), life + 4);
}

#[test]
fn the_other_mode_happens_when_one_modes_target_is_illegal() {
    let mut game = Game::new();
    let (spell, bounce) = (game.hand(&ONE_OR_BOTH), game.hand(&BOUNCE));
    let creature = game.permanent(&CREATURE_A);
    let land = game.permanent(&LAND);
    game.cast(spell);
    game.mode(0);
    game.mode(1);
    game.target(creature);
    game.target(land);
    game.cast(bounce);
    game.target(creature);
    game.resolve();
    assert_eq!(game.state.object(creature).zone(), Zone::Hand);
    assert_eq!(game.state.object(land).zone(), Zone::Graveyard);
    assert_eq!(game.state.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn check_admits_one_or_both_and_one_or_more_only() {
    assert_eq!(ONE_OR_BOTH.check(), Ok(()));
    assert_eq!(ONE_OR_MORE.check(), Ok(()));
    assert_eq!(FIVE.check(), Err(Malformed::ModeRange));
    assert_eq!(ONE_OR_TWO_OF_THREE.check(), Err(Malformed::ModeRange));
}

#[test]
fn ranges_render_one_or_both_and_one_or_more() {
    let render = |card| vellum_card::render::render_face(card, vellum_card::FaceIx::FRONT);
    assert_eq!(
        render(&ONE_OR_BOTH),
        "Choose one or both —\n\
         • Return target creature to its owner's hand.\n\
         • Put target land into its owner's graveyard."
    );
    assert!(
        render(&ONE_OR_MORE).starts_with("Choose one or more —\n"),
        "{}",
        render(&ONE_OR_MORE)
    );
}
