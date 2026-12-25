//! Payments with outlets: mana abilities whose cost sacrifices or taps a permanent their
//! controller chooses. On seeded boards of outlets, artifacts, creatures and lands, some of them
//! tapped and some with a mana ability that has a mana price or the untap symbol {Q}, with an
//! artifact outlet that taps itself and another artifact, charge counters to remove for mana, and
//! an effect that doubles tapped mana (as Mana Reflection), whether a cost can be paid agrees with
//! the brute force over every sequence of mana abilities, and every sequence of the options a
//! payment offers ends with the spell cast, under each payment mode.

use super::LAND;
use super::cast::ISLAND;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{
    Ability, CardDef, Chosen, Cost, CostAction, CostPart, Face, LayerSpec, ManaColor, ManaCost,
    ManaSet, Measure, Modification, Types,
};
use crate::facade::replacement::event::Sink;
use crate::facade::rng::SplitMix64;
use crate::facade::state::{ManaPool, Zone};
use crate::facade::{
    CardTable, Choice, DecisionKind, Opt, Payment, Profile, Replay, Scratch, State,
};
use crate::facade::{GameTable, mana};
use vellum_card::Filter;
use vellum_card::prelude::{creature_you_control, permanents};

mod couples;
mod evidence;
mod foragers;
mod given;
mod manual;

/// "Sacrifice an artifact: Add {C}{C}."
static SAC_ARTIFACT: CardDef = CardDef {
    name: "Outlet Ironworks",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))]),
            ManaSet::of(ManaColor::Colorless, 2),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Sacrifice a creature: Add one mana of any color."
pub(super) static SAC_CREATURE: CardDef = CardDef {
    name: "Outlet Altar",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}, Tap an untapped creature you control: Add one mana of any color."
pub(super) static TAP_CREATURE: CardDef = CardDef {
    name: "Outlet Drum",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                        measure: Measure::Count(1),
                        other: false,
                    },
                ),
            ]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}, Tap an untapped artifact you control: Add one mana of any color.", an artifact that
/// can't be its own second artifact, as Heap Gate can't be its own Gate (CR 118.3).
pub(super) static SELF_TAP: CardDef = CardDef {
    name: "Outlet Gatehouse",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::ARTIFACT),
                        measure: Measure::Count(1),
                        other: false,
                    },
                ),
            ]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}: Add {C}{C}.", an artifact.
static ROCK: CardDef = CardDef {
    name: "Outlet Rock",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}, Sacrifice this artifact: Add one mana of any color."
static PETAL: CardDef = CardDef {
    name: "Outlet Petal",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::This(CostAction::Sacrifice)]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An artifact with no ability.
