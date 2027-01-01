//! "Untap a tapped creature you control" as a cost ([CR 701.26b]): "Only tapped permanents can be
//! untapped." A creature tapped for mana while the ability is activated counts, since "mana
//! abilities must be activated before costs are paid" ([CR 601.2g]).
//!
//! [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
//! [CR 701.26b]: https://yawgatog.com/resources/magic-rules/#R70126b

use vellum_card::effect::build::{add_counters, create_tokens, gain_life, target, you};

use super::cast::{Game, index_of};
use super::events::resolve_all;
use crate::facade::card::{
    Ability, CardDef, Cost, CostPart, Effect, Face, Filter, Keywords, ManaSet, ObjectAbility,
    TargetSpec, Trigger, Types,
};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, PlayerSet, Profile};

const GAIN: Effect = gain_life(you(), 1);
const CREATURE: Filter = Filter::Types(Types::CREATURE);
const ONE: CostPart = CostPart::untap_n(CREATURE, 1);
const TWO: CostPart = CostPart::untap_n(CREATURE, 2);
const FIFTEEN: CostPart = CostPart::untap_n(CREATURE, 15);
const WHITE: Ability = Ability::tap_for_mana(ManaSet::one(vellum_card::ManaColor::White));

/// "{W}, {T}, Untap a tapped creature you control: You gain 1 life. / {W}{W}, {T}, Untap two tapped
/// creatures you control: You gain 1 life. / Untap a tapped creature you control: You gain 1 life."
static FOUNTAIN: CardDef = vellum_card::card(
    "Test Fountain",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::of(vellum_card::mana("{W}"), &[CostPart::TAP, ONE])).effect(&GAIN),
        Ability::activated(Cost::of(vellum_card::mana("{W}{W}"), &[CostPart::TAP, TWO]))
            .effect(&GAIN),
        Ability::activated(Cost::of_parts(&[ONE])).effect(&GAIN),
        Ability::activated(Cost::of(
            vellum_card::mana("{W}"),
            &[CostPart::TAP, FIFTEEN],
        ))
        .effect(&GAIN),
    ])],
);

/// A 1/1 creature with "{W}, {T}, Untap a tapped creature you control: You gain 1 life."
static LIVING: CardDef = vellum_card::card(
    "Test Living Fountain",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::activated(Cost::of(vellum_card::mana("{W}"), &[CostPart::TAP, ONE]))
                .effect(&GAIN),
        ],
        ..Face::EMPTY
    }],
);

/// A 1/1 creature with "{W}, {Q}, Untap two tapped creatures you control: You gain 1 life."
static CRACKLER: CardDef = vellum_card::card(
    "Test Crackler",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::of(
            vellum_card::mana("{W}"),
            &[CostPart::UNTAP, TWO],
        ))
        .effect(&GAIN)],
        ..Face::EMPTY
    }],
);

/// A 1/1 with "{T}: Add {W}." and "Whenever this creature becomes untapped, you gain 10 life."
static PILGRIM: CardDef = vellum_card::card(
    "Test Pilgrim",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            WHITE,
            Ability::triggered(&Trigger::BECOMES_UNTAPPED).effect(&gain_life(you(), 10)),
        ],
        ..Face::EMPTY
    }],
);

/// "{T}: Put a stun counter on target creature."
static STUNNER: CardDef = vellum_card::card(
    "Test Stunner",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::Stun, 1))])],
);

/// A 1/1 with no ability.
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

static PLAIN: CardDef = vellum_card::card(
    "Test White Land",
    &[Face::EMPTY.types(Types::LAND).abilities(&[WHITE])],
);

/// A 1/1 with "{T}: Add {G}."
static ELF: CardDef = vellum_card::card(
    "Test Elf",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::tap_for_mana(ManaSet::one(
            vellum_card::ManaColor::Green,
        ))],
        ..Face::EMPTY
    }],
);

/// A 1/1 token with haste and "{T}: Add {G}."
static ELF_TOKEN: CardDef = vellum_card::card(
    "Test Elf Token",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        keywords: Keywords::HASTE,
        abilities: &[Ability::tap_for_mana(ManaSet::one(
            vellum_card::ManaColor::Green,
        ))],
        ..Face::EMPTY
    }],
);

