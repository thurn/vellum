//! What makes a triggered ability trigger, and whose it is, for the rule changes that ask.

use crate::filter::Filter;

/// What must have caused a triggered ability to trigger for [`super::Governed::TriggersAgain`] to have
/// it trigger an additional time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TriggerCause {
    /// Whatever caused it: "if a triggered ability of an Ally you control triggers".
    Any,
    /// "If a permanent entering the battlefield causes a triggered ability of a permanent you
    /// control to trigger": a permanent the filter accepts, read for the controller of the one
    /// that says this. "A permanent" is any player's; "a land or Bird you control" is one of
    /// yours. The one with the ability and the one that says this count, since an entering
    /// permanent's abilities are checked as it enters ([CR 603.6a]): "all permanents on the
    /// battlefield (including the newcomers) are checked for any enters-the-battlefield
    /// triggers that match the event." Playing a land, creating a token and a permanent
    /// transforming are other events, though a permanent may enter with them.
    ///
    /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
    PermanentEntering(&'static Filter),
    /// "If a creature dying causes a triggered ability ... to trigger": any player's creature,
    /// as it last existed on the battlefield ([CR 603.10a]): "Some zone-change triggers look
    /// back in time. These are leaves-the-battlefield abilities". An ability that triggers
    /// when a permanent leaves the battlefield, or is put into a graveyard from there, is
    /// caused by a creature dying when that permanent was a creature and died. "Whenever you
    /// sacrifice a creature" is caused by the sacrifice.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    CreatureDying,
    /// "If a creature attacking causes a triggered ability ... to trigger": any player's creature
    /// that was declared as an attacker, so "whenever this creature attacks", "whenever a
    /// creature attacks" and "whenever you attack" are all caused by it. A creature put onto the
    /// battlefield attacking causes none of them ([CR 508.4]): "Such creatures are 'attacking'
    /// but, for the purposes of trigger events and effects, they never 'attacked.'" An ability
    /// that triggers when a creature attacks and isn't blocked is caused by the declaration of
    /// blockers.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    CreatureAttacking,
}

/// Whose triggered abilities trigger an additional time ([`super::Governed::TriggersAgain`]),
/// said from the permanent with that static ability ("this").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TriggerSources {
    /// Those its controller controls of the permanents the filter accepts, read for that
    /// player: "a triggered ability of an Ally you control".
    Permanents(Filter),
    /// This permanent's, and those of the permanents attached to it that the filter accepts,
    /// whoever controls them: "a triggered ability of Cloud or an Equipment attached to it".
    ThisOrAttached(&'static Filter),
    /// This permanent's, and those of the emblems its controller owns: "a triggered ability of
    /// this creature or an emblem you own" ([CR 114.2]): "The emblem is both owned and
    /// controlled by that player."
    ///
    /// [CR 114.2]: https://yawgatog.com/resources/magic-rules/#R1142
    ThisOrYourEmblem,
}

impl TriggerSources {
    /// The filter its permanents must pass, if it has one.
    #[must_use]
    pub const fn filter(&self) -> Option<&Filter> {
        match self {
            TriggerSources::Permanents(filter) => Some(filter),
            TriggerSources::ThisOrAttached(filter) => Some(filter),
            TriggerSources::ThisOrYourEmblem => None,
        }
    }
}

impl super::Governed {
    /// Whether it asks if a creature dying caused an ability to trigger
    /// ([`TriggerCause::CreatureDying`]).
    #[must_use]
    pub const fn asks_of_dying(&self) -> bool {
        matches!(
            self,
            super::Governed::TriggersAgain {
                cause: TriggerCause::CreatureDying,
                ..
            }
        )
    }
}