static TRINKET: CardDef = CardDef {
    name: "Outlet Trinket",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 0/2 artifact creature.
static THOPTER: CardDef = CardDef {
    name: "Outlet Thopter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(0),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 0/1 creature with "Sacrifice this creature: Add {C}.", as an Eldrazi Spawn token.
pub(super) static SPAWN: CardDef = CardDef {
    name: "Outlet Spawn",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::This(CostAction::Sacrifice)]),
            ManaSet::of(ManaColor::Colorless, 1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A creature with "{T}: Add {G}."
static ELF: CardDef = CardDef {
    name: "Outlet Elf",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A creature with "{2}, {T}: Add one mana of any color."
pub(super) static PRICED_CREATURE: CardDef = CardDef {
    name: "Outlet Lamplighter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of(vellum_card::mana("{2}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Sorceries of the costs the boards are asked to pay.
static SPELL_3: CardDef = CardDef {
    name: "Outlet Spell 3",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{3}"),
        types: Types::SORCERY,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static SPELL_5: CardDef = CardDef {
    name: "Outlet Spell 5",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{5}"),
        types: Types::SORCERY,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static SPELL_2U: CardDef = CardDef {
    name: "Outlet Spell 2U",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{2}{U}"),
        types: Types::SORCERY,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static SPELL_1GW: CardDef = CardDef {
    name: "Outlet Spell 1GW",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{1}{G}{W}"),
        types: Types::SORCERY,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ISLAND,
    &SAC_ARTIFACT,
    &SAC_CREATURE,
    &TAP_CREATURE,
    &ROCK,
    &PETAL,
    &TRINKET,
    &THOPTER,
    &ELF,
    &SPAWN,
    &PRICED_CREATURE,
    &UNTAP_CREATURE,
    &SELF_TAP,
    &TAP_ARTIFACT,
    &PRISM,
    &REFLECTION,
    &RITE,
    &SPELL_3,
    &SPELL_5,
    &SPELL_2U,
    &SPELL_1GW,
]);

const OUTLETS: [&str; 5] = [
    "Outlet Ironworks",
    "Outlet Altar",
    "Outlet Drum",
    "Outlet Gatehouse",
    "Outlet Artificer",
];
const OTHERS: [&str; 13] = [
    "Test Land",
    "Test Island",
    "Outlet Rock",
    "Outlet Petal",
    "Outlet Trinket",
    "Outlet Thopter",
    "Outlet Elf",
    "Outlet Spawn",
    "Outlet Lamplighter",
    "Outlet Scarecrow",
    "Outlet Prism",
    "Outlet Reflection",
    "Outlet Rite",
];
const SPELLS: [&str; 4] = [
    "Outlet Spell 3",
    "Outlet Spell 5",
    "Outlet Spell 2U",
    "Outlet Spell 1GW",
];

fn table() -> GameTable {
    let deck: &[(u8, &str)] = &[
        (3, "Test Land"),
        (3, "Test Island"),
        (2, "Outlet Ironworks"),
        (2, "Outlet Altar"),
        (2, "Outlet Drum"),
        (3, "Outlet Rock"),
        (3, "Outlet Petal"),
        (3, "Outlet Trinket"),
        (3, "Outlet Thopter"),
        (3, "Outlet Elf"),
        (3, "Outlet Spawn"),
        (3, "Outlet Lamplighter"),
        (3, "Outlet Scarecrow"),
        (2, "Outlet Gatehouse"),
        (2, "Outlet Artificer"),
        (3, "Outlet Prism"),
        (2, "Outlet Reflection"),
        (2, "Outlet Rite"),
        (3, "Outlet Spell 3"),
        (3, "Outlet Spell 5"),
        (3, "Outlet Spell 2U"),
        (3, "Outlet Spell 1GW"),
    ];
    GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        [deck, deck],
    )
    .unwrap()
}

/// Moves a card of `name` from `player`'s library to `zone`, if one is left.
fn place(
    t: &GameTable,
    s: &mut State,
    player: crate::facade::Seat,
    name: &str,
    zone: Zone,
) -> Option<crate::facade::ids::Slot> {
    let &slot = (s.library(player).iter()).find(|&&slot| s.definition_name(t, slot) == name)?;
    s.board().place(slot, zone).unwrap();
    Some(slot)
}

/// Puts a card of `name` onto `player`'s battlefield, tapped one time in four, a Prism with zero
/// to two charge counters, and records it in `placed`.
fn place_permanent(
    t: &GameTable,
    s: &mut State,
    rng: &mut SplitMix64,
    player: crate::facade::Seat,
    name: &'static str,
    placed: &mut Vec<String>,
) {
    let Some(slot) = place(t, s, player, name, Zone::Battlefield) else {
        return;
    };
    let mut label = name.to_owned();
    if name == PRISM.name {
        let charge = [0, 1, 2][rng.below(3) as usize];
        (s.board())
            .set_counters(slot, crate::facade::state::CounterKind::Charge, charge)
            .unwrap();
        label = format!("{label} ({charge} charge)");
    }
    if rng.below(4) == 0 {
        s.board().set_tapped(slot, true);
        label = format!("{label} (tapped)");
    }
    placed.push(label);
}

/// Plays every sequence of answers from the decision now, a spell's cast under way, until the
/// caster has priority again: each ends with the spell cast, gone from its owner's hand (and,
/// with no one to respond, resolved), at most `leaves` of them.
///
/// A sequence that comes back to a position it already passed through (`State::canonical_hash`,
/// which leaves out the turn's count of decisions) is a loop of mana abilities the player may
/// repeat as often as they like, and it is not followed again. Outlet Artificer
/// tapping Outlet Scarecrow for {U}, then the Scarecrow paying {2} and untapping itself for one
/// mana, is such a loop: it spends two mana and makes two. A sequence longer than `MAX_ANSWERS`
/// that repeats no state fails as a payment that never ends, rather than overflowing the stack.
/// Key for deduplicating final board and mana-pool outcomes checked by [`OutcomeCheck`].
type OutcomeKey = (Vec<(u8, u8)>, [u8; 6]);

pub(super) struct OutcomeCheck<'a> {
    pub(super) before: &'a State,
    pub(super) player: crate::facade::Seat,
    pub(super) cost: ManaCost,
    pub(super) paying: mana::Paying,
    pub(super) verified: std::collections::BTreeSet<OutcomeKey>,
}

impl<'a> OutcomeCheck<'a> {
    pub(super) fn new(
        before: &'a State,
        player: crate::facade::Seat,
        cost: ManaCost,
        paying: mana::Paying,
    ) -> Self {
        Self {
            before,
            player,
            cost,
            paying,
            verified: std::collections::BTreeSet::new(),
        }
    }

    fn key(&self, after: &State) -> OutcomeKey {
        let perms = self
            .before
            .battlefield()
            .iter()
            .filter(|&&slot| self.before.controller(slot) == self.player)
            .map(|&slot| {
                let status = if after.object(slot).zone() == Zone::Battlefield {
                    u8::from(after.object(slot).is_tapped())
                } else {
                    2
                };
                let charge = after.counters_of(slot, crate::facade::state::CounterKind::Charge);
                (status, charge)
            })
            .collect();
        (perms, after.player(self.player).mana().amounts())
    }
}

pub(super) fn every_sequence_casts(
    t: &GameTable,
    s: &State,
    card: crate::facade::ids::Slot,
    ctx: &str,
    leaves: &mut usize,
    outcome: Option<&mut OutcomeCheck<'_>>,
) {
    let mut outcome = outcome;
    let mut seen = std::collections::BTreeSet::new();
    sequences_from(
        t,
        s,
        card,
        ctx,
        leaves,
        &mut Vec::new(),
        &mut seen,
        &mut outcome,
    );
}

/// More answers than one payment takes on these boards: a mana ability, its color and its chosen
/// permanent for each permanent, of the 30 creatures of the largest board.
const MAX_ANSWERS: usize = 200;

#[allow(clippy::too_many_arguments)]
fn sequences_from(
    t: &GameTable,
    s: &State,
    card: crate::facade::ids::Slot,
    ctx: &str,
    leaves: &mut usize,
    path: &mut Vec<u64>,
    seen: &mut std::collections::BTreeSet<u64>,
    outcome: &mut Option<&mut OutcomeCheck<'_>>,
) {
    assert!(
        path.len() <= MAX_ANSWERS,
        "a payment asked more than {MAX_ANSWERS} questions without ending: {ctx}"
    );
    let mut s = *s;
    let d = super::decide(t, &mut s);
    let position = s.canonical_hash();
    if path.contains(&position) || !seen.insert(position) {
        return;
    }
    if d.kind == DecisionKind::Priority {
        assert_ne!(
            s.object(card).zone(),
            Zone::Hand,
            "the spell is not cast: {ctx}"
        );
        if let Some(check) = outcome.as_deref_mut()
            && check.verified.insert(check.key(&s))
        {
            let valid = crate::facade::reference::reference_outlet_outcome(
                check.before,
                &s,
                t,
                check.player,
                check.cost,
                check.paying,
            )
            .expect("the brute force reads the board");
            assert!(
                valid,
                "final pool {:?} and board state do not match any legal reference payment sequence for {:?}: {ctx}",
                s.player(check.player).mana().amounts(),
                check.cost,
            );
        }
        *leaves = leaves.saturating_sub(1);
        return;
    }
    assert!(!d.is_empty(), "a payment question with no answer: {ctx}");
    path.push(position);
    for i in 0..d.len() {
        if *leaves == 0 {
            return;
        }
        let mut next = s;
        crate::facade::apply(
            &mut next,
            t,
            &mut Scratch::new(),
            &mut Replay,
            Choice(i as u16),
        );
        sequences_from(t, &next, card, ctx, leaves, path, seen, outcome);
    }
    path.pop();
}

/// On 200 seeded boards of outlets, artifacts, creatures and lands, some tapped, `rich::pays` (through
/// `Funds::pays_for` and `mana::payable`) agrees with the brute force over every sequence of
/// mana abilities, a spell is offered exactly when it can be paid, and every sequence of the
/// options its payment offers ends with it cast, under each of the three payment modes.
#[test]
#[allow(clippy::too_many_lines)]
fn outlet_payments_agree_with_the_reference_on_200_seeded_boards() {
    let t = table();
    let mut rng = SplitMix64::new(0x0071_E7ED);
    let mut payable = 0;
    let mut checked_outcomes = 0;
    let mut through_outlets = 0;
    let mut tapped_untappers = 0;
    let mut reflected = 0;
    let mut charged = 0;
    let mut gatehouses = 0;
    let mut rites = 0;
    for board in 0..200 {
        let mut s = State::new(&t, board + 1, Profile::EXACT).unwrap();
        super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        let mut placed = Vec::new();
        for _ in 0..=rng.below(2) {
            let name = OUTLETS[rng.below(OUTLETS.len() as u64) as usize];
            place_permanent(&t, &mut s, &mut rng, p, name, &mut placed);
        }
        for _ in 0..rng.below(6) {
            let name = OTHERS[rng.below(OTHERS.len() as u64) as usize];
            place_permanent(&t, &mut s, &mut rng, p, name, &mut placed);
        }
        tapped_untappers += usize::from(placed.iter().any(|n| n == "Outlet Scarecrow (tapped)"));
        reflected += usize::from(placed.iter().any(|n| n.starts_with(REFLECTION.name)));
        charged += usize::from(
            placed
                .iter()
                .any(|n| n.starts_with("Outlet Prism (1") || n.starts_with("Outlet Prism (2")),
        );
        gatehouses += usize::from(placed.iter().any(|n| n.starts_with(SELF_TAP.name)));
        rites += usize::from(placed.iter().any(|n| n.starts_with(RITE.name)));
        let spell = SPELLS[rng.below(SPELLS.len() as u64) as usize];
        place(&t, &mut s, p, spell, Zone::Hand);
        let mut pool = ManaPool::default();
        pool[ManaColor::Colorless] = rng.below(2) as u8;
        s.board().set_mana(p, pool);
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        let ctx = format!(
            "board {board}: {placed:?}, {spell}, pool {:?}",
            pool.amounts()
        );
        let funds = mana::Funds::of(&s, &t, p).unwrap();
        let none = Bitboard::EMPTY;
        let nothing = mana::Paying::NOTHING;
        for cost in ["{1}", "{3}", "{5}", "{2}{U}", "{1}{G}{W}", "{W}{W}", "{6}"] {
            let cost: ManaCost = vellum_card::mana(cost);
            let expected = crate::facade::reference::reference_outlets(&s, &t, p, cost, nothing)
                .expect("the brute force reads the board");
            assert_eq!(
                funds.pays_for(&s, &t, cost, none, nothing),
                expected,
                "Funds::pays_for disagrees for {cost:?}: {ctx}"
            );
            assert_eq!(
                mana::payable(&s, &t, p, cost, none, nothing).unwrap(),
                expected,
                "mana::payable disagrees for {cost:?}: {ctx}"
            );
            let plain = !mana::plans(&s, &t, &mut Sink::off(), p, cost, none, false, nothing)
                .unwrap()
                .is_empty();
            through_outlets += usize::from(expected && !plain);
        }
        let hand = s.hand_by_definition(p);
        let card = *hand
            .iter()
            .find(|&&slot| s.definition_name(&t, slot) == spell)
            .unwrap();
        let cost = s.card_def(&t, card).unwrap().front().cost;
        let expected =
            crate::facade::reference::reference_outlets(&s, &t, p, cost, nothing).unwrap();
        let before = s;
        let mut outcome = OutcomeCheck::new(&before, p, cost, nothing);
        for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
            let mut s = before;
            s.set_profile(Profile {
                payment,
                ..Profile::EXACT
            });
            let d = super::decide(&t, &mut s);
            let offer = (0..d.len()).find(|&i| {
                matches!(d.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { slot, .. }) if slot == card)
            });
            assert_eq!(
                offer.is_some(),
                expected,
                "the spell is offered as it is payable under {payment:?}: {ctx}"
            );
            let Some(i) = offer else { continue };
            payable += 1;
            crate::facade::apply(
                &mut s,
                &t,
                &mut Scratch::new(),
                &mut Replay,
                Choice(i as u16),
            );
            let mut leaves = 200;
            let ctx = format!("{payment:?}, {ctx}");
            let play = std::thread::Builder::new().stack_size(SEQUENCE_STACK);
            std::thread::scope(|scope| {
                (play.spawn_scoped(scope, || {
                    every_sequence_casts(&t, &s, card, &ctx, &mut leaves, Some(&mut outcome));
                }))
                .unwrap()
                .join()
                .unwrap();
            });
        }
        checked_outcomes += outcome.verified.len();
    }
    assert!(
        payable > 60,
        "too few boards could cast their spell: {payable}"
    );
    assert!(
        checked_outcomes > 60,
        "too few final pools were checked against the reference: {checked_outcomes}"
    );
    assert!(
        through_outlets > 60,
        "too few costs needed an outlet: {through_outlets}"
    );
    assert!(
        tapped_untappers > 5,
        "too few boards had a tapped Scarecrow to untap with {{Q}}: {tapped_untappers}"
    );
    assert!(
        reflected > 5,
        "too few boards had a Reflection doubling tapped mana: {reflected}"
    );
    assert!(charged > 5, "too few boards had a charged Prism: {charged}");
    assert!(
        gatehouses > 10,
        "too few boards had a Gatehouse, which can't tap itself twice: {gatehouses}"
    );
    assert!(
        rites > 5,
        "too few boards had a Cryptolith Rite-shaped grant: {rites}"
    );
}

/// "As an additional cost to cast this spell, sacrifice a creature." A sorcery of {2}{G}{G}.
static OFFERING: CardDef = CardDef {
    name: "Outlet Offering",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: vellum_card::mana("{2}{G}{G}"),
        types: Types::SORCERY,
        additional_cost: &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static OFFERING_CARDS: CardTable = CardTable::new(&[&SAC_CREATURE, &THOPTER, &ELF, &OFFERING]);

/// The stack of the thread that checks whether the spell can be cast: what a search thread had,
/// a spawned thread's 2 MiB, is the stack a check of the cost that recursed once for each
/// creature overflowed. Here half of it, so the test does not depend on how big a frame is.
const CHECK_STACK: usize = 1 << 20;

/// The stack of the thread that plays every sequence of answers, which holds a state for each.
const SEQUENCE_STACK: usize = 64 << 20;

/// A spell that sacrifices a creature as it is cast, whose second {G} only Outlet Altar can
/// make, beside 30 creatures: it is offered, and every sequence of the options its payment
/// offers ends with it cast, never a payment question with no answer. The check of its cost
/// once tried each activation's first color, white, first; white kept the rest payable while
/// a creature was left, so the check took all 30, a level of recursion each, before green, and
/// overflowed a search thread's stack.
#[test]
fn a_sacrifice_cost_spell_pays_green_through_an_outlet_beside_many_creatures() {
    let deck: &[(u8, &str)] = &[
        (1, "Outlet Altar"),
        (1, "Outlet Elf"),
        (30, "Outlet Thopter"),
        (1, "Outlet Offering"),
    ];
    let t = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &OFFERING_CARDS,
        [deck, deck],
    )
    .unwrap();
    for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
        let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
        super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        // Every card of the deck from the library and the opening hand: the spell to the hand,
        // the rest to the battlefield.
        let cards: Vec<_> = (s.library(p).iter().copied())
            .chain(s.hand_by_definition(p).iter().copied())
            .collect();
        for slot in cards {
            let zone = if s.definition_name(&t, slot) == "Outlet Offering" {
                Zone::Hand
            } else {
                Zone::Battlefield
            };
            s.board().place(slot, zone).unwrap();
        }
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        s.set_profile(Profile {
            payment,
            ..Profile::EXACT
        });
        let card = *s
            .hand_by_definition(p)
            .iter()
            .find(|&&slot| s.definition_name(&t, slot) == "Outlet Offering")
            .unwrap();
        let t = &t;
        let check = std::thread::Builder::new().stack_size(CHECK_STACK);
        let offer = std::thread::scope(|scope| {
            check
                .spawn_scoped(scope, || {
                    let d = super::decide(t, &mut s);
                    (0..d.len()).find(|&i| {
                        matches!(d.candidates.option(Choice(i as u16)),
                            Some(Opt::Cast { slot, .. }) if slot == card)
                    })
                })
                .unwrap()
                .join()
                .unwrap()
        })
        .unwrap_or_else(|| panic!("the spell is offered under {payment:?}"));
        let play = std::thread::Builder::new().stack_size(SEQUENCE_STACK);
        std::thread::scope(|scope| {
            play.spawn_scoped(scope, || {
                crate::facade::apply(
                    &mut s,
                    t,
                    &mut Scratch::new(),
                    &mut Replay,
                    Choice(offer as u16),
                );
                let mut leaves = 50;
                every_sequence_casts(t, &s, card, &format!("{payment:?}"), &mut leaves, None);
            })
            .unwrap()
            .join()
            .unwrap();
        });
    }
}

static CROWD_CARDS: CardTable = CardTable::new(&[&SAC_ARTIFACT, &SAC_CREATURE, &THOPTER, &SPAWN]);

/// The number of Outlet Thopters on the board of [`crowd`], each with a different number of
/// +1/+1 counters, so that no two are interchangeable.
const CROWD: u8 = 30;

/// A board of Outlet Ironworks, Outlet Altar, four Outlet Spawn and [`CROWD`] Outlet Thopters,
/// and the player who controls it.
fn crowd() -> (GameTable, State, crate::facade::Seat) {
    let deck: &[(u8, &str)] = &[
        (1, "Outlet Ironworks"),
        (1, "Outlet Altar"),
        (4, "Outlet Spawn"),
        (CROWD, "Outlet Thopter"),
    ];
    let t = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CROWD_CARDS,
        [deck, deck],
    )
    .unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    let cards: Vec<_> = (s.library(p).iter().copied())
        .chain(s.hand_by_definition(p).iter().copied())
        .collect();
    let mut counters = 0;
    for slot in cards {
        s.board().place(slot, Zone::Battlefield).unwrap();
        if s.definition_name(&t, slot) == "Outlet Thopter" {
            counters += 1;
            (s.board())
                .set_counters(slot, crate::facade::state::CounterKind::PlusOne, counters)
                .unwrap();
        }
    }
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    (t, s, p)
}

