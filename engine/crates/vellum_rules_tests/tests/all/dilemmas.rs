//! Facing a dilemma (CR 700.17): a player does as they choose one or more modes for a spell they
//! cast, an ability they activate or a triggered ability they put on the stack. It is one dilemma
//! however many modes they choose, and none if they choose no mode or copy a modal spell.
//!
//! A witness gains its controller 10 life for each dilemma they face, and each mode gains 1 life,
//! so a life total counts both. A recount gains 1 life for each dilemma faced this turn.

use crate::Other as _;
use vellum_card::effect::build::{gain_life, target, you};
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, Cost, CostPart, Effect, Face, Filter, ManaCost, Modal,
    Mode, ModeCount, ObjectAbility, Players, Span, Tally, TargetKind, TargetSpec, Trigger,
    TurnStep, Types,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch,
    State, Step, apply, concede, next, rederive, turn,
};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

const GAIN_ONE: Mode = Mode::new(&gain_life(you(), 1), &[]);
const AIMED_ONE_TARGET: &[TargetSpec] = &[TargetSpec::creature()];
const AIMED_TWO_TARGETS: &[TargetSpec] = &[TargetSpec::exactly(
    2,
    TargetKind::Permanent,
    Filter::Types(Types::CREATURE),
)];
const AIMED_ONE_MODE: Mode = Mode::new(&gain_life(you(), 1), AIMED_ONE_TARGET);
const AIMED_TWO_MODE: Mode = Mode::new(&gain_life(you(), 1), AIMED_TWO_TARGETS);
const MODES: &[Mode] = &[GAIN_ONE, GAIN_ONE];
const AIMED_ONE_MODES: &[Mode] = &[AIMED_ONE_MODE, AIMED_ONE_MODE];
const AIMED_TWO_MODES: &[Mode] = &[AIMED_TWO_MODE, AIMED_TWO_MODE];
const PAWPRINT_MODES: &[Mode] = &[GAIN_ONE.pawprints(1), GAIN_ONE.pawprints(1)];
const CHOOSE_ONE: Modal = Modal::choose_one(MODES);

/// "Whenever you face a dilemma, you gain 10 life."
static WITNESS: CardDef = card(
    "Test Witness",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&const { Trigger::faces_dilemma(Players::You) })
                .effect(&gain_life(you(), 10)),
        ]),
);

/// "Whenever you face a dilemma, if this card is in your graveyard, you gain 100 life."
static REVENANT: CardDef = card(
    "Test Revenant",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&const { Trigger::faces_dilemma(Players::You) })
                .effect(&gain_life(you(), 100))
                .in_graveyard(),
        ]),
);

/// "You gain 1 life for each dilemma you've faced this turn."
static RECOUNT: CardDef = card(
    "Test Recount",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Tally(Players::You, Tally::DilemmasFaced, Span::ThisTurn),
        })]),
);

/// "Choose one —"
static ONE: CardDef = card(
    "Test One Mode",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::modal(&CHOOSE_ONE)]),
);

/// "Choose two —"
static TWO: CardDef = card(
    "Test Two Modes",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::modal(
            &const { Modal::choose(ModeCount::exactly(2), MODES) },
        )]),
);

/// "Choose up to two {P} worth of modes. You may choose the same mode more than once."
static UP_TO: CardDef = card(
    "Test Up To Two Modes",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::modal(
            &const { Modal::choose(ModeCount::pawprints(2), PAWPRINT_MODES).repeating() },
        )]),
);

/// "As an additional cost to cast this spell, sacrifice an enchantment. Choose one —"
static PRICED: CardDef = card(
    "Test Priced Mode",
    &Face {
        additional_cost: &[CostPart::sacrifice(Filter::Types(Types::ENCHANTMENT))],
        ..Face::EMPTY
            .cost(ManaCost::NONE)
            .types(Types::INSTANT)
            .abilities(&[Ability::modal(&CHOOSE_ONE)])
    },
);

/// "You gain 1 life." No modes.
static SOOTHE: CardDef = card(
    "Test Soothe",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))]),
);

