//! Mana that can't be spent to pay generic mana costs: "{T}: Add {W}{U}{R}. This mana can't be
//! spent to pay generic mana costs." ([CR 106.6]): "Some spells or abilities that produce mana
//! restrict how that mana can be spent".
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::decision::DecisionKind;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Choice, Opt, Outcome, Payment, Profile, StallReason};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, Face, FaceIx, Keywords, ManaColor, ManaCost,
    ManaRestriction, ManaSet, ObjectAbility, Term, Types, Zone, mana as cost,
};

const W: u8 = 1;
const U: u8 = 1 << 1;
const B: u8 = 1 << 2;
const R: u8 = 1 << 3;

/// "{T}: Add {W}{U}{R}. This mana can't be spent to pay generic mana costs."
static ELK: CardDef = vellum_card::definition::card(
    "Test Elk",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::TAP,
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Red),
            ],
        )
        .spent_only(&ManaRestriction::NO_GENERIC)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const fn land(name: &'static str, abilities: &'static [Face]) -> CardDef {
    vellum_card::definition::card(name, abilities)
}

static PLAINS: CardDef = land(
    "Test Plains",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::White))],
        ..Face::EMPTY
    }],
);
static GRAVE: CardDef = land(
    "Test Watery Grave",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ],
        ..Face::EMPTY
    }],
);

/// The costs asked of every board.
const COSTS: [&str; 19] = [
    "{0}",
    "{1}",
    "{2}",
    "{W}",
    "{W}{U}{R}",
    "{1}{W}",
    "{1}{W}{U}{R}",
    "{3}{W}",
    "{W}{W}",
    "{1}{W}{W}",
    "{B}",
    "{W}{U}{B}{R}",
    "{2}{W/U}{W/U}",
    "{W/U}{W/B}",
    "{U/R}{U/B}{U/B}",
    "{1}{W/B}{U/B}",
    "{2/W}",
    "{2/B}{2/R}",
    "{1}{2/W}{U}",
];

macro_rules! spells {
    ($($name:ident $title:literal $cost:literal),* $(,)?) => {
        $(static $name: CardDef = vellum_card::definition::card($title, &[Face {
            types: Types::INSTANT,
            cost: cost($cost),
            has_mana_cost: true,
            ..Face::EMPTY
        }]);)*
        static SPELLS: &[(&CardDef, &str)] = &[$((&$name, $cost)),*];
        static CARDS: CardTable = CardTable::new(&[&ELK, &PLAINS, &GRAVE, &BODY, &CONVOKED, $(&$name),*]);
    };
}

spells! {
    GENERIC "Test Generic" "{2}",
    MIXED "Test Mixed" "{1}{W}",
    THREE "Test Three" "{W}{U}{R}",
    DEEP "Test Deep" "{1}{W}{W}",
    HYBRID "Test Hybrid" "{1}{W/B}{U/B}",
    CROSSED "Test Crossed" "{W/U}{W/B}",
    HALVES "Test Halves" "{2/B}{2/R}",
}