/// Costs on a board of Outlet Ironworks ("Sacrifice an artifact: Add {C}{C}"), Outlet Altar
/// ("Sacrifice a creature: Add one mana of any color"), four Outlet Spawn ("Sacrifice this
/// creature: Add {C}") and 30 Outlet Thopters, artifact creatures that make no mana of their
/// own. Green comes only from the Altar, one for each creature, and each Thopter the Altar takes
/// is {C}{C} less from Ironworks. So the most is 68 mana with no green (each Thopter and the
/// Altar to Ironworks, Ironworks to itself, each Spawn to itself), one less for each green, and
/// at most 34 green.
///
/// The first bound of the check through outlets counts each Thopter as {C}{C} of any color,
/// since Ironworks makes the most and the Altar any color, so each cost here with more green
/// than the board makes gets past it, and the search then proves it unpayable. It once took
/// the Thopters as a set, 2^30 of them; it takes them as a count, since which ones are gone
/// does not change what the rest pays. A four-seat Commander game hung for an hour and grew to
/// 20 GB that way, beside 143 creatures, Phyrexian Altar and Eldrazi Spawn.
#[test]
fn costs_past_the_first_bound_are_searched_by_counts_of_alike_fodder() {
    let (t, s, p) = crowd();
    let none = Bitboard::EMPTY;
    let nothing = mana::Paying::NOTHING;
    let green = |n: usize| "{G}".repeat(n);
    for (cost, payable) in [
        (green(34), true),
        (green(35), false),
        (format!("{{52}}{}", green(10)), true),
        (format!("{{53}}{}", green(10)), false),
        (format!("{{30}}{}", green(31)), false),
        ("{68}".to_owned(), true),
        ("{69}".to_owned(), false),
    ] {
        let mana: ManaCost = vellum_card::mana(&cost);
        assert_eq!(
            mana::payable(&s, &t, p, mana, none, nothing).unwrap(),
            payable,
            "{cost}"
        );
    }
}

