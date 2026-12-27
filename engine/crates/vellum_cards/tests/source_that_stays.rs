//! A source that an instruction of its own ability means to move, and does not.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{
    ME, P0, P1, Permanent, Resolve, Scenario, THEM, TurnStep, Zone, advance_to,
};
use vellum_scenario::run;

/// Darksteel Forge keeps Nevinyrral's Disk from destroying itself. Voltaic Key untaps the Disk
/// so that a second activation is on the stack, which names the Disk, in a game with a card that
/// reads its source's power (Spikeshot Goblin). As the first one resolves, the Disk that stayed
/// gets no last-known information.
#[test]
fn a_disk_that_survives_itself_keeps_no_last_known_information() {
    let scenario = Scenario::new("Nevinyrral's Disk activated twice beside Darksteel Forge")
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            const {
                &[
                    Permanent::new(names::NEVINYRRALS_DISK),
                    Permanent::new(names::DARKSTEEL_FORGE),
                    Permanent::new(names::VOLTAIC_KEY),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                ]
            },
        )
        .hand(P0, &[names::SPIKESHOT_GOBLIN])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(
            const {
                &[
                    ME.activates(names::NEVINYRRALS_DISK, 1),
                    ME.activates(names::VOLTAIC_KEY, 0),
                    ME.targets(names::NEVINYRRALS_DISK),
                    Resolve,
                    ME.activates(names::NEVINYRRALS_DISK, 1),
                    Resolve,
                    ME.has(Zone::Battlefield, names::NEVINYRRALS_DISK, 1),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}

/// Ajani's Last Stand's controller can't sacrifice it once an opponent has taken it in response
/// to its death trigger (CR 701.21a), so they get no Avatar. This is not one of the card's own
/// scenarios because `XMage` and Forge both let them sacrifice it.
#[test]
fn a_stand_an_opponent_has_taken_is_not_sacrificed() {
    let scenario = Scenario::new("Word of Seizing answers Ajani's Last Stand's death trigger")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::AJANIS_LAST_STAND,
                names::GRIZZLY_BEARS,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[names::MOUNTAIN; 5])
        .hand(P1, &[names::WORD_OF_SEIZING])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(
            const {
                &[
                    ME.casts(names::LIGHTNING_BOLT),
                    ME.targets(names::GRIZZLY_BEARS),
                    Resolve,
                    ME.passes(),
                    THEM.casts(names::WORD_OF_SEIZING),
                    THEM.targets(names::AJANIS_LAST_STAND),
                    Resolve,
                    THEM.controls(names::AJANIS_LAST_STAND, 1),
                    advance_to(2, TurnStep::PrecombatMain),
                    // Nothing was sacrificed, and Word of Seizing has worn off.
                    ME.has(Zone::Graveyard, names::AJANIS_LAST_STAND, 0),
                    ME.controls(names::AJANIS_LAST_STAND, 1),
                    ME.controls("Avatar Token", 0),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