/// "Copy target spell."
static COPY: CardDef = card(
    "Test Copy",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::CopySpell {
                spells: target(),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            })]),
);

/// "{T}: Choose one —"
static ENGINE: CardDef = card(
    "Test Modal Engine",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated_modal(Cost::TAP, &CHOOSE_ONE)]),
);

/// "When this creature enters, choose one —"
static HERALD: CardDef = card(
    "Test Modal Herald",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&CHOOSE_ONE)]),
);

/// "When this creature enters, choose one at random —"
static GAMBLER: CardDef = card(
    "Test Modal Gambler",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::ENTERS)
            .choosing(&const { Modal::choose_one_at_random(MODES) })]),
);

/// "When this creature enters, you may choose one —"
static DOUBTER: CardDef = card(
    "Test Modal Doubter",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::ENTERS)
            .choosing(&const { Modal::choose(ModeCount::ONE.or_none(), MODES) })]),
);

/// Vanilla 1/1 creature used as a target in multiplayer tests.
static BEAR: CardDef = card(
    "Test Bear",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1),
);

/// "Choose one — Target creature; you gain 1 life / ..."
static AIMED: CardDef = card(
    "Test Aimed Mode",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::modal(
            &const { Modal::choose_one(AIMED_ONE_MODES) },
        )]),
);

/// "When this creature enters, choose one — Two target creatures; you gain 1 life / ..."
static AIMED_HERALD: CardDef = card(
    "Test Aimed Herald",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::ENTERS)
            .choosing(&const { Modal::choose_one(AIMED_TWO_MODES) })]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &WITNESS,
    &RECOUNT,
    &ONE,
    &TWO,
    &UP_TO,
    &PRICED,
    &SOOTHE,
    &COPY,
    &ENGINE,
    &HERALD,
    &GAMBLER,
    &DOUBTER,
    &REVENANT,
    &BEAR,
    &AIMED,
    &AIMED_HERALD,
]);
/// The same without the witness: its cards count dilemmas and none triggers on them.
static UNWITNESSED: CardTable = CardTable::new(&[&LAND, &RECOUNT, &ONE]);

const DECK: &Decklist = &[
    (15, "Test Land"),
    (2, "Test Witness"),
    (1, "Test Revenant"),
    (4, "Test Recount"),
    (4, "Test One Mode"),
    (1, "Test Two Modes"),
    (2, "Test Up To Two Modes"),
    (1, "Test Priced Mode"),
    (1, "Test Soothe"),
    (1, "Test Copy"),
    (1, "Test Modal Engine"),
    (1, "Test Modal Herald"),
    (1, "Test Modal Gambler"),
    (1, "Test Modal Doubter"),
    (2, "Test Bear"),
    (1, "Test Aimed Mode"),
    (1, "Test Aimed Herald"),
];

/// A game with a witness on `me`'s battlefield, and that permanent.
fn witnessed() -> (Game, Seat, Seat, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let witness = g.give(me, WITNESS.name, Zone::Battlefield);
    (g, me, them, witness)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// Answers each mode decision open now with the first mode.
fn first_modes(g: &mut Game) {
    while g.current().kind == DecisionKind::Mode {
        g.pick(Opt::Number(0));
    }
}

/// Both players pass until the stack is empty, and choose the first mode of what triggers.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
        first_modes(g);
    }
}

/// `player` casts `name` from their library on their own turn, to be paid and answered next.
fn casts(g: &mut Game, player: Seat, name: &str) {
    if g.s.turn().active() != player {
        g.main(player);
    }
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
}

/// `player` casts `name` with its first modes, and it and all it triggers resolve: the life they
/// gain.
fn gained(g: &mut Game, player: Seat, name: &str) -> i64 {
    let before = life(g, player);
    casts(g, player, name);
    first_modes(g);
    settle(g);
    life(g, player) - before
}

