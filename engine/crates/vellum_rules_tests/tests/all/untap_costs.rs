//! Costs with the untap symbol ([CR 107.6]): "The untap symbol in an activation cost means
//! 'Untap this permanent.' A permanent that's already untapped can't be untapped again to pay
//! the cost. A creature's activated ability with the untap symbol in its activation cost can't
//! be activated unless the creature has been under its controller's control continuously since
//! their most recent turn began." A mana ability with {Q} is planned by the mana solver while
//! its source is tapped, and the reference payer, which plays every sequence of mana abilities,
//! agrees.
//!
//! [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076

use vellum_card::effect::build::{gain_life, you};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{
    Ability, CardDef, Cost, CostPart, Effect, Face, Keywords, ManaCost, ManaSet, ObjectAbility,
    Trigger, Types,
};
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile, reference};

const GAIN: Effect = gain_life(you(), 1);
static UNTAP: Cost = Cost::of_parts(&[CostPart::UNTAP]);

/// "{Q}: You gain 1 life. / Whenever this creature becomes untapped, you gain 10 life."
static SEER: CardDef = vellum_card::definition::card(
    "Test Untapper",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::activated(UNTAP).effect(&GAIN),
            Ability::triggered(&Trigger::BECOMES_UNTAPPED).effect(&gain_life(you(), 10)),
        ],
        ..Face::EMPTY
    }],
);

/// "Haste / {Q}: You gain 1 life."
static HASTY: CardDef = vellum_card::definition::card(
    "Test Hasty Untapper",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        keywords: Keywords::HASTE,
        abilities: &[Ability::activated(UNTAP).effect(&GAIN)],
        ..Face::EMPTY
    }],
);

/// An artifact with "{Q}: You gain 1 life."
static RELIC: CardDef = vellum_card::definition::card(
    "Test Untap Relic",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(UNTAP).effect(&GAIN)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 artifact creature with "{2}, {Q}: Add one mana of any color.", as Pili-Pala.
static SCARECROW: CardDef = vellum_card::definition::card(
    "Test Scarecrow",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of(vellum_card::mana("{2}"), &[CostPart::UNTAP]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Both ways of making mana are on the same permanent.
#[test]
fn untap_costs_at_priority_require_a_tapped_source_even_with_another_mana_ability() {
    static SOURCE: CardDef = vellum_card::card(
        "Test Mana Artifact",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::mana(
                Cost::of(vellum_card::mana("{2}"), &[CostPart::UNTAP]),
                ManaSet::any_color(1),
            ),
            Ability::mana(Cost::TAP, ManaSet::one(vellum_card::ManaColor::White)),
        ])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &SOURCE]);
    let mut g = Game::with(&TABLE, &[(20, LAND.name), (1, SOURCE.name)], Profile::EXACT);
    let source = g.give(g.me, SOURCE.name, Zone::Battlefield);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    for tapped in [false, true] {
        g.s.board().set_tapped(source, tapped);
        g.current();
        let mut options = vellum_kernel::fixed::Fixed::new();
        mana::standalone_options(&g.s, &g.t, g.me, &mut options);
        assert_eq!(options.as_slice().contains(&activate(source)), tapped);
    }
}

/// "{1}{W}, {Q}: Tap target creature.", as Silkbind Faerie.
static BINDER: CardDef = vellum_card::definition::card(
    "Test Binder",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(3),
        abilities: &[
            Ability::activated(Cost::of(vellum_card::mana("{1}{W}"), &[CostPart::UNTAP]))
                .target(&vellum_card::target::TargetSpec::creature())
                .effect(&Effect::Tap(vellum_card::effect::build::target())),
        ],
        ..Face::EMPTY
    }],
);

/// A blue sorcery that costs {U}.
static BLUE: CardDef = vellum_card::definition::card(
    "Test Blue",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{U}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &SEER, &HASTY, &RELIC, &SCARECROW, &BLUE, &BINDER]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Untapper"),
    (2, "Test Hasty Untapper"),
    (2, "Test Untap Relic"),
    (2, "Test Scarecrow"),
    (2, "Test Blue"),
    (2, "Test Binder"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    super::cast::index_of(&d, opt).is_some()
}

#[test]
fn an_untapped_permanent_cannot_pay_q() {
    let mut g = game();
    let seer = g.give(g.me, SEER.name, Zone::Battlefield);
    let relic = g.give(g.me, RELIC.name, Zone::Battlefield);
    assert!(!offered(&mut g, activate(seer)));
    assert!(!offered(&mut g, activate(relic)));
}