/// "Tap an untapped artifact you control: Add {U}." (as Urza, Lord High Artificer).
static TAP_ARTIFACT: CardDef = CardDef {
    name: "Outlet Artificer",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(4),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::ARTIFACT),
                    measure: Measure::Count(1),
                    other: false,
                },
            )]),
            ManaSet::one(ManaColor::Blue),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Remove a charge counter from this artifact: Add one mana of any color." (as Pentad Prism).
static PRISM: CardDef = CardDef {
    name: "Outlet Prism",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::remove(crate::facade::state::CounterKind::Charge)]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static REFLECTION_CHANGE: vellum_card::ManaChange = vellum_card::ManaChange::Multiplies {
    tapped: Filter::Any,
    by: 2,
};

/// "If you tap a permanent for mana, it produces twice as much of that mana instead."
static REFLECTION: CardDef = CardDef {
    name: "Outlet Reflection",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&REFLECTION_CHANGE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Creatures you control have [the face's first grant]."
static YOUR_CREATURES_HAVE: [Ability; 1] = [Ability::static_ability(&LayerSpec {
    affected: permanents(creature_you_control()),
    condition: None,
    modifications: &[Modification::grant(0)],
})];

/// "Creatures you control have '{T}: Add one mana of any color.'" (as Cryptolith Rite): a mana
/// ability each creature has only through a layer effect, which an outlet may also tap or
/// sacrifice that creature to pay for.
static RITE: CardDef = CardDef {
    name: "Outlet Rite",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &YOUR_CREATURES_HAVE,
        grants: &[Ability::tap_for_mana(ManaSet::any_color(1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}: Add {B}."
static SWAMP: CardDef = CardDef {
    name: "Outlet Swamp",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static PRISM_OUTLET_CARDS: CardTable =
    CardTable::new(&[&SWAMP, &PRISM, &TAP_ARTIFACT, &SAC_ARTIFACT, &SPELL_3]);

pub(super) fn check_payment(
    s: &State,
    t: &GameTable,
    p: crate::facade::Seat,
    cost: &str,
    expected: bool,
) {
    let mana: ManaCost = vellum_card::mana(cost);
    let funds = mana::Funds::of(s, t, p).unwrap();
    assert_eq!(
        crate::facade::reference::reference_outlets(s, t, p, mana, mana::Paying::NOTHING),
        Some(expected),
        "reference {cost}"
    );
    assert_eq!(
        mana::payable(s, t, p, mana, Bitboard::EMPTY, mana::Paying::NOTHING).unwrap(),
        expected,
        "payable {cost}"
    );
    assert_eq!(
        funds.pays_for(s, t, mana, Bitboard::EMPTY, mana::Paying::NOTHING),
        expected,
        "funds {cost}"
    );
}

/// A creature with "{2}, {Q}: Add one mana of any color." ({Q} is the untap symbol.)
pub(super) static UNTAP_CREATURE: CardDef = CardDef {
    name: "Outlet Scarecrow",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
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
    tokens: &[],
};

/// A {Q} ability is paid only by a permanent that is tapped, as CR 107.6 says: "A permanent
/// that's already untapped can't be untapped again to pay the cost." The reference for outlets
/// once let it untap a permanent that was never tapped, and so found a payment that no play
/// makes. A tapped Scarecrow turns {C}{C} into one mana of any color. The Drum may tap an
/// untapped Scarecrow, which then untaps for its own mana. One payment the rules allow is one
/// the payability check does not look for (see `crate::mana::sources::can_untap`), so the
/// reference leaves it out as well: the Scarecrow untaps, and the Drum then taps it.
#[test]
fn an_untap_ability_is_paid_only_by_a_tapped_permanent() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &TAP_CREATURE, &UNTAP_CREATURE, &ROCK]);
    let deck = &[
        (37, LAND.name),
        (1, TAP_CREATURE.name),
        (1, UNTAP_CREATURE.name),
        (1, ROCK.name),
    ];
    let mut g = super::cast::Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, TAP_CREATURE.name, Zone::Battlefield);
    let scarecrow = g.give(g.me, UNTAP_CREATURE.name, Zone::Battlefield);
    g.give(g.me, ROCK.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();

    // Untapped, the Scarecrow pays {Q} only once the Drum has tapped it for one mana of any
    // color: then the Rock's {C}{C} becomes a second one, though no more mana in all.
    g.s.board().set_tapped(scarecrow, false);
    for (cost, expected) in [
        ("{W}", true),
        ("{W}{W}", true),
        ("{3}", true),
        ("{4}", false),
    ] {
        check_payment(&g.s, &g.t, g.me, cost, expected);
    }
    // Tapped, it turns the Rock's {C}{C} into one mana of any color.
    g.s.board().set_tapped(scarecrow, true);
    for (cost, expected) in [
        ("{W}", true),
        ("{2}", true),
        ("{W}{W}", false),
        ("{3}", false),
    ] {
        check_payment(&g.s, &g.t, g.me, cost, expected);
    }
}

/// Exiling the card in hand pays for {R} once. The outlet can add {U} only if the
/// artifact did not already tap to attack.
#[test]
fn outlet_payments_count_hand_mana_once_even_with_a_tapped_artifact() {
    use super::hand_mana::GUIDE;

    static CARDS: CardTable = CardTable::new(&[&LAND, &GUIDE, &TAP_ARTIFACT, &THOPTER]);
    let deck = &[
        (37, LAND.name),
        (1, GUIDE.name),
        (1, TAP_ARTIFACT.name),
        (1, THOPTER.name),
    ];
    let mut g = super::cast::Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, GUIDE.name, Zone::Hand);
    g.give(g.me, TAP_ARTIFACT.name, Zone::Battlefield);
    let artifact = g.give(g.me, THOPTER.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();

    for tapped in [true, false] {
        g.s.board().set_tapped(artifact, tapped);
        for (cost, expected) in [
            ("{R}", true),
            ("{R}{R}", false),
            ("{U}", !tapped),
            ("{U}{R}", !tapped),
            ("{2}", !tapped),
            ("{3}", false),
        ] {
            check_payment(&g.s, &g.t, g.me, cost, expected);
        }
    }
}

/// A permanent tapped by an outlet (as Urza, Lord High Artificer taps Pentad Prism) can still
/// activate its own counter-removing mana ability that has no {T} in its cost, both while it
/// stays on the battlefield and before a second outlet sacrifices it.
#[test]
fn tap_artifact_outlet_keeps_counter_mana_of_tapped_artifact() {
    let deck: &[(u8, &str)] = &[
        (1, "Outlet Swamp"),
        (1, "Outlet Prism"),
        (1, "Outlet Artificer"),
        (10, "Outlet Spell 3"),
    ];
    let t = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &PRISM_OUTLET_CARDS,
        [deck, deck],
    )
    .unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    let cards: Vec<_> = (s.library(p).iter().copied())
        .chain(s.hand_by_definition(p).iter().copied())
        .collect();
    let mut prism = None;
    for slot in cards {
        if s.definition_name(&t, slot) == "Outlet Spell 3" {
            continue;
        }
        s.board().place(slot, Zone::Battlefield).unwrap();
        if s.definition_name(&t, slot) == "Outlet Prism" {
            prism = Some(slot);
            (s.board())
                .set_counters(slot, crate::facade::state::CounterKind::Charge, 1)
                .unwrap();
        }
    }
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    let check = |s: &State, cost: &str, expected: bool| check_payment(s, &t, p, cost, expected);

    check(&s, "{W/U}{W/U}", true);
    check(&s, "{W}{U}", true);
    check(&s, "{W}{W}", false);
    check(&s, "{U}{U}{B}", true);
    check(&s, "{W}{U}{U}", false);

    // Even when the Prism is already tapped, its counter-removing mana ability stays usable.
    s.board().set_tapped(prism.unwrap(), true);
    check(&s, "{W}{B}", true);
    check(&s, "{W}{U}", false);
}

/// An artifact tapped by one outlet (Urza) and sacrificed to another (Ironworks) can still
/// spend all of its non-{T} charge-counter mana abilities before leaving the battlefield.
#[test]
fn tap_and_sacrifice_outlets_keep_counter_mana_of_prism() {
    let sac_deck: &[(u8, &str)] = &[
        (1, "Outlet Prism"),
        (1, "Outlet Artificer"),
        (1, "Outlet Ironworks"),
        (10, "Outlet Spell 3"),
    ];
    let t2 = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &PRISM_OUTLET_CARDS,
        [sac_deck, sac_deck],
    )
    .unwrap();
    let mut s2 = State::new(&t2, 1, Profile::EXACT).unwrap();
    super::begin(&t2, &mut s2);
    let p2 = s2.turn().starting_player();
    let cards2: Vec<_> = (s2.library(p2).iter().copied())
        .chain(s2.hand_by_definition(p2).iter().copied())
        .collect();
    for slot in cards2 {
        if s2.definition_name(&t2, slot) == "Outlet Spell 3" {
            continue;
        }
        s2.board().place(slot, Zone::Battlefield).unwrap();
        if s2.definition_name(&t2, slot) == "Outlet Prism" {
            (s2.board())
                .set_counters(slot, crate::facade::state::CounterKind::Charge, 2)
                .unwrap();
        }
    }
    crate::facade::continuous::layers::refresh(&mut s2, &t2, &mut Sink::off()).unwrap();
    // Urza taps both artifacts ({U}{U}), Prism removes both counters ({W}{W}), and Ironworks
    // sacrifices Prism and itself ({C}{C}{C}{C}).
    for (cost, expected) in [
        ("{4}{W}{W}{U}{U}", true),
        ("{5}{W}{W}{U}{U}", false),
        ("{3}{W}{W}{W}", false),
    ] {
        let mana: ManaCost = vellum_card::mana(cost);
        assert_eq!(
            crate::facade::reference::reference_outlets(&s2, &t2, p2, mana, mana::Paying::NOTHING),
            Some(expected),
            "reference {cost}"
        );
        assert_eq!(
            mana::payable(&s2, &t2, p2, mana, Bitboard::EMPTY, mana::Paying::NOTHING).unwrap(),
            expected,
            "payable {cost}"
        );
    }
}

static REFLECTION_OUTLET_CARDS: CardTable =
    CardTable::new(&[&ISLAND, &TAP_CREATURE, &THOPTER, &REFLECTION, &SPELL_3]);

/// An outlet whose cost includes {T} (as Springleaf Drum) is tapped for mana, so live
/// mana-changing effects such as Mana Reflection multiply its output in the payability check.
#[test]
fn tap_outlet_applies_mana_changes() {
    let deck: &[(u8, &str)] = &[
        (1, "Test Island"),
        (1, "Outlet Drum"),
        (1, "Outlet Thopter"),
        (1, "Outlet Reflection"),
        (10, "Outlet Spell 3"),
    ];
    let t = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &REFLECTION_OUTLET_CARDS,
        [deck, deck],
    )
    .unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    let cards: Vec<_> = (s.library(p).iter().copied())
        .chain(s.hand_by_definition(p).iter().copied())
        .collect();
    for slot in cards {
        if s.definition_name(&t, slot) == "Outlet Spell 3" {
            continue;
        }
        s.board().place(slot, Zone::Battlefield).unwrap();
    }
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    let funds = mana::Funds::of(&s, &t, p).unwrap();
    for (cost, expected) in [
        ("{1}{W}{W}", true),
        ("{2}{W}{W}", true),
        ("{W}{W}{W}", false),
        ("{W}{G}", false),
        ("{U}{U}{R}{R}", true),
    ] {
        let mana: ManaCost = vellum_card::mana(cost);
        assert_eq!(
            crate::facade::reference::reference_outlets(&s, &t, p, mana, mana::Paying::NOTHING),
            Some(expected),
            "reference {cost}"
        );
        assert_eq!(
            mana::payable(&s, &t, p, mana, Bitboard::EMPTY, mana::Paying::NOTHING).unwrap(),
            expected,
            "payable {cost}"
        );
        assert_eq!(
            funds.pays_for(&s, &t, mana, Bitboard::EMPTY, mana::Paying::NOTHING),
            expected,
            "funds {cost}"
        );
    }
}

