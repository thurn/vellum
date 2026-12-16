//! Boards that the fuzzers found where the engine's answer to "can this player pay?" and the
//! brute-force reference disagreed. The scenario runner checks every reference after each step
//! (`vellum_engine::check_references`), so a scenario that reaches priority with the board set
//! up is the whole test.

use vellum_cards::{CARDS, names};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::prelude::{ME, P0, P1, Permanent, Scenario};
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

/// Springleaf Drum taps an untapped creature as part of its cost, which could tap Pili-Pala so
/// that its {Q} ability works in the same payment. The engine's planner never untaps a
/// permanent that the payment itself tapped (`mana::sources::can_untap`), and the reference
/// agrees, so both say P0 can't pay {1}{W}{W} here.
#[test]
fn a_permanent_the_payment_tapped_is_not_untapped_for_q() {
    const BOARD: Scenario = Scenario::new("drum then pili-pala")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[names::GLORIOUS_ANTHEM])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::SWAMP,
                names::SPRINGLEAF_DRUM,
                names::PILI_PALA,
                names::GOBLIN_GRAPPLER,
            ],
        )
        .actions(&[ME.has(Zone::Hand, names::GLORIOUS_ANTHEM, 1)]);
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