/// A creature with summoning sickness can't untap for {Q}, unless it has haste. An artifact
/// that is no creature never has summoning sickness that matters.
#[test]
fn summoning_sickness_stops_q_on_a_creature_without_haste() {
    let mut g = game();
    let seer = g.give(g.me, SEER.name, Zone::Battlefield);
    let hasty = g.give(g.me, HASTY.name, Zone::Battlefield);
    let relic = g.give(g.me, RELIC.name, Zone::Battlefield);
    for slot in [seer, hasty, relic] {
        let mut board = g.s.board();
        board.set_tapped(slot, true);
        board.set_sick(slot, true);
    }
    assert!(!offered(&mut g, activate(seer)));
    assert!(offered(&mut g, activate(hasty)));
    assert!(offered(&mut g, activate(relic)));
    g.s.board().set_sick(seer, false);
    assert!(offered(&mut g, activate(seer)));
}

/// Paying {Q} untaps the permanent as any untap does, so "whenever this creature becomes
/// untapped" triggers, and the ability resolves.
#[test]
fn paying_q_untaps_and_triggers_a_becomes_untapped_ability() {
    let mut g = game();
    let seer = g.give(g.me, SEER.name, Zone::Battlefield);
    g.s.board().set_tapped(seer, true);
    let life = g.s.player(g.me).life();
    g.pick(activate(seer));
    assert!(!g.s.object(seer).is_tapped());
    // The activated ability and the trigger it caused.
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 11);
}

/// Whether the solver finds a plan for `cost`, having checked that the reference payer agrees.
fn payable(g: &mut Game, cost: ManaCost) -> bool {
    g.current();
    let plans = mana::plans(
        &g.s,
        &g.t,
        &mut Sink::off(),
        g.me,
        cost,
        Bitboard::EMPTY,
        false,
        Paying::NOTHING,
    )
    .unwrap();
    let found = !plans.is_empty();
    assert_eq!(
        reference::reference_sequences(&g.s, &g.t, g.me, cost),
        Some(found),
        "{cost:?}"
    );
    found
}

/// A tapped Pili-Pala pays the colored part of a spell's cost, with two lands paying its {2},
/// and is untapped by it. Untapped or summoning sick, it pays nothing.
#[test]
fn a_tapped_q_mana_source_pays_the_colored_part_of_a_spell() {
    let blue = vellum_card::mana("{U}");
    let mut g = game();
    let scarecrow = g.give(g.me, SCARECROW.name, Zone::Battlefield);
    let lands = [
        g.give(g.me, LAND.name, Zone::Battlefield),
        g.give(g.me, LAND.name, Zone::Battlefield),
    ];
    assert!(!payable(&mut g, blue), "an untapped source can't pay {{Q}}");
    g.s.board().set_tapped(scarecrow, true);
    g.s.board().set_sick(scarecrow, true);
    assert!(
        !payable(&mut g, blue),
        "a summoning-sick creature can't pay {{Q}}"
    );
    g.s.board().set_sick(scarecrow, false);
    assert!(payable(&mut g, blue));
    assert!(!payable(&mut g, vellum_card::mana("{U}{U}")));
    let spell = g.give(g.me, BLUE.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert!(!g.s.object(scarecrow).is_tapped());
    assert!(lands.iter().all(|&land| g.s.object(land).is_tapped()));
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
}

/// An ability with a mana cost, {Q} and a target: in the opponent's turn, the tapped creature
/// untaps, two lands pay its mana, and its target becomes tapped once it resolves.
#[test]
fn q_with_mana_and_a_target_untaps_in_the_opponents_turn() {
    let mut g = game();
    let binder = g.give(g.me, BINDER.name, Zone::Battlefield);
    let lands = [
        g.give(g.me, LAND.name, Zone::Battlefield),
        g.give(g.me, LAND.name, Zone::Battlefield),
    ];
    let victim = g.give(g.them, SEER.name, Zone::Battlefield);
    g.s.board().set_tapped(binder, true);
    g.main(g.them);
    g.choose(crate::facade::Choice(0));
    g.pick(activate(binder));
    if g.current().kind == crate::facade::DecisionKind::Target {
        g.pick_object(victim);
    }
    assert_eq!(g.s.stack().len(), 1, "{:?}", g.current());
    assert!(!g.s.object(binder).is_tapped());
    assert!(lands.iter().all(|&land| g.s.object(land).is_tapped()));
    g.pass_both();
    assert!(g.s.object(victim).is_tapped());
}