/// "{0}: Create two Test Elf Tokens."
static NURSERY: CardDef = vellum_card::card(
    "Test Nursery",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::of_parts(&[])).effect(&create_tokens(you(), &ELF_TOKEN, 2))
    ])],
)
.creating(&[&ELF_TOKEN]);

static CARDS: CardTable = CardTable::new(&[
    &FOUNTAIN, &LIVING, &CRACKLER, &STUNNER, &PILGRIM, &BEAR, &PLAIN, &ELF, &NURSERY,
]);
const DECK: &Decklist = &[
    (4, "Test Fountain"),
    (4, "Test Living Fountain"),
    (4, "Test Crackler"),
    (1, "Test Stunner"),
    (10, "Test Pilgrim"),
    (10, "Test Bear"),
    (16, "Test Elf"),
    (1, "Test Nursery"),
    (20, "Test White Land"),
];

const HUMAN: Profile = Profile {
    taps_mana: PlayerSet::EVERYONE,
    ..Profile::EXACT
};
const GREEDY: Profile = Profile {
    payment: Payment::Greedy,
    ..Profile::EXACT
};
const PROFILES: [Profile; 3] = [Profile::EXACT, GREEDY, HUMAN];

fn activate(slot: Slot, ability: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    }
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    index_of(&d, opt).is_some()
}

/// A game in which the starting player controls `source` and `others`, each tapped or not.
fn with(profile: Profile, source: &str, others: &[(&str, bool)]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, profile);
    let source = g.give(g.me, source, Zone::Battlefield);
    let others = (others.iter())
        .map(|&(name, tapped)| {
            let slot = g.give(g.me, name, Zone::Battlefield);
            g.s.board().set_tapped(slot, tapped);
            slot
        })
        .collect();
    (g, source, others)
}

/// Activates ability `ability` of `source`, answering each question with the first option but where
/// `picks` names the object to pick.
fn activates(g: &mut Game, source: Slot, ability: u8, picks: &[Slot]) {
    g.pick(activate(source, ability));
    let mut picks = picks.iter();
    while g.current().kind != DecisionKind::Priority {
        if g.current().kind == DecisionKind::ChooseObject {
            match picks.next() {
                Some(&slot) => g.pick_object(slot),
                None => g.choose(crate::facade::Choice(0)),
            }
        } else {
            g.choose(crate::facade::Choice(0));
        }
    }
}

#[test]
fn an_untapped_creature_never_pays_and_a_tapped_one_does() {
    for profile in PROFILES {
        for tapped in [false, true] {
            let (mut g, source, others) = with(
                profile,
                FOUNTAIN.name,
                &[(BEAR.name, tapped), (PLAIN.name, false)],
            );
            assert_eq!(offered(&mut g, activate(source, 0)), tapped, "{profile:?}");
            assert_eq!(offered(&mut g, activate(source, 2)), tapped, "{profile:?}");
            if tapped {
                activates(&mut g, source, 0, &[]);
                assert!(!g.s.object(others[0]).is_tapped());
                assert!(g.s.object(others[1]).is_tapped());
            }
        }
    }
}

/// The only tapped creature is the one that makes the mana. It becomes untapped, so what triggers
/// on that does.
#[test]
fn a_creature_tapped_for_the_mana_pays() {
    for profile in PROFILES {
        let (mut g, source, others) = with(profile, FOUNTAIN.name, &[(PILGRIM.name, false)]);
        // With no mana to pay, nothing taps it.
        assert!(!offered(&mut g, activate(source, 2)));
        let life = g.s.player(g.me).life();
        activates(&mut g, source, 0, &[]);
        assert!(!g.s.object(others[0]).is_tapped());
        assert!(g.s.object(source).is_tapped());
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert_eq!(i64::from(g.s.player(g.me).life() - life), 11);
    }
}

/// Beside a land that makes the same mana, the creature must be the one tapped, whoever pays.
#[test]
fn the_payment_taps_a_creature_rather_than_a_land_where_the_cost_needs_it() {
    for profile in PROFILES {
        let (mut g, source, others) = with(
            profile,
            FOUNTAIN.name,
            &[
                (PLAIN.name, false),
                (PLAIN.name, false),
                (PILGRIM.name, false),
                (BEAR.name, true),
            ],
        );
        activates(&mut g, source, 1, &[]);
        assert!(!g.s.object(others[2]).is_tapped(), "{profile:?}");
        assert!(!g.s.object(others[3]).is_tapped(), "{profile:?}");
        let lands = [others[0], others[1]];
        assert_eq!(
            lands.iter().filter(|&&l| g.s.object(l).is_tapped()).count(),
            1,
            "{profile:?}"
        );
    }
}