#[test]
fn a_modal_spell_is_a_dilemma_that_resolves_before_it() {
    let (mut g, me, them, _) = witnessed();
    casts(&mut g, me, ONE.name);
    first_modes(&mut g);
    assert_eq!(g.s.stack().len(), 2);
    g.pass_both();
    assert_eq!((life(&g, me), g.s.stack().len()), (30, 1));
    settle(&mut g);
    assert_eq!((life(&g, me), life(&g, them)), (31, 20));
    assert_eq!(gained(&mut g, me, RECOUNT.name), 1);
}

#[test]
fn a_spell_without_modes_is_no_dilemma() {
    let (mut g, me, _, _) = witnessed();
    assert_eq!(gained(&mut g, me, SOOTHE.name), 1);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 0);
}

#[test]
fn two_modes_of_one_spell_are_one_dilemma() {
    let (mut g, me, _, _) = witnessed();
    assert_eq!(gained(&mut g, me, TWO.name), 12);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 1);
}

#[test]
fn choosing_no_mode_of_a_spell_is_no_dilemma() {
    let (mut g, me, _, _) = witnessed();
    casts(&mut g, me, UP_TO.name);
    g.pick(Opt::Pass);
    assert_eq!(g.s.stack().len(), 1);
    settle(&mut g);
    assert_eq!(life(&g, me), 20);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 0);
    assert_eq!(gained(&mut g, me, UP_TO.name), 12);
}

#[test]
fn choosing_no_mode_of_a_trigger_is_no_dilemma() {
    let (mut g, me, _, _) = witnessed();
    casts(&mut g, me, DOUBTER.name);
    g.pass_both();
    g.pick(Opt::Pass);
    assert!(g.s.stack().is_empty());
    assert_eq!(life(&g, me), 20);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 0);
}

#[test]
fn a_modal_activated_ability_is_a_dilemma() {
    let (mut g, me, _, _) = witnessed();
    let slot = g.give(me, ENGINE.name, Zone::Battlefield);
    g.main(me);
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    first_modes(&mut g);
    assert_eq!(g.s.stack().len(), 2);
    settle(&mut g);
    assert_eq!(life(&g, me), 31);
}

#[test]
fn a_modal_triggered_ability_is_a_dilemma_even_with_its_mode_at_random() {
    let (mut g, me, _, _) = witnessed();
    assert_eq!(gained(&mut g, me, HERALD.name), 11);
    assert_eq!(gained(&mut g, me, GAMBLER.name), 11);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 2);
}

#[test]
fn a_copy_of_a_modal_spell_is_no_dilemma() {
    let (mut g, me, _, _) = witnessed();
    casts(&mut g, me, ONE.name);
    first_modes(&mut g);
    // The dilemma's trigger resolves first, with the spell still on the stack.
    g.pass_both();
    assert_eq!(life(&g, me), 30);
    casts(&mut g, me, COPY.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 32, "the spell and its copy each gained 1");
    assert_eq!(gained(&mut g, me, RECOUNT.name), 1);
}

#[test]
fn an_opponents_dilemma_is_theirs_alone() {
    let (mut g, me, them, _) = witnessed();
    assert_eq!(gained(&mut g, them, ONE.name), 1);
    assert_eq!(life(&g, me), 20);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 0);
    assert_eq!(gained(&mut g, them, RECOUNT.name), 1);
}

#[test]
fn a_witness_sacrificed_for_the_spell_saw_the_dilemma() {
    let (mut g, me, _, witness) = witnessed();
    assert_eq!(gained(&mut g, me, PRICED.name), 11);
    assert_eq!(g.s.object(witness).zone(), Zone::Graveyard);
}

#[test]
fn an_ability_that_works_in_a_graveyard_triggers_there_alone() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let revenant = g.give(me, REVENANT.name, Zone::Battlefield);
    assert_eq!(gained(&mut g, me, ONE.name), 1);
    // The modes are chosen before the costs are paid (see CR 601.2b and CR 601.2h), so the card
    // was not yet in the graveyard as its controller faced the dilemma it is sacrificed for.
    assert_eq!(gained(&mut g, me, PRICED.name), 1);
    assert_eq!(g.s.object(revenant).zone(), Zone::Graveyard);
    assert_eq!(gained(&mut g, me, TWO.name), 102);
    assert_eq!(gained(&mut g, me, SOOTHE.name), 1);
    assert_eq!(gained(&mut g, them, ONE.name), 1);
    assert_eq!(life(&g, me), 125);
}

