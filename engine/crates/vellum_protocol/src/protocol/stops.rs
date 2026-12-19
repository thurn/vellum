//! Where the player's own stops are set.

use serde::{Deserialize, Serialize};
pub use vellum_card::StepSet;
use vellum_kernel::profile::{StepStops, Stops};

use super::Step;

/// Where the viewer gets priority (architecture §15, decision D13), and which of their
/// choices the session makes for them. A field the wire or a saved file lacks takes its value
/// from [`StopsSetting::SMART`], so each of the three automatic choices reads as on.
#[allow(clippy::struct_excessive_bools)] // Each is one independent switch the player sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StopsSetting {
    /// Full control: every priority the viewer receives, even where passing is all they can
    /// do. Otherwise the smart stops: wherever the viewer can act, an opponent's doings on the
    /// stack and the steps below; and their own precombat main phase in any case, while it is
    /// one of them.
    pub full_control: bool,
    /// The steps of the viewer's own turns where they stop with the stack empty, as Arena's
    /// phase stops: by default their main phases, and combat once creatures attack.
    #[serde(with = "step_list")]
    pub yours: StepSet,
    /// The steps of the opponent's turns where the viewer stops with the stack empty: by
    /// default combat once creatures attack, and the end step.
    #[serde(with = "step_list")]
    pub theirs: StepSet,
    /// Whether mana costs are paid from the viewer's permanents without asking which to tap.
    pub auto_tap: bool,
    /// Whether the viewer's triggered abilities that go on the stack at the same time are put
    /// there in an order chosen for them (rule 603.3b: "If a player has multiple triggered
    /// abilities that have triggered since the last time a player received priority, each
    /// player, in APNAP order, puts triggered abilities they control on the stack in any
    /// order they choose.").
    pub auto_order: bool,
    /// Whether, when several replacement effects apply to an event that affects the viewer or
    /// their permanents, the one applied first is chosen for them (rule 616.1: "the affected
    /// object's controller (or its owner if it has no controller) or the affected player
    /// chooses one to apply").
    pub auto_replacement: bool,
}

impl StopsSetting {
    /// The smart stops' default steps.
    pub const SMART: StopsSetting = StopsSetting {
        full_control: false,
        yours: StepStops::SMART.own,
        theirs: StepStops::SMART.theirs,
        auto_tap: true,
        auto_order: true,
        auto_replacement: true,
    };
    /// Full control.
    pub const EXACT: StopsSetting = StopsSetting {
        full_control: true,
        ..StopsSetting::SMART
    };

    pub fn stops(self) -> Stops {
        if self.full_control {
            Stops::Exact
        } else {
            Stops::Smart
        }
    }

    /// The steps as the engine holds them for the viewer.
    pub fn step_stops(self) -> StepStops {
        StepStops {
            own: self.yours,
            theirs: self.theirs,
        }
    }
}

impl Default for StopsSetting {
    fn default() -> StopsSetting {
        StopsSetting::SMART
    }
}

/// A [`StepSet`] as the wire and saved settings carry it: a list of [`Step`]s, in turn order.
mod step_list {
    use serde::{Deserialize, Deserializer, Serializer};
    use vellum_card::{StepSet, TurnStep};

    use super::Step;

    #[allow(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's `with` passes the field by reference"
    )]
    pub fn serialize<S: Serializer>(set: &StepSet, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(set.steps().map(Step::from))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<StepSet, D::Error> {
        let steps = Vec::<Step>::deserialize(deserializer)?;
        Ok(steps.into_iter().map(TurnStep::from).collect())
    }
}
