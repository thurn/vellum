//! The abilities a permanent has gained or lost since its card was printed.

use serde::{Deserialize, Serialize};

/// An ability or restriction the table can mark on a permanent. The table draws an icon for
/// each, so keywords that say about the same thing share one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MarkedAbility {
    Flying,
    Reach,
    FirstStrike,
    DoubleStrike,
    Vigilance,
    Haste,
    Trample,
    Menace,
    Lifelink,
    Deathtouch,
    /// Hexproof, or hexproof from a color or from monocolored.
    Hexproof,
    /// Ward of any cost.
    Ward,
    Shroud,
    Indestructible,
    /// Protection from any quality.
    Protection,
    Defender,
    /// An Aura, an Equipment or a resolved effect says the creature can't attack.
    CantAttack,
    /// An Aura, an Equipment or a resolved effect says the creature can't block, or it is
    /// suspected or has decayed.
    CantBlock,
    /// A keyword that limits which creatures can block it, such as shadow, fear or a landwalk.
    Evasion,
    /// Phasing, printed or given: the permanent will be gone after its controller's next untap
    /// step.
    Phasing,
    /// A keyword of combat with no icon of its own, such as infect.
    Other,
}

/// An ability a permanent has that its face does not print, or prints and it no longer has
/// ([CR 613.1f](https://yawgatog.com/resources/magic-rules/#R6131f)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilityChange {
    pub ability: MarkedAbility,
    /// Whether the permanent lost the ability, rather than gained it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lost: bool,
}