/// Outlet Ironworks, two Outlet Petals and Outlet Reflection pay {2}{U} by hand, every sequence
/// of answers ending with the spell cast. A Petal is offered as one `Opt::Activate` because
/// Reflection changes its mana, and it is offered when some color it makes keeps the rest
/// payable. With {1}{U} left and Ironworks gone, the last Petal once added the first color that
/// paid toward the cost, white, which then floated, and the payment had no option left.
#[test]
fn a_manual_activation_adds_the_color_that_keeps_the_rest_payable() {
    let t = table();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    for name in [SAC_ARTIFACT.name, PETAL.name, REFLECTION.name, PETAL.name] {
        place(&t, &mut s, p, name, Zone::Battlefield).unwrap();
    }
    let card = place(&t, &mut s, p, "Outlet Spell 2U", Zone::Hand).unwrap();
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    let d = super::decide(&t, &mut s);
    let cast = (0..d.len())
        .find(|&i| {
            matches!(d.candidates.option(Choice(i as u16)),
                Some(Opt::Cast { slot, .. }) if slot == card)
        })
        .expect("the spell is offered");
    let before = s;
    let mana = s.card_def(&t, card).unwrap().front().cost;
    let mut outcome = OutcomeCheck::new(&before, p, mana, mana::Paying::NOTHING);
    crate::facade::apply(
        &mut s,
        &t,
        &mut Scratch::new(),
        &mut Replay,
        Choice(cast as u16),
    );
    let mut leaves = usize::MAX;
    every_sequence_casts(
        &t,
        &s,
        card,
        "Ironworks, two Petals, Reflection",
        &mut leaves,
        Some(&mut outcome),
    );
}

