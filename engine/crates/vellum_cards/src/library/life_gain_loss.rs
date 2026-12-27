//! Replacing life gain with losing that much life instead ([`vellum_card::Rewrite::LoseThatMuchLife`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const REMEDY: &str = names::TAINTED_REMEDY;
const REVITALIZE: &str = names::REVITALIZE;
const PRIDEMATE: &str = names::AJANIS_PRIDEMATE;
const ANGEL: &str = names::ANGEL_OF_VITALITY;
const BANESLAYER: &str = names::BANESLAYER_ANGEL;
const PLAINS: &str = names::PLAINS;

/// When an opponent would gain life, they lose that much life instead ([CR 614.1a], [CR 614.6]):
/// no life-gain trigger fires, and a second copy does not apply after the first has turned the
/// event into life loss. Competing life-gain replacements let the affected player choose the
/// order ([CR 616.1]). Lifelink life gain is replaced the same way.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
const LOSE_INSTEAD_OF_GAIN: &[Scenario] = &[
    // Opponent's Revitalize makes them lose 3 life instead, and Ajani's Pridemate does not trigger.
    Scenario::new(
        "Tainted Remedy replaces an opponent's life gain with life loss and no gain trigger",
    )
    .interaction(&[REVITALIZE, PRIDEMATE])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[REMEDY])
    .battlefield(P1, &[PRIDEMATE, PLAINS, PLAINS])
    .hand(P1, &[REVITALIZE])
    .library(P0, &[PLAINS])
    .library(P1, &[PLAINS])
    .actions(&[
        THEM.casts(REVITALIZE),
        Resolve,
        THEM.life(17),
        THEM.pt(PRIDEMATE, 2, 2),
    ]),
    // Controller's own life gain is not replaced by Tainted Remedy.
    Scenario::new("Tainted Remedy does not replace its controller's own life gain")
        .interaction(&[REVITALIZE])
        .battlefield(P0, &[REMEDY, PLAINS, PLAINS])
        .hand(P0, &[REVITALIZE])
        .library(P0, &[PLAINS])
        .library(P1, &[PLAINS])
        .actions(&[ME.casts(REVITALIZE), Resolve, ME.life(23)]),
    // Two copies of Tainted Remedy still replace the life gain only once.
    Scenario::new("two Tainted Remedies only cause the opponent to lose that much life once")
        .interaction(&[REVITALIZE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[REMEDY, REMEDY])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[REVITALIZE])
        .library(P0, &[PLAINS])
        .library(P1, &[PLAINS])
        .actions(&[THEM.casts(REVITALIZE), Resolve, THEM.life(17)]),
    // Competing replacement: opponent chooses Tainted Remedy first, so Angel of Vitality never applies.
    Scenario::new(
        "opponent chooses Tainted Remedy before Angel of Vitality to lose 3 instead of 4",
    )
    .interaction(&[REVITALIZE, ANGEL])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[REMEDY])
    .battlefield(P1, &[ANGEL, PLAINS, PLAINS])
    .hand(P1, &[REVITALIZE])
    .library(P0, &[PLAINS])
    .library(P1, &[PLAINS])
    .actions(&[
        THEM.casts(REVITALIZE),
        THEM.chooses(DecisionKind::ChooseObject, REMEDY),
        THEM.life(17),
    ]),
    // Competing replacement: opponent chooses Angel of Vitality first, then Tainted Remedy loses 4.
    Scenario::new("opponent chooses Angel of Vitality before Tainted Remedy and loses 4 life")
        .interaction(&[REVITALIZE, ANGEL])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[REMEDY])
        .battlefield(P1, &[ANGEL, PLAINS, PLAINS])
        .hand(P1, &[REVITALIZE])
        .library(P0, &[PLAINS])
        .library(P1, &[PLAINS])
        .actions(&[
            THEM.casts(REVITALIZE),
            THEM.chooses(DecisionKind::ChooseObject, ANGEL),
            THEM.life(16),
        ]),
    // Lifelink damage from an opponent's creature causes the opponent to lose that much life instead.
    Scenario::new("Tainted Remedy turns an opponent's lifelink gain into life loss")
        .interaction(&[BANESLAYER])
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[REMEDY])
        .battlefield(P1, &[BANESLAYER])
        .actions(&[
            THEM.attacks_with(BANESLAYER),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(15),
            THEM.life(15),
            THEM.has(Zone::Battlefield, BANESLAYER, 1),
        ]),
];

pub static BY_CARD: &[(&str, &[Scenario])] = &[(REMEDY, LOSE_INSTEAD_OF_GAIN)];