#[test]
fn two_are_asked_for_one_at_a_time_among_the_tapped() {
    let (mut g, source, others) = with(
        Profile::EXACT,
        FOUNTAIN.name,
        &[
            (PLAIN.name, false),
            (PLAIN.name, false),
            (PILGRIM.name, true),
            (PILGRIM.name, false),
            (BEAR.name, true),
            (BEAR.name, false),
        ],
    );
    activates(&mut g, source, 1, &[others[4], others[2]]);
    for slot in &others[2..] {
        assert!(!g.s.object(*slot).is_tapped());
    }
    // One tapped creature, and lands for the mana, are not enough for two.
    let (mut g, source, _) = with(
        Profile::EXACT,
        FOUNTAIN.name,
        &[
            (PLAIN.name, false),
            (PLAIN.name, false),
            (BEAR.name, true),
            (BEAR.name, false),
        ],
    );
    assert!(!offered(&mut g, activate(source, 1)));
}

/// An opponent's tapped creature is not one "you control".
#[test]
fn another_players_creature_does_not_pay() {
    let (mut g, source, _) = with(Profile::EXACT, FOUNTAIN.name, &[(PLAIN.name, false)]);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.s.board().set_tapped(theirs, true);
    assert!(!offered(&mut g, activate(source, 0)));
    assert!(!offered(&mut g, activate(source, 2)));
}

/// The parts of a cost are paid in any order ([CR 601.2h]), so a source that is a creature and taps
/// for {T} may be the tapped creature it untaps.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[test]
fn the_source_tapped_for_its_own_cost_pays() {
    for profile in PROFILES {
        let (mut g, source, _) = with(profile, LIVING.name, &[(PLAIN.name, false)]);
        activates(&mut g, source, 0, &[]);
        assert!(!g.s.object(source).is_tapped(), "{profile:?}");
    }
}

/// {Q} untaps the source, which can't be untapped again for the other part, so it takes two others.
/// Those may have come under their player's control this turn (see CR 302.6).
#[test]
fn the_source_untapped_for_its_own_cost_is_not_one_of_the_others() {
    for profile in PROFILES {
        let others = [(PLAIN.name, false), (BEAR.name, true), (BEAR.name, true)];
        let set = |tapped: bool, others: &[(&str, bool)]| {
            let (mut g, source, slots) = with(profile, CRACKLER.name, others);
            g.s.board().set_tapped(source, tapped);
            (g, source, slots)
        };
        let (mut g, source, _) = set(true, &others[..2]);
        assert!(!offered(&mut g, activate(source, 0)), "one other");
        let (mut g, source, _) = set(false, &others);
        assert!(!offered(&mut g, activate(source, 0)), "it is untapped");
        let (mut g, source, _) = set(true, &others);
        g.s.board().set_sick(source, true);
        assert!(!offered(&mut g, activate(source, 0)), "it is new");

        let (mut g, source, slots) = set(true, &others);
        g.s.board().set_sick(slots[1], true);
        activates(&mut g, source, 0, &[]);
        assert!(
            [source, slots[1], slots[2]]
                .iter()
                .all(|&slot| !g.s.object(slot).is_tapped()),
            "{profile:?}"
        );
    }
}

/// {Q} removes a stun counter in place of untapping the source (see CR 122.1d), which is then a
/// tapped creature like another.
#[test]
fn a_stunned_source_that_stays_tapped_pays_the_other_part_too() {
    let (mut g, source, others) = with(
        Profile::EXACT,
        CRACKLER.name,
        &[(PLAIN.name, false), (BEAR.name, true)],
    );
    let mut board = g.s.board();
    board.set_tapped(source, true);
    board.set_counters(source, CounterKind::Stun, 1).unwrap();
    activates(&mut g, source, 0, &[]);
    assert!(!g.s.object(source).is_tapped() && !g.s.object(others[1]).is_tapped());
}