/// Outlet Altar, Outlet Scarecrow, Outlet Rite and Outlet Elf pay {3} under each payment mode.
/// The Rite lets the Scarecrow tap for one mana, and the Scarecrow's "{2}, {Q}: Add one mana of
/// any color." untaps it for one more: the two together neither gain nor lose mana. Under
/// Greedy, which takes the first option that keeps the rest payable, the payment once tapped
/// and untapped the Scarecrow without end, never reaching the Altar, until the stack overflowed.
#[test]
fn a_payment_by_itself_never_untaps_a_permanent_for_mana() {
    let t = table();
    for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
        let mut s = State::new(&t, 82, Profile::EXACT).unwrap();
        super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        for name in [SAC_CREATURE.name, UNTAP_CREATURE.name, RITE.name, ELF.name] {
            place(&t, &mut s, p, name, Zone::Battlefield).unwrap();
        }
        let card = place(&t, &mut s, p, "Outlet Spell 3", Zone::Hand).unwrap();
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        s.set_profile(Profile {
            payment,
            ..Profile::EXACT
        });
        let d = super::decide(&t, &mut s);
        let cast = (0..d.len())
            .find(|&i| {
                matches!(d.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { slot, .. }) if slot == card)
            })
            .expect("the spell is offered");
        let before = s;
        let mana = s.card_def(&t, card).unwrap().front().cost;
        let mut outcome = OutcomeCheck::new(&before, p, mana, mana::Paying::NOTHING);
        crate::facade::apply(
            &mut s,
            &t,
            &mut Scratch::new(),
            &mut Replay,
            Choice(cast as u16),
        );
        let mut leaves = usize::MAX;
        let ctx = format!("{payment:?}, Altar, Scarecrow, Rite, Elf");
        every_sequence_casts(&t, &s, card, &ctx, &mut leaves, Some(&mut outcome));
    }
}

