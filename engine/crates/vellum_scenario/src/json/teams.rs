//! The mirror of a setup's team options.

use serde::{Serialize, Serializer};
use vellum_scenario_types::{TeamHands, TeamRules};

#[derive(Serialize)]
#[serde(remote = "TeamRules")]
#[allow(clippy::struct_excessive_bools)] // the fields of the type it mirrors
struct TeamRulesDef {
    /// The team of each seat. An exporter reads those of the seats the game has.
    of_seat: [u8; vellum_engine::Seat::MAX],
    shared_turns: bool,
    shared_totals: bool,
    leaders: [bool; vellum_engine::Seat::MAX],
    #[serde(with = "TeamHandsDef")]
    hands: TeamHands,
    first_team_skips_draw: bool,
    deploy_creatures: bool,
}

#[derive(Serialize)]
#[serde(remote = "TeamHands")]
enum TeamHandsDef {
    Hidden,
    Neighbors,
    All,
}

#[allow(clippy::ref_option)] // the signature `serialize_with` calls
pub(super) fn teams<S: Serializer>(teams: &Option<TeamRules>, s: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Written(#[serde(with = "TeamRulesDef")] TeamRules);
    match *teams {
        Some(teams) => s.serialize_some(&Written(teams)),
        None => s.serialize_none(),
    }
}
