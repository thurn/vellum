//! Boards that the fuzzers found where the engine's answer to "can this player pay?" and the
//! brute-force reference disagreed. The scenario runner checks every reference after each step
//! (`vellum_engine::check_references`), so a scenario that reaches priority with the board set
//! up is the whole test.

use vellum_cards::{CARDS, names};
use vellum_engine::stacks::TokenMerge;
use vellum_engine::state::CounterKind;
use vellum_engine::{
    Choice, DecisionKind, Large, Opt, Replay, Scratch, Step, TurnStep, Zone, apply, large, next,
};
use vellum_scenario::prelude::{ME, P0, P1, Permanent, Resolve, Scenario};
use vellum_scenario::{position, position_in, run};

/// A stack of four white Birds reduces the Blade's equip cost by one for the
/// one Bird it targets. Two Plains leave the activation unaffordable.
#[test]
fn an_equip_discount_reads_one_token_from_a_stack() {
    const BOARD: Scenario = Scenario::new("Dragonfire Blade with four white Birds")
        .hand(P0, &[names::ISLAND])
        .library(P0, &[names::ORNITHARCH])
        .battlefield(P0, &[names::DRAGONFIRE_BLADE, names::PLAINS, names::PLAINS])
        .permanents(P0, &[Permanent::token("Bird Token"); 4]);
    let (t, mut state) = position_in::<Large>(&CARDS, &BOARD).unwrap();
    let mut scratch = Scratch::new();
    // Reaching priority derives the battlefield placed by the scenario.
    assert!(matches!(
        large::next(&mut state, &t, &mut scratch, &mut Replay),
        Step::Decide(d) if d.kind == DecisionKind::Priority
    ));
    state.coalesce_tokens(|_, _| TokenMerge::AnyTimestamp);
    assert!(
        state
            .battlefield()
            .iter()
            .any(|&slot| state.multiplicity(slot) == 4)
    );
    let Step::Decide(priority) = large::next(&mut state, &t, &mut scratch, &mut Replay) else {
        panic!("expected priority");
    };
    assert_eq!(priority.kind, DecisionKind::Priority);
    assert!(!(0..priority.len()).map(Choice::at).any(|choice| {
        matches!(priority.candidates.option(choice), Some(Opt::Activate { slot, .. })
            if state.definition_name(&t, slot) == names::DRAGONFIRE_BLADE)
    }));
}

/// Tapping Mana Crypt for improvise loses a mana. The other artifact can either
/// improvise or make blue through Urza, leaving only four mana after that tap.
#[test]
fn improvise_does_not_count_a_future_outlet_tap_twice() {
    const BOARD: Scenario = Scenario::new("Kappa Cannoneer with Mana Crypt and Urza")
        .hand(P0, &[names::KAPPA_CANNONEER])
        .battlefield(
            P0,
            &[
                names::MANA_CRYPT,
                names::URZA_LORD_HIGH_ARTIFICER,
                names::DUNEDAIN_BLADE,
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
            ],
        );
    let (t, mut state) = position(&CARDS, &BOARD).unwrap();
    let mut scratch = Scratch::new();
    let Step::Decide(priority) = next(&mut state, &t, &mut scratch, &mut Replay) else {
        panic!("expected priority");
    };
    let cast = (0..priority.len())
        .map(Choice::at)
        .find(|&choice| {
            matches!(priority.candidates.option(choice), Some(Opt::Cast { slot, .. })
                if state.definition_name(&t, slot) == names::KAPPA_CANNONEER)
        })
        .expect("the Crypt can make two mana");
    apply(&mut state, &t, &mut scratch, &mut Replay, cast);
    let Step::Decide(payment) = next(&mut state, &t, &mut scratch, &mut Replay) else {
        panic!("expected payment");
    };
    assert_eq!(payment.kind, DecisionKind::ManaPayment);
    let taps: Vec<_> = (0..payment.len())
        .map(Choice::at)
        .filter_map(|choice| match payment.candidates.option(choice) {
            Some(Opt::Object(slot)) => Some(state.definition_name(&t, slot)),
            _ => None,
        })
        .collect();
    assert_eq!(taps, [names::DUNEDAIN_BLADE]);
}

