//! Paying mana that an ability asks for as it resolves, with a permanent whose mana ability
//! takes another permanent (CR 605.3a).

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, Permanent, Scenario, TurnStep};
use vellum_scenario::run;

/// Brass Man's upkeep trigger resolves with nothing else on the stack, so no spell or ability
/// is being cast while its controller is offered Ashnod's Altar to pay with.
#[test]
fn a_sacrifice_outlet_pays_while_nothing_else_is_on_the_stack() {
    let scenario = Scenario::new("Brass Man's upkeep cost paid with Ashnod's Altar")
        .at(2, P0, TurnStep::Untap)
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
        .actions(const { &[ME.passes(), ME.yes()] });
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