#[test]
fn two_witnesses_each_trigger_once() {
    let (mut g, me, _, _) = witnessed();
    g.give(me, WITNESS.name, Zone::Battlefield);
    assert_eq!(gained(&mut g, me, ONE.name), 21);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 1);
}

#[test]
fn dilemmas_are_counted_for_the_turn_without_a_witness() {
    const DECK: &Decklist = &[(30, "Test Land"), (4, "Test Recount"), (4, "Test One Mode")];
    let mut g = Game::with(&UNWITNESSED, DECK, Profile::EXACT);
    let me = g.me;
    assert_eq!(gained(&mut g, me, ONE.name), 1);
    assert_eq!(gained(&mut g, me, ONE.name), 1);
    assert_eq!(gained(&mut g, me, RECOUNT.name), 2);
    g.at(me, TurnStep::End);
    turn::end_step(&mut g.s, &g.t, &mut g.x.events).unwrap();
    turn::begin_turn(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.set_cleanup_check(false);
    g.main(me.other());
    assert_eq!(gained(&mut g, me, RECOUNT.name), 0);
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
}

type LargeSlot = <Large as crate::facade::Layout>::Slot;

fn pod_place(
    s: &mut State<Large>,
    t: &GameTable,
    owner: Seat,
    name: &str,
    zone: Zone,
) -> LargeSlot {
    let cards = s.zone(ZoneKey::Of(owner, Zone::Library)) | s.zone(ZoneKey::Of(owner, Zone::Hand));
    let slot = crate::fixture_slots(cards)
        .find(|&slot| s.definition_name(t, slot) == name)
        .expect("a card of that name");
    s.board().place(slot, zone).unwrap();
    rederive(s, t).unwrap();
    slot
}

/// Three-player `Large` game at `P0`'s precombat main phase with `WITNESS` on `P0`'s battlefield.
fn three_player_witnessed() -> (GameTable, State<Large>, Scratch<Large>) {
    let decks = vec![DECK; 3];
    let sideboards: Vec<&Decklist> = vec![&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    pod_place(&mut s, &t, Seat::P0, WITNESS.name, Zone::Battlefield);
    (t, s, Scratch::new())
}

fn pod_cast(slot: LargeSlot) -> Opt<Large> {
    Opt::cast(
        slot,
        vellum_card::FaceIx::default(),
        vellum_card::Castings::default(),
    )
}

fn pod_pick(s: &mut State<Large>, t: &GameTable, x: &mut Scratch<Large>, opt: Opt<Large>) {
    let Step::Decide(d) = next(s, t, x, &mut Replay) else {
        panic!("expected a decision");
    };
    let choice = if let Opt::Object(slot) = opt
        && let Some(pos) = d.object_candidates().position(|o| o == slot)
    {
        Choice::at(pos)
    } else {
        d.candidates.options().position(|o| o == opt).map_or_else(
            || {
                let opts: Vec<_> = d.candidates.options().collect();
                panic!("missing {opt:?} in {:?} ({opts:?})", d.kind);
            },
            Choice::at,
        )
    };
    apply(s, t, x, &mut Replay, choice);
}

fn pod_settle(s: &mut State<Large>, t: &GameTable, x: &mut Scratch<Large>) {
    while !s.stack().is_empty() || !s.triggers().is_empty() {
        let Step::Decide(d) = next(s, t, x, &mut Replay) else {
            panic!("expected a decision");
        };
        let choice = match d.kind {
            DecisionKind::Mode => d
                .candidates
                .options()
                .position(|o| o == Opt::Number(0))
                .map(Choice::at)
                .expect("mode 0"),
            DecisionKind::Target => Choice::at(0),
            _ => d
                .candidates
                .options()
                .position(|o| o == Opt::Pass)
                .map_or_else(|| panic!("missing Pass in {:?}", d.kind), Choice::at),
        };
        apply(s, t, x, &mut Replay, choice);
    }
}

#[test]
fn a_taken_back_modal_spell_leaves_no_dilemma() {
    let (t, mut s, mut x) = three_player_witnessed();
    // Two distinct creatures under P1 so the target choice is asked rather than settled silently.
    pod_place(&mut s, &t, Seat::P1, BEAR.name, Zone::Battlefield);
    pod_place(&mut s, &t, Seat::P1, DOUBTER.name, Zone::Battlefield);
    let aimed = pod_place(&mut s, &t, Seat::P0, AIMED.name, Zone::Hand);

    pod_pick(&mut s, &t, &mut x, pod_cast(aimed));
    pod_pick(&mut s, &t, &mut x, Opt::Number(0));
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected target decision");
    };
    assert_eq!(d.kind, DecisionKind::Target);

    // P1 leaves with the only creatures, so the unfinished spell goes back to P0's hand.
    concede(&mut s, &t, &mut x, Seat::P1);
    assert_eq!(s.object(aimed).zone(), Zone::Hand);
    assert!(s.stack().is_empty());
    assert!(s.triggers().is_empty());
    assert_eq!(s.player(Seat::P0).life(), 20);

    // Recount confirms no dilemma was counted for the turn.
    let recount = pod_place(&mut s, &t, Seat::P0, RECOUNT.name, Zone::Hand);
    pod_pick(&mut s, &t, &mut x, pod_cast(recount));
    pod_settle(&mut s, &t, &mut x);
    assert_eq!(s.player(Seat::P0).life(), 20);
    assert_eq!(s.check_invariants(&t), Ok(()));
}

#[test]
fn a_modal_trigger_put_back_on_the_stack_is_one_dilemma() {
    let (t, mut s, mut x) = three_player_witnessed();
    let p1_bear = pod_place(&mut s, &t, Seat::P1, BEAR.name, Zone::Battlefield);
    pod_place(&mut s, &t, Seat::P2, BEAR.name, Zone::Battlefield);
    let herald = pod_place(&mut s, &t, Seat::P0, AIMED_HERALD.name, Zone::Hand);

    pod_pick(&mut s, &t, &mut x, pod_cast(herald));
    // Resolve the creature spell so its modal enters trigger goes on the stack.
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("expected a decision");
        };
        if d.kind != DecisionKind::Priority {
            assert_eq!(d.kind, DecisionKind::Mode);
            break;
        }
        let pass = d
            .candidates
            .options()
            .position(|o| o == Opt::Pass)
            .map(Choice::at)
            .expect("pass option");
        apply(&mut s, &t, &mut x, &mut Replay, pass);
    }
    pod_pick(&mut s, &t, &mut x, Opt::Number(0));
    // Target P1's creature first; while choosing the second target, P1 leaves.
    pod_pick(&mut s, &t, &mut x, Opt::Object(p1_bear));
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected second target decision");
    };
    assert_eq!(d.kind, DecisionKind::Target);

    concede(&mut s, &t, &mut x, Seat::P1);
    assert_eq!(
        s.counted(
            &t,
            vellum_kernel::state::Count::DilemmasFaced,
            Span::ThisTurn,
            Seat::P0
        ),
        0,
        "after concede"
    );
    // The trigger is put back on the stack and chooses its mode anew, dropping the first dilemma.
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected mode decision");
    };
    assert_eq!(d.kind, DecisionKind::Mode);
    let recount = pod_place(&mut s, &t, Seat::P0, RECOUNT.name, Zone::Hand);
    pod_pick(&mut s, &t, &mut x, Opt::Number(0));
    // With two creatures left (herald and p2_bear), the targets settle automatically.
    pod_settle(&mut s, &t, &mut x);
    // One witness trigger (+10) and one mode resolution (+1), not two witness triggers.
    assert_eq!(s.player(Seat::P0).life(), 31);

    pod_pick(&mut s, &t, &mut x, pod_cast(recount));
    pod_settle(&mut s, &t, &mut x);
    assert_eq!(s.player(Seat::P0).life(), 32);
    assert_eq!(s.check_invariants(&t), Ok(()));
}