/// With three others to choose from, the source is no choice. A creature tapped for the mana is one.
#[test]
fn the_source_untapped_for_its_own_cost_is_not_offered() {
    let (mut g, source, _) = with(
        Profile::EXACT,
        CRACKLER.name,
        &[
            (PLAIN.name, false),
            (BEAR.name, true),
            (LIVING.name, true),
            (PILGRIM.name, true),
        ],
    );
    g.s.board().set_tapped(source, true);
    g.pick(activate(source, 0));
    let d = g.current();
    assert_eq!((d.kind, d.len()), (DecisionKind::ChooseObject, 3), "{d:?}");
    assert!(super::cast::object_index(&d, source).is_none());

    let (mut g, source, others) = with(
        Profile::EXACT,
        CRACKLER.name,
        &[(PILGRIM.name, false), (BEAR.name, true)],
    );
    g.s.board().set_tapped(source, true);
    activates(&mut g, source, 0, &[]);
    assert!(!g.s.object(others[0]).is_tapped());
}

/// A creature whose mana the cost has no use for is tapped all the same, so that it can be
/// untapped, and its mana stays in the pool.
#[test]
fn a_creature_tapped_for_surplus_mana_pays() {
    let manual = Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    };
    for profile in [Profile::EXACT, GREEDY, HUMAN, manual] {
        for (ability, count) in [(0, 1), (1, 2)] {
            let mut others = vec![(PLAIN.name, false); count];
            others.extend(vec![(ELF.name, false); count]);
            let (mut g, source, others) = with(profile, FOUNTAIN.name, &others);
            g.current();
            assert!(offered(&mut g, activate(source, ability)), "{profile:?}");
            activates(&mut g, source, ability, &[]);
            for &slot in &others[..count] {
                assert!(g.s.object(slot).is_tapped(), "{profile:?}");
            }
            for &slot in &others[count..] {
                assert!(!g.s.object(slot).is_tapped(), "{profile:?}");
            }
            assert!(g.s.object(source).is_tapped());
        }
    }
}

/// A token of a stack is tapped in a place of its own, and counts all the same.
#[test]
fn a_token_of_a_stack_tapped_for_surplus_mana_pays() {
    for profile in PROFILES {
        let (mut g, source, others) = with(profile, FOUNTAIN.name, &[(PLAIN.name, false)]);
        let nursery = g.give(g.me, NURSERY.name, Zone::Battlefield);
        g.current();
        activates(&mut g, nursery, 0, &[]);
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert!(offered(&mut g, activate(source, 0)), "{profile:?}");
        activates(&mut g, source, 0, &[]);
        assert!(g.s.object(others[0]).is_tapped());
        assert!(g.s.object(source).is_tapped());
    }
}

/// Fifteen creatures to untap and one fewer to tap: the answer is found without trying every
/// order to tap them in.
#[test]
fn too_few_creatures_to_tap_for_surplus_mana_are_not_offered() {
    let mut others = vec![(ELF.name, false); 14];
    others.push((PLAIN.name, false));
    let (mut g, source, _) = with(Profile::EXACT, FOUNTAIN.name, &others);
    assert!(!offered(&mut g, activate(source, 3)));
}

/// With {W} floating and a tapped creature, a player who pays {W}{W} by hand must tap
/// the creature that makes mana before spending what floats, so that two are tapped to untap.
#[test]
fn a_player_paying_by_hand_is_offered_only_what_leaves_the_untap_payable() {
    let (mut g, source, others) = with(
        Profile {
            payment: Payment::Manual,
            ..Profile::EXACT
        },
        FOUNTAIN.name,
        &[
            (PLAIN.name, false),
            (PLAIN.name, false),
            (PILGRIM.name, false),
            (BEAR.name, true),
        ],
    );
    g.current();
    let land = g.s.permanent_at(others[0]).unwrap();
    let white = vellum_card::ManaColor::White;
    crate::facade::mana::activate(&mut g.s, &g.t, &mut g.x.events, land, white).unwrap();
    activates(&mut g, source, 1, &[]);
    assert!(!g.s.object(others[2]).is_tapped());
    assert!(!g.s.object(others[3]).is_tapped());
    assert!(g.s.object(source).is_tapped());
}