/// An Eldrazi Spawn under Cryptolith Rite taps for one mana of any color and then sacrifices
/// itself without tapping for `{C}`, paying two mana total. Every payment mode casts a `{2}{U}`
/// spell using Spawn, Rite and an Island, and in manual mode sacrificing the Spawn before
/// tapping it is not offered.
#[test]
fn a_creature_under_rite_taps_and_sacrifices_itself_for_two_mana() {
    let t = table();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    for name in [RITE.name, SPAWN.name] {
        place(&t, &mut s, p, name, Zone::Battlefield).unwrap();
    }
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    let funds = mana::Funds::of(&s, &t, p).unwrap();
    for (cost, expected) in [
        ("{1}", true),
        ("{2}", true),
        ("{1}{G}", true),
        ("{W}{C}", true),
        ("{G}{G}", false),
        ("{3}", false),
    ] {
        let mana: ManaCost = vellum_card::mana(cost);
        assert_eq!(
            crate::facade::reference::reference_outlets(&s, &t, p, mana, mana::Paying::NOTHING),
            Some(expected),
            "reference {cost}"
        );
        assert_eq!(
            mana::payable(&s, &t, p, mana, Bitboard::EMPTY, mana::Paying::NOTHING).unwrap(),
            expected,
            "payable {cost}"
        );
        assert_eq!(
            funds.pays_for(&s, &t, mana, Bitboard::EMPTY, mana::Paying::NOTHING),
            expected,
            "funds {cost}"
        );
    }
    for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
        let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
        super::begin(&t, &mut s);
        let p = s.turn().starting_player();
        for name in [RITE.name, SPAWN.name, "Test Island"] {
            place(&t, &mut s, p, name, Zone::Battlefield).unwrap();
        }
        let card = place(&t, &mut s, p, "Outlet Spell 2U", Zone::Hand).unwrap();
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        s.set_profile(Profile {
            payment,
            ..Profile::EXACT
        });
        let d = super::decide(&t, &mut s);
        let cast = (0..d.len())
            .find(|&i| {
                matches!(d.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { slot, .. }) if slot == card)
            })
            .expect("the spell is offered");
        let before = s;
        let mana = s.card_def(&t, card).unwrap().front().cost;
        let mut outcome = OutcomeCheck::new(&before, p, mana, mana::Paying::NOTHING);
        crate::facade::apply(
            &mut s,
            &t,
            &mut Scratch::new(),
            &mut Replay,
            Choice(cast as u16),
        );
        let mut leaves = usize::MAX;
        let ctx = format!("{payment:?}, Rite, Spawn, Island");
        every_sequence_casts(&t, &s, card, &ctx, &mut leaves, Some(&mut outcome));
    }
}
