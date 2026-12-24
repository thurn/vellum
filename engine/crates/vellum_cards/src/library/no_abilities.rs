//! "A creature card with no abilities"
//! ([CR 113.12](https://yawgatog.com/resources/magic-rules/#R11312)).

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::{names, props};

const RISE: &str = names::RISE_FROM_THE_WRECK;
const DRUID: &str = names::FANG_DRUID_SUMMONER;
const BEARS: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;

/// A keyword is an ability, so a creature with flying can't be chosen as the card with no
/// abilities. One card may be the target of several instances of the word "target"
/// ([CR 115.3](https://yawgatog.com/resources/magic-rules/#R1153)): "If the spell or ability uses
/// the word “target” in multiple places, the same object or player can be chosen once for each
/// instance of the word “target” (as long as it fits the targeting criteria)."
const RISES: &[Scenario] = &[Scenario::new(
    "One creature card with no abilities fills two targets, which one with flying can't",
)
.battlefield(P0, &[names::FOREST; 3])
.hand(P0, &[RISE])
.graveyard(P0, &[SPIRIT, BEARS])
.actions(&[
    ME.casts(RISE),
    ME.target_count(1),
    ME.targets(BEARS),
    // Of the last instance only one card can be the target.
    ME.target_count(1),
    Resolve,
    ME.has(Zone::Hand, BEARS, 1),
    ME.has(Zone::Graveyard, SPIRIT, 1),
])];

/// The search looks at both zones for the same quality.
const SUMMONS: &[Scenario] = &[Scenario::new(
    "Fang-Druid Summoner finds the creature card with no abilities and not the one with flying",
)
.battlefield(P0, &[names::FOREST; 4])
.hand(P0, &[DRUID])
.graveyard(P0, &[SPIRIT, BEARS])
.actions(&[
    ME.casts(DRUID),
    Resolve,
    Resolve,
    ME.yes(),
    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
    ME.picks_up_to(BEARS),
    ME.has(Zone::Hand, BEARS, 1),
    ME.has(Zone::Graveyard, SPIRIT, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(RISE, RISES), (DRUID, SUMMONS)];