fn game(payment: Payment) -> Game {
    let deck: Vec<(u8, &str)> = [ELK.name, PLAINS.name, GRAVE.name, BODY.name, CONVOKED.name]
        .into_iter()
        .chain(SPELLS.iter().map(|(card, _)| card.name))
        .map(|name| (4, name))
        .collect();
    let deck: &'static [(u8, &str)] = Box::leak(deck.into_boxed_slice());
    Game::with(
        &CARDS,
        deck,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

/// A mana that a board can make, as the kinds it may be, and whether it may be generic.
type Unit = (u8, bool);

/// The mana of `elks`, `plains` and `duals`.
fn units(elks: usize, plains: usize, duals: usize) -> Vec<Unit> {
    let elk = [(W, false), (U, false), (R, false)];
    let mut units = elk.repeat(elks);
    units.extend([(W, true)].repeat(plains));
    units.extend([(U | B, true)].repeat(duals));
    units
}

/// Whether `units` pay the rest of `symbols`, with `generic` more generic mana to pay after them.
fn pays_rest(units: &[Unit], symbols: &[(u8, usize)], generic: usize) -> bool {
    let Some((&(kinds, amount), later)) = symbols.split_first() else {
        return units.iter().filter(|&&(_, any)| any).count() >= generic;
    };
    ((kinds == 0 || amount > 0) && pays_rest(units, later, generic + amount))
        || (0..units.len())
            .filter(|&i| units[i].0 & kinds != 0)
            .any(|i| {
                let mut left = units.to_vec();
                left.remove(i);
                pays_rest(&left, later, generic)
            })
}

/// Whether `units` pay `text`, by trying every unit for every symbol in turn.
fn pays(units: &[Unit], text: &str) -> bool {
    let kind = |c: char| "WUBRG".find(c).map_or(0, |i| 1u8 << i);
    // Each symbol, as the kinds that pay it, or as an amount of generic mana, or as either.
    let symbols: Vec<(u8, usize)> = (text.split(['{', '}']).filter(|s| !s.is_empty()))
        .map(|s| {
            let kinds = s.chars().fold(0, |kinds, c| kinds | kind(c));
            let generic = s.split('/').find_map(|half| half.parse().ok()).unwrap_or(0);
            (kinds, generic)
        })
        .collect();
    pays_rest(units, &symbols, 0)
}

const BOARDS: [(usize, usize, usize); 10] = [
    (1, 0, 0),
    (1, 1, 0),
    (1, 0, 1),
    (1, 1, 1),
    (1, 0, 2),
    (1, 2, 0),
    (1, 2, 1),
    (2, 0, 0),
    (2, 1, 1),
    (0, 1, 1),
];

/// Every question about a payment agrees with the matcher: the prefilter, the cached funds, and
/// whether there is a plan.
#[test]
fn every_check_of_a_payment_leaves_generic_mana_to_other_mana() {
    for (elks, plains, duals) in BOARDS {
        let mut g = game(Payment::KeepMostPayable);
        for (card, n) in [(&ELK, elks), (&PLAINS, plains), (&GRAVE, duals)] {
            for _ in 0..n {
                g.give(g.me, card.name, Zone::Battlefield);
            }
        }
        g.current();
        let have = units(elks, plains, duals);
        check_costs(
            &g,
            &have,
            &format!("{elks} elks, {plains} plains, {duals} duals"),
        );
    }
}

fn check_costs(g: &Game, have: &[Unit], board: &str) {
    let (none, paying) = (Bitboard::EMPTY, Paying::NOTHING);
    let funds = mana::Funds::of(&g.s, &g.t, g.me).unwrap();
    for text in COSTS {
        let wanted: ManaCost = cost(text);
        let expected = pays(have, text);
        let at = format!("{text} from {board}");
        assert_eq!(
            mana::payable(&g.s, &g.t, g.me, wanted, none, paying),
            Ok(expected),
            "{at}"
        );
        assert_eq!(
            funds.pays_for(&g.s, &g.t, wanted, none, paying),
            expected,
            "funds: {at}"
        );
        if text.contains("{2/") {
            // A payment picks the halves of such a symbol before it plans.
            continue;
        }
        for greedy in [false, true] {
            let sink = &mut Sink::off();
            let plans = mana::plans(&g.s, &g.t, sink, g.me, wanted, none, greedy, paying).unwrap();
            assert_eq!(!plans.is_empty(), expected, "plans: {at}");
        }
    }
}

/// The same of the mana once it floats.
#[test]
fn floating_mana_pays_no_generic_mana_either() {
    for (plains, duals) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)] {
        let mut g = game(Payment::Manual);
        let elk = g.give(g.me, ELK.name, Zone::Battlefield);
        for (card, n) in [(&PLAINS, plains), (&GRAVE, duals)] {
            for _ in 0..n {
                g.give(g.me, card.name, Zone::Battlefield);
            }
        }
        g.give(g.me, THREE.name, Zone::Hand);
        float(&mut g, elk);
        let have = units(1, plains, duals);
        check_costs(
            &g,
            &have,
            &format!("floating, {plains} plains, {duals} duals"),
        );
    }
}

fn float(g: &mut Game, elk: Slot) {
    let ability = ObjectAbility::Own(AbilityIx::new(0));
    g.current();
    g.pick(Opt::Activate { slot: elk, ability });
    assert_eq!(g.s.player(g.me).remembered_mana().len(), 3);
}