/// Eldrazi Temple's second ability makes {C}{C} for a colorless Eldrazi spell, such as Kozilek's
/// Command ({X}{C}{C}). Damping Sphere turns a land's mana of two or more into a single {C},
/// so the Temple makes one {C}, and with a Forest that is all P0 has: the Command can't be
/// paid. The cached funds once counted the Temple's printed {C}{C} and said it could.
#[test]
fn a_damping_sphere_cuts_the_temples_restricted_mana() {
    const BOARD: Scenario = Scenario::new("sphere over a temple")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[names::KOZILEKS_COMMAND])
        .battlefield(P0, &[names::FOREST, names::ELDRAZI_TEMPLE])
        .battlefield(P1, &[names::DAMPING_SPHERE])
        .actions(&[ME.has(Zone::Hand, names::KOZILEKS_COMMAND, 1)]);
    run(&CARDS, &BOARD).unwrap();
}

/// Pili-Pala's "{2}, {Q}: Add one mana of any color." needs Pili-Pala tapped (see CR 107.6),
/// and it has no tap ability, so an untapped one makes no mana. Krark-Clan Ironworks makes the
/// {2} from each artifact it sacrifices, but that never pays {U}{U} through an untapped Pili-Pala:
/// the reference once untapped it twice.
#[test]
fn an_untapped_pili_pala_makes_no_mana() {
    const BOARD: Scenario = Scenario::new("untapped pili-pala")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[names::COUNTERSPELL])
        .battlefield(
            P0,
            &[
                names::PILI_PALA,
                names::KRARK_CLAN_IRONWORKS,
                names::DUNEDAIN_BLADE,
                names::DUNEDAIN_BLADE,
            ],
        )
        .actions(&[ME.has(Zone::Hand, names::COUNTERSPELL, 1)]);
    run(&CARDS, &BOARD).unwrap();
}

/// Necrotic Ooze has the activated abilities of the creature cards in graveyards, so with
/// Pili-Pala there it has "{2}, {Q}: Add one mana of any color." A tapped Ooze that has been
/// under its controller's control since the turn began untaps for that mana, which with an
/// Island pays {U}{U}. The engine read {Q} abilities only off a permanent's own face and
/// missed this.
#[test]
fn a_tapped_ooze_untaps_for_the_mana_it_borrows() {
    const BOARD: Scenario = Scenario::new("ooze with pili-pala's ability")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[names::COUNTERSPELL])
        .graveyard(P0, &[names::PILI_PALA])
        .permanents(
            P0,
            &[
                Permanent::new(names::NECROTIC_OOZE).tapped(),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::ISLAND),
            ],
        )
        .actions(&[ME.has(Zone::Hand, names::COUNTERSPELL, 1)]);
    run(&CARDS, &BOARD).unwrap();
}

/// A Spawn can tap for mana granted by Cryptolith Rite, then sacrifice itself for {C}.
#[test]
fn a_spawn_can_tap_then_sacrifice_for_one_payment() {
    const SPAWN: &str = "Eldrazi Spawn Token";
    const BOARD: Scenario = Scenario::new("A Spawn pays for Lightning Greaves")
        .hand(P0, &[names::LIGHTNING_GREAVES])
        .library(P0, &[names::NEST_INVADER])
        .battlefield(P0, &[names::CRYPTOLITH_RITE])
        .permanents(P0, &[Permanent::token(SPAWN)])
        .actions(&[
            ME.casts(names::LIGHTNING_GREAVES),
            Resolve,
            ME.controls(names::LIGHTNING_GREAVES, 1),
            ME.controls(SPAWN, 0),
        ]);
    // Mana Reflection in the library makes the game check the sequence reference.
    run(
        &CARDS,
        &BOARD.library(P0, &[names::NEST_INVADER, names::MANA_REFLECTION]),
    )
    .unwrap();
    run(&CARDS, &BOARD).unwrap();
}

