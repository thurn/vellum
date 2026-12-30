//! "If it's modified", asked of a creature that has left. Neither oracle follows the official
//! ruling here, so this is tested here rather than as an oracle-checked scenario.

use vellum_card::CounterKind;
use vellum_cards::{CARDS, names};
use vellum_scenario::Permanent;
use vellum_scenario::prelude::{ME, P0, Resolve, Scenario, THEM, TurnStep, advance_to};
use vellum_scenario::run;

const IAN: &str = names::IAN_THE_RECKLESS;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;

/// Ian the Reckless is exiled with his attack trigger on the stack. His "if" is asked again as it
/// resolves, and he deals the 3 power he last had (see CR 603.4 and CR 608.2h). The ruling: "If
/// Ian the Reckless leaves the battlefield before its last ability resolves, as long as it was
/// modified when it was last on the battlefield, use its power as it last existed".
///
/// `XMage` and Forge both look for him on the battlefield alone, and deal no damage.
#[test]
fn a_modified_creature_that_left_still_deals_its_last_power() {
    const SCENARIO: Scenario =
        Scenario::new("Ian the Reckless exiled in response deals his last power")
            .interaction(&[IAN, SWORDS])
            .permanents(P0, &[Permanent::new(IAN).counters(CounterKind::PlusOne, 1)])
            .battlefield(P0, &[names::PLAINS])
            .hand(P0, &[SWORDS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(IAN),
                ME.targets_player(THEM),
                ME.casts(SWORDS),
                Resolve,
                Resolve,
                ME.yes(),
                // The 3 life Swords to Plowshares gives, less the 3 damage he deals to you.
                ME.life(20),
                THEM.life(17),
            ]);
    if let Err(failure) = run(&CARDS, &SCENARIO) {
        panic!("{}: {failure}", SCENARIO.name);
    }
}