/// Each spell is offered exactly when it can be paid for, and every payment that is begun ends:
/// by plan and by hand, taking the first option and the last each time, with the mana floating
/// beforehand and not.
#[test]
fn a_payment_that_is_offered_can_be_finished() {
    for payment in [Payment::KeepMostPayable, Payment::Manual] {
        for (elks, plains, duals) in BOARDS {
            for &(spell, text) in SPELLS {
                for (floats, last) in [(false, false), (false, true), (true, false), (true, true)] {
                    if floats && (elks != 1 || payment != Payment::Manual) {
                        continue;
                    }
                    let mut g = game(payment);
                    let mut elk = None;
                    for (card, n) in [(&ELK, elks), (&PLAINS, plains), (&GRAVE, duals)] {
                        for _ in 0..n {
                            let slot = g.give(g.me, card.name, Zone::Battlefield);
                            elk = elk.or((card.name == ELK.name).then_some(slot));
                        }
                    }
                    // Something to cast, so that the priority is not passed. Two of one card are
                    // offered as one, so the spell itself is that where it is the same card.
                    if spell.name != THREE.name {
                        g.give(g.me, THREE.name, Zone::Hand);
                    }
                    let slot = g.give(g.me, spell.name, Zone::Hand);
                    if floats {
                        float(&mut g, elk.unwrap());
                    }
                    g.current();
                    let at = format!("{text}: {elks} {plains} {duals} {payment:?} {floats} {last}");
                    let expected = pays(&units(elks, plains, duals), text);
                    assert_eq!(g.offers_cast(slot), expected, "{at}");
                    if !expected {
                        continue;
                    }
                    let first = index_of(&g.current(), cast(slot)).unwrap();
                    g.choose(first);
                    for step in 0.. {
                        if g.s.outcome().is_some() {
                            break;
                        }
                        let d = g.current();
                        if d.kind == DecisionKind::Priority {
                            break;
                        }
                        assert!(step < 20 && !d.is_empty(), "{at}: a payment with no end");
                        let pick = if last { d.len() - 1 } else { 0 };
                        g.choose(Choice(u16::try_from(pick).unwrap()));
                    }
                    if let Some(outcome) = g.s.outcome() {
                        // Two elks make more restricted mana than this layout holds, and a game
                        // goes on in the larger one.
                        assert_eq!(outcome, Outcome::Stalled(StallReason::Capacity), "{at}");
                        assert_eq!(elks, 2, "{at}");
                        continue;
                    }
                    assert_eq!(g.s.object(slot).zone(), Zone::Stack, "{at}");
                    let lands = plains + duals;
                    let tapped = (g.s.battlefield().iter())
                        .filter(|&&p| g.s.object(p).is_tapped() && Some(p) != elk)
                        .count();
                    let generic = usize::from(cost(text).generic);
                    assert!(lands >= generic && (elks > 1 || tapped >= generic), "{at}");
                }
            }
        }
    }
}

/// Mana for a face that the payment names is the same as for nothing: the restriction says
/// nothing about which spells it pays for.
#[test]
fn it_pays_for_spells_and_for_other_costs_alike() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, ELK.name, Zone::Battlefield);
    let spell = g.give(g.me, THREE.name, Zone::Hand);
    g.current();
    for paying in [
        Paying::NOTHING,
        Paying::casting(&g.s, &g.t, spell, FaceIx::FRONT),
    ] {
        let none = Bitboard::EMPTY;
        for (text, pays) in [("{W}{U}{R}", true), ("{1}", false)] {
            let asked = mana::payable(&g.s, &g.t, g.me, cost(text), none, paying);
            assert_eq!(asked, Ok(pays), "{text}");
        }
    }
}

/// A colorless creature, which convoke taps for generic mana alone.
static BODY: CardDef = vellum_card::definition::card(
    "Test Body",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)
    }],
);
static CONVOKED: CardDef = vellum_card::definition::card(
    "Test Convoked",
    &[Face {
        cost: cost("{2}{W}"),
        types: Types::INSTANT,
        keywords: Keywords::CONVOKE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Beside convoke, floating mana of this kind once counted as mana for anything: with {W}{U}{R}
/// floating and nothing else, a spell for {2}{W} was offered and could not be paid for.
#[test]
fn convoke_pays_the_generic_mana_that_floating_mana_cannot() {
    for floats in [false, true] {
        let mut g = game(Payment::Manual);
        let elk = g.give(g.me, ELK.name, Zone::Battlefield);
        g.give(g.me, THREE.name, Zone::Hand);
        let spell = g.give(g.me, CONVOKED.name, Zone::Hand);
        if floats {
            float(&mut g, elk);
        }
        for creatures in 0..=2 {
            g.current();
            assert_eq!(g.offers_cast(spell), creatures == 2, "{floats} {creatures}");
            if creatures < 2 {
                g.give(g.me, BODY.name, Zone::Battlefield);
            }
        }
    }
}
