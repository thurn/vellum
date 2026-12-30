//! Replacements about extra turns: skipping them, and an extra turn for a permanent that would
//! be put into a graveyard.

use super::{Replaced, Replacement, Rewrite};
use crate::effect::Players;

impl Replacement {
    /// "If you would begin your draw step, you may skip that step instead. If you do, you gain
    /// [life] life." ([`Rewrite::MaySkipStepForLife`]) Fasting.
    pub const fn may_skip_draw_step(life: u8) -> Replacement {
        Replacement {
            replaces: Replaced::BeginStep(crate::TurnStep::Draw),
            rewrite: Rewrite::MaySkipStepForLife(life),
        }
    }

    /// "If [players] would begin an extra turn, that player skips that turn instead"
    /// ([CR 614.10]): "An effect that causes a player to skip an event, step, phase, or turn is a
    /// replacement effect." It is asked as each extra turn would begin, so a turn already waiting
    /// is skipped too, and one that waits longer than this permanent stays is not. A player's
    /// other turns are left alone. "You" is the permanent's controller. Ugin's Nexus.
    ///
    /// [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410
    pub const fn skips_extra_turns(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::BeginExtraTurn(players),
            rewrite: Rewrite::SkipExtraTurn,
        }
    }

    /// "If [this permanent] would be put into a graveyard from the battlefield, instead exile it
    /// and take an extra turn after this one" ([CR 614.1a]): "Effects that use the word 'instead'
    /// are replacement effects." The turn is for the player who controlled it on the battlefield.
    /// Ugin's Nexus.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const EXILED_FOR_EXTRA_TURN: Replacement = Replacement {
        replaces: Replaced::ThisDies,
        rewrite: Rewrite::ExileAndTakeTurn,
    };
}
