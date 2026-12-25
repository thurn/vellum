//! Boards that the fuzzers found where the engine's answer to "can this player pay?" and the
//! brute-force reference disagreed. The scenario runner checks every reference after each step
//! (`vellum_engine::check_references`), so a scenario that reaches priority with the board set
//! up is the whole test.

use vellum_cards::{CARDS, names};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::prelude::{ME, P0, P1, Permanent, Resolve, Scenario};
use vellum_scenario::run;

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
