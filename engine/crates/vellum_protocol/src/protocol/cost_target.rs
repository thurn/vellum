//! The cost a spell was cast with and the target of a spell or ability, as a view names them.

use serde::{Deserialize, Serialize};

use super::{ObjectId, Side};

/// An alternative or additional cost a spell was cast with
/// ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b)): "If the spell has
/// alternative or additional costs that will be paid as it's being cast ... the player
/// announces their intentions to pay any or all of those costs".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaidCost {
    Kicker,
    /// The costs chosen on a spell with two kickers ([CR 702.33d]): "If a spell has
    /// two kicker costs or has multikicker, it may be kicked multiple times."
    ///
    /// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
    KickerWith {
        costs: String,
    },
    /// Kicked with a sticker kicker that an effect gave the spell
    /// ([CR 702.33h](https://yawgatog.com/resources/magic-rules/#R70233h)).
    StickerKicker,
    Offspring,
    Impending,
    Awaken,
    Overload,
    Evoke,
    /// Cast from a graveyard for its flashback cost
    /// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)).
    Flashback,
    /// Cast from a graveyard for a printed or granted escape cost.
    Escape,
    Replicate,
    Spectacle,
    Surge,
    WebSlinging,
    Sneak,
    /// Cast from a graveyard with jump-start
    /// ([CR 702.133a](https://yawgatog.com/resources/magic-rules/#R702133a)).
    JumpStart,
    /// Cast from a graveyard for its mayhem cost
    /// ([CR 702.187b](https://yawgatog.com/resources/magic-rules/#R702187b)).
    Mayhem,
    /// Cast for its freerunning cost
    /// ([CR 702.173a](https://yawgatog.com/resources/magic-rules/#R702173a)).
    Freerunning,
    /// Cast for its prowl cost
    /// ([CR 702.76a](https://yawgatog.com/resources/magic-rules/#R70276a)).
    Prowl,
    /// Cast from a graveyard for its beam me up cost
    /// ([CR 702.196a](https://yawgatog.com/resources/magic-rules/#R702196a)).
    BeamMeUp,
    /// Cast for its cleave cost, without the words in square brackets
    /// ([CR 702.148a](https://yawgatog.com/resources/magic-rules/#R702148a)).
    Cleave,
    /// A squad payment in a recording made before the view reported its count.
    Squad,
    /// The times a spell's squad cost was paid ([CR 702.157a]):
    /// "As an additional cost to cast this spell, you may pay [cost] any number of times".
    ///
    /// [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
    SquadWith {
        count: u64,
    },
    /// How many times a spell's additional `cost` with no keyword was paid, in symbols: "you may pay
    /// {1}{G} any number of times".
    RepeatedWith {
        cost: String,
        count: u64,
    },
    /// Cast from a graveyard with harmonize
    /// ([CR 702.180a](https://yawgatog.com/resources/magic-rules/#R702180a)).
    Harmonize,
    /// A spell whose conspire cost was paid
    /// ([CR 702.78a](https://yawgatog.com/resources/magic-rules/#R70278a)).
    Conspire,
    /// A spell whose gift was promised
    /// ([CR 702.174k](https://yawgatog.com/resources/magic-rules/#R702174k)).
    Gift,
    /// A spell cast beholding what its optional additional cost asks for, `what` without an
    /// article: "Dragon"
    /// ([CR 701.4b](https://yawgatog.com/resources/magic-rules/#R7014b)).
    Beheld {
        what: String,
    },
    /// The mana that another player paid for the spell's assist ([CR 702.132a]): "the player you
    /// chose may pay for any amount of the generic mana in the spell's total cost."
    ///
    /// [CR 702.132a]: https://yawgatog.com/resources/magic-rules/#R702132a
    Assist {
        mana: u64,
    },
}

/// A player or an object, as a target or a recipient of damage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TargetRef {
    Player {
        player: Side,
    },
    Object {
        slot: ObjectId,
    },
    /// The activated or triggered ability at `place` on the stack, counted from the bottom
    /// as the view's stack lists it. Only a target is one.
    Ability {
        place: u16,
    },
}
