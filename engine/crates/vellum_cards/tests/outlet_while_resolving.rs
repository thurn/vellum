//! Paying mana that an ability asks for as it resolves, with a permanent whose mana ability
//! takes another permanent (CR 605.3a).

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{
    ME, P0, P1, Permanent, Resolve, Scenario, TurnStep, Zone, advance_to,
};
use vellum_scenario::run;

/// Brass Man's upkeep trigger resolves with nothing else on the stack, so no spell or ability
/// is being cast while its controller is offered Ashnod's Altar to pay with.
#[test]
fn a_sacrifice_outlet_pays_while_nothing_else_is_on_the_stack() {
    let scenario = Scenario::new("Brass Man's upkeep cost paid with Ashnod's Altar")
        .at(1, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            const {
                &[
                    Permanent::new(names::BRASS_MAN).tapped(),
                    Permanent::new(names::ASHNODS_ALTAR),
                    Permanent::new(names::GRIZZLY_BEARS),
                ]
            },
        )
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(
            const {
                &[
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    ME.yes(),
                    ME.picks(names::GRIZZLY_BEARS),
                    ME.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
