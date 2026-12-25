//! The wording of what asks which creature a player chose as their Ring-bearer.

use super::Ctx;

/// "Whenever you choose a creature as your Ring-bearer", of `chooses`, "you choose".
pub(super) fn chosen(chooses: &str, third: bool) -> String {
    let whose = if third { "their" } else { "your" };
    format!("whenever {chooses} a creature as {whose} Ring-bearer")
}

impl Ctx {
    /// "You chose a creature other than Faramir as your Ring-bearer", or with `holds` false that
    /// you didn't ([`crate::Condition::ChoseOtherRingBearer`]).
    pub(super) fn chose_other_ring_bearer(&self, holds: bool) -> String {
        let chose = if holds { "chose" } else { "didn't choose" };
        format!(
            "you {chose} a creature other than {} as your Ring-bearer",
            self.this
        )
    }
}
