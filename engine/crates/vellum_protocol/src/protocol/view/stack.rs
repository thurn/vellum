//! What a view says of one spell or ability on the stack.

use serde::{Deserialize, Serialize};

use super::{DoorSide, ObjectId};
use crate::protocol::{PaidCost, Side, TargetRef};

/// A spell or ability on the stack.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StackItem {
    /// The spell in `slot`, whose object says what it is and who controls it.
    Spell {
        slot: ObjectId,
        targets: Vec<TargetRef>,
        /// The announced value of X. None while its controller has yet to announce it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<u64>,
        /// The alternative and additional costs it was cast with, in its card's order: what
        /// they change, as an overload cost turns each "target" into "each", its printed text
        /// does not say.
        paid: Vec<PaidCost>,
        /// A waterbend cost was paid, or is being paid, to cast it.
        #[serde(default, rename = "tapsToPay", skip_serializing_if = "Option::is_none")]
        taps_to_pay: Option<bool>,
        /// Number of identical Storm copies or batched spells represented by this entry.
        #[serde(
            default = "crate::protocol::one_u64",
            skip_serializing_if = "crate::protocol::is_one_u64"
        )]
        count: u64,
    },
    /// An ability from `source`, which may have left its zone since. An emblem has no source
    /// object. The stack shows the face named `name`. For a granted ability this can be the
    /// recipient's face, while `ability` indexes the granting face's grants and `text` supplies
    /// the words missing from the recipient's printed text.
    Ability {
        source: Option<ObjectId>,
        ability: u8,
        granted: bool,
        name: String,
        /// A triggered ability rather than an activated one.
        triggered: bool,
        /// Its cost lets permanents be tapped in place of mana, each a pick of its
        /// controller's: the taps are seen before the ability is.
        #[serde(default, rename = "tapsToPay", skip_serializing_if = "Option::is_none")]
        taps_to_pay: Option<bool>,
        /// The chapter number that triggered this ability, including when several
        /// chapters share one paragraph.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapter: Option<u8>,
        /// The final chapter number of the Saga whose chapter this ability is, read from the
        /// definition that triggered, so a Saga that has left the battlefield still says it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapters: Option<u8>,
        /// The power required by a crew ability, including abilities a permanent gained.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        crew: Option<u8>,
        /// A permanent the triggering event names, such as the Vehicle a creature crewed.
        #[serde(
            default,
            rename = "relatedObject",
            skip_serializing_if = "Option::is_none"
        )]
        related_object: Option<ObjectId>,
        /// The door that has the ability, where its source is a Room.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        door: Option<DoorSide>,
        /// The ability is cycling or typecycling.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        cycling: bool,
        /// The ability is firebending, whose mana leaves its source as fire.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        firebending: bool,
        /// The ability is station ([CR 702.184a]). Its source stands in a field of light until
        /// the ability leaves the stack.
        ///
        /// [CR 702.184a]: https://yawgatog.com/resources/magic-rules/#R702184a
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        station: bool,
        /// The speed this ability raises its controller's to, where it is the inherent ability
        /// of a player with speed, which has no source ([CR 702.179d]).
        ///
        /// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
        #[serde(default, skip_serializing_if = "Option::is_none")]
        speed: Option<u8>,
        /// The size of its controller's party, where the ability counts it ([CR 700.8]).
        ///
        /// [CR 700.8]: https://yawgatog.com/resources/magic-rules/#R7008
        #[serde(default, skip_serializing_if = "Option::is_none")]
        party: Option<u8>,
        /// How many paragraphs of its face's text say abilities of its kind (triggered, or
        /// activated) before the one that says it, so the UI finds its paragraph.
        nth: u8,
        /// Its rules text as its definition says it, when the printed text of its face has no
        /// paragraph that says it: an ability another object grants, or one past the printed
        /// paragraphs of its kind, as a token's or an emblem's with no text in the card store
        /// is. None where the UI finds the `nth` paragraph.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        /// The title of its plate, where that is not the name of its source.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        controller: Side,
        targets: Vec<TargetRef>,
        /// The announced value of X. None while its controller has yet to announce it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<u64>,
        /// Number of identical batched triggers represented by this entry.
        #[serde(
            default = "crate::protocol::one_u64",
            skip_serializing_if = "crate::protocol::is_one_u64"
        )]
        count: u64,
    },
}

impl StackItem {
    /// How many identical spells or triggers this stack entry represents.
    #[must_use]
    pub const fn count(&self) -> u64 {
        match *self {
            Self::Spell { count, .. } | Self::Ability { count, .. } => count,
        }
    }
}
