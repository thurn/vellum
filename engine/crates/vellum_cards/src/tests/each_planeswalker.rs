//! "Whenever an opponent attacks a planeswalker you control with one or more creatures" of two
//! planeswalkers attacked in one declaration ([CR 603.2c]): "it can trigger repeatedly if one event
//! contains multiple occurrences." Oath of Kaya's ruling of May 3, 2019 says that it "triggers once
//! for each of those attacked planeswalkers". `XMage` (`OathOfKaya.java`, `checkTrigger`) and Forge
//! (`TriggerAttackersDeclared.java`) each trigger it once for the whole declaration, so no oracle
//! can play this.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{CARDS, names};

const OATH: &str = names::OATH_OF_KAYA;
const JACE: &str = names::JACE_BELEREN;
const ELSPETH: &str = names::ELSPETH_KNIGHT_ERRANT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;

#[test]
fn two_attacked_planeswalkers_trigger_the_ability_twice() {
    const TWO: Scenario =
        Scenario::new("two planeswalkers attacked in one declaration trigger the Oath twice")
            .interaction(&[JACE, ELSPETH, GIANT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[OATH, JACE, ELSPETH])
            .battlefield(P1, &[BEARS, GIANT])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                THEM.chooses(DecisionKind::AttackTarget, JACE),
                THEM.attacks_with(GIANT),
                THEM.chooses(DecisionKind::AttackTarget, ELSPETH),
                advance_to(2, TurnStep::DeclareAttackers),
                stack(2),
                Resolve,
                Resolve,
                THEM.life(16),
                ME.life(24),
            ]);
    vellum_scenario::run(&CARDS, &TWO).unwrap_or_else(|e| panic!("{e}"));
}
