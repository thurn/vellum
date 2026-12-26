//! Who puts counters on a permanent.
//!
//! Implements: none. Names who puts counters for the parent module.

use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::replacement;
use crate::replacement::event::Event;

/// Who puts counters on a permanent, and whether an effect has them do it, rather than a cost or
/// a rule, which some replacement effects of counters ask.
#[derive(Clone, Copy, Debug)]
pub struct Putter {
    pub(super) player: Seat,
    pub(super) effect: bool,
    pub(super) modular: bool,
}

impl Putter {
    /// `player`, as an effect's instruction to them says: the controller of a spell or ability
    /// that says only "put" (see CR 109.5), or the player a keyword action names.
    #[inline]
    pub const fn effect(player: Seat) -> Putter {
        Putter {
            player,
            effect: true,
            modular: false,
        }
    }

    /// `player`, to pay a cost or because a rule says so.
    #[inline]
    pub const fn other(player: Seat) -> Putter {
        Putter {
            player,
            effect: false,
            modular: false,
        }
    }

    /// [`Putter::effect`] for the player resolving what `run` resolves, saying whether that is a
    /// modular triggered ability (see CR 702.43a). That is asked only in a game where something
    /// may replace counters.
    #[inline]
    pub(super) fn resolving<L: Layout>(run: &mut Run<'_, '_, L>) -> Putter {
        let you = run.you();
        let table = run.game().table;
        let modular = replacement::may_replace_counters(run.state())
            && (run.resolution().entry.ability_in(table))
                .is_some_and(vellum_card::Ability::is_modular_dies);
        Putter {
            modular,
            ..Putter::effect(you)
        }
    }

    /// The event `e` of counters added, saying this player put them.
    #[inline]
    pub(super) fn put<L: Layout>(self, mut e: Event<L>) -> Event<L> {
        if let Event::CountersAdded { by, .. } = &mut e {
            *by = Some(self.player);
        }
        e
    }
}
