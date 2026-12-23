// Generated from the card store by `just card header`: notes go below the end marker.
//! Bender's Waterskin {3}
//! Artifact
//!
//! Untap this artifact during each other player's untap step.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Untap this artifact during each other player's untap step."
static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: Objects::This,
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::BendersWaterskin
    .abilities(&[
        Ability::rule_change(&UNTAPS),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