/// Jaheira gives a Treasure an extra way to tap for mana. Its printed ability can still
/// sacrifice it for the {W} that Savannah Lions costs.
#[test]
fn a_treasure_can_pay_white_with_jaheira_in_play() {
    const TREASURE: &str = "Treasure Token";
    const BOARD: Scenario = Scenario::new("A Treasure pays white under Jaheira")
        .hand(P0, &[names::SAVANNAH_LIONS])
        .library(P0, &[names::GOLD_PAN])
        .battlefield(P0, &[names::JAHEIRA_FRIEND_OF_THE_FOREST])
        .permanents(P0, &[Permanent::token(TREASURE)])
        .actions(&[
            ME.casts(names::SAVANNAH_LIONS),
            Resolve,
            ME.controls(names::SAVANNAH_LIONS, 1),
            ME.controls(TREASURE, 0),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

/// Morgue Toad's "Sacrifice this creature: Add {U}{R}." has no {T}, so a tapped Toad still pays
/// for Lightning Greaves ({2}). The cached funds once looked for such an ability, whose product
/// has several terms, only on permanents that can tap, and said the Greaves can't be paid for.
#[test]
fn a_tapped_toad_is_sacrificed_for_two_kinds_of_mana() {
    const BOARD: Scenario = Scenario::new("A tapped Morgue Toad pays for Lightning Greaves")
        .hand(P0, &[names::LIGHTNING_GREAVES])
        .permanents(P0, &[Permanent::new(names::MORGUE_TOAD).tapped()])
        .actions(&[
            ME.casts(names::LIGHTNING_GREAVES),
            Resolve,
            ME.controls(names::LIGHTNING_GREAVES, 1),
            ME.controls(names::MORGUE_TOAD, 0),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

const STORED_MANA: &[Permanent] = &[
    Permanent::new(names::MOLTEN_SLAGHEAP)
        .tapped()
        .counters(CounterKind::Storage, 3),
    Permanent::new(names::ISLAND),
    Permanent::new(names::ISLAND),
];

/// One Island pays for the storage ability and the other supplies {U}. Chromatic Star turns
/// one of the two mana from the counters into the second {U}. Without the Star, both Islands
/// would have to pay for the spell and nothing could pay for the storage ability.
#[test]
fn a_storage_land_needs_a_filter_for_the_second_blue_mana() {
    const BOARD: Scenario = Scenario::new("A storage land pays through Chromatic Star")
        .hand(P0, &[names::PHANTOM_WARRIOR])
        .permanents(P0, STORED_MANA)
        .battlefield(P0, &[names::CHROMATIC_STAR])
        .actions(&[
            ME.casts(names::PHANTOM_WARRIOR),
            ME.counters(names::MOLTEN_SLAGHEAP, CounterKind::Storage, 1),
            ME.has(Zone::Graveyard, names::CHROMATIC_STAR, 1),
            Resolve, // The Star's draw trigger.
            Resolve,
            ME.controls(names::PHANTOM_WARRIOR, 1),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

/// The third counter could save an Island, but the player can keep it by tapping both lands.
#[test]
fn a_priced_storage_ability_spends_only_the_counters_needed() {
    const BOARD: Scenario = Scenario::new("Two Islands save a storage counter")
        .hand(P0, &[names::GRAY_OGRE])
        .permanents(P0, STORED_MANA)
        .actions(&[
            ME.casts(names::GRAY_OGRE),
            ME.counters(names::MOLTEN_SLAGHEAP, CounterKind::Storage, 1),
            Resolve,
            ME.controls(names::GRAY_OGRE, 1),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

/// The shared-deck counter-removal game reached this mix of stocked storage lands and
/// ordinary mana sources. The cheaper payment uses plains and islands and keeps the counters.
#[test]
fn ordinary_lands_pay_beside_four_stocked_storage_lands() {
    const BOARD: Scenario = Scenario::new("Plain mana saves the storage counters")
        .hand(P0, &[names::SUPREME_VERDICT])
        .permanents(
            P0,
            &[
                Permanent::new(names::MOLTEN_SLAGHEAP).counters(CounterKind::Storage, 15),
                Permanent::new(names::MOLTEN_SLAGHEAP).counters(CounterKind::Storage, 9),
                Permanent::new(names::FOUNTAIN_OF_CHO).counters(CounterKind::Storage, 18),
                Permanent::new(names::FOUNTAIN_OF_CHO).counters(CounterKind::Storage, 3),
            ],
        )
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.casts(names::SUPREME_VERDICT),
            ME.counters(names::MOLTEN_SLAGHEAP, CounterKind::Storage, 15),
            ME.counters(names::FOUNTAIN_OF_CHO, CounterKind::Storage, 18),
            ME.tapped(names::FOUNTAIN_OF_CHO, 0),
            Resolve,
            ME.has(Zone::Graveyard, names::SUPREME_VERDICT, 1),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

/// Fountain of Cho removes any number of storage counters to add that much {W}. Damping Sphere
/// turns two or more mana from a land into one {C}, so with two counters only the removal of
/// one of them pays {W} for Savannah Lions. The reference once removed every counter, since
/// more mana is otherwise never worse, and said the Lions can't be paid for.
#[test]
fn one_storage_counter_pays_under_a_damping_sphere() {
    const FOUNTAIN: Permanent =
        Permanent::new(names::FOUNTAIN_OF_CHO).counters(CounterKind::Storage, 2);
    const BOARD: Scenario = Scenario::new("A storage land pays {W} under a Damping Sphere")
        .hand(P0, &[names::SAVANNAH_LIONS])
        .permanents(P0, &[FOUNTAIN])
        .battlefield(P1, &[names::DAMPING_SPHERE])
        .actions(&[
            ME.casts(names::SAVANNAH_LIONS),
            Resolve,
            ME.controls(names::SAVANNAH_LIONS, 1),
            ME.counters(names::FOUNTAIN_OF_CHO, CounterKind::Storage, 1),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

/// Two storage counters on Fountain of Cho pay {W}{W} for White Knight, whatever Wild Growth on
/// the Fountain adds. Removing one counter makes {W}{G}, which is as much mana but not both {W}.
/// The solver once compared only how much mana there was, so it left out the removal of both
/// counters and offered no payment, though the engine said the Knight can be paid for.
#[test]
fn an_enchanted_storage_land_removes_the_counters_its_color_needs() {
    const FOUNTAIN: Permanent =
        Permanent::new(names::FOUNTAIN_OF_CHO).counters(CounterKind::Storage, 2);
    const BOARD: Scenario = Scenario::new("An enchanted storage land pays {W}{W}")
        .hand(P0, &[names::WILD_GROWTH, names::WHITE_KNIGHT])
        .permanents(P0, &[FOUNTAIN, Permanent::new(names::FOREST)])
        .actions(&[
            ME.casts(names::WILD_GROWTH),
            ME.targets(names::FOUNTAIN_OF_CHO),
            Resolve,
            ME.casts(names::WHITE_KNIGHT),
            Resolve,
            ME.controls(names::WHITE_KNIGHT, 1),
            ME.counters(names::FOUNTAIN_OF_CHO, CounterKind::Storage, 0),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

/// Grand Abolisher stops its controller's opponents from activating abilities of creatures only
/// during its controller's turn. On their own turn an opponent's Den of the Bugbear still taps
/// for {R} once it has become a creature. The reference once read the ban without its condition,
/// and said that the animated Den makes no mana.
#[test]
fn an_animated_land_taps_for_mana_on_its_controllers_own_turn() {
    const BOARD: Scenario = Scenario::new("An animated land beside an opponent's Abolisher")
        .hand(P0, &[names::RAGING_GOBLIN])
        .permanents(
            P0,
            &[
                Permanent::new(names::DEN_OF_THE_BUGBEAR),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
            ],
        )
        .battlefield(P1, &[names::GRAND_ABOLISHER])
        .actions(&[
            ME.activates(names::DEN_OF_THE_BUGBEAR, 2),
            Resolve,
            ME.casts(names::RAGING_GOBLIN),
            Resolve,
            ME.controls(names::RAGING_GOBLIN, 1),
            ME.tapped(names::DEN_OF_THE_BUGBEAR, 1),
        ]);
    run(&CARDS, &BOARD).unwrap();
}

/// Myrel, Shield of Argive has the same ban as Grand Abolisher. Pili-Pala's mana ability has a
/// price, so with one in the library the game is checked against the reference that tries
/// sequences of mana abilities, which read the ban without its condition too and said that a
/// Talisman makes no mana on its controller's own turn.
#[test]
fn a_talisman_makes_mana_on_its_controllers_own_turn() {
    const BOARD: Scenario = Scenario::new("A Talisman beside an opponent's Myrel")
        .hand(P0, &[names::SAVANNAH_LIONS])
        .battlefield(P0, &[names::TALISMAN_OF_HIERARCHY])
        .battlefield(P1, &[names::MYREL_SHIELD_OF_ARGIVE])
        .library(P0, &[names::PILI_PALA])
        .actions(&[
            ME.casts(names::SAVANNAH_LIONS),
            Resolve,
            ME.controls(names::SAVANNAH_LIONS, 1),
            ME.tapped(names::TALISMAN_OF_HIERARCHY, 1),
        ]);
    run(&CARDS, &BOARD).unwrap();
}
