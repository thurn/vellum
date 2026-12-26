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
    /// "If a legendary permanent or an artifact entering or leaving the battlefield causes a
    /// triggered ability ... to trigger": [`TriggerCause::PermanentEntering`], or a permanent the
    /// filter accepts leaving the battlefield for any zone, read as it last existed there
    /// ([CR 603.10a]): "Some zone-change triggers look back in time. These are
    /// leaves-the-battlefield abilities". The ability need not say "leaves": one that triggers
    /// when a creature dies, when a permanent is put into exile from the battlefield, or when a
    /// card is put into a graveyard from there is caused by that permanent leaving. "Whenever
    /// you sacrifice an artifact" is caused by the sacrifice. Gandalf the White.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    PermanentEnteringOrLeaving(&'static Filter),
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
///
/// "If a triggered ability of an Ally you control triggers, that ability triggers an
/// additional time." ([CR 603.2d]): "An ability may state that a triggered ability triggers
/// additional times. In this case, rather than simply determining that such an ability has
/// triggered, determine how many times it should trigger, then that ability triggers that
/// many times." `sources` says whose abilities, read for the controller of the permanent
/// that says it ("this"), and `cause` which triggers: any, or those a permanent
/// entering or leaving the battlefield, a creature dying or a creature attacking caused
/// ([`TriggerCause`]). Each static ability that says it adds one, so two make an ability
/// trigger three times. A delayed triggered ability is not one its source has, so it is left alone. Made with
/// [`super::When::AsUsual`] for "you", as Katara, the Fearless, Starfield Vocalist, Traveling
/// Chocobo and Cloud, Midgar Mercenary say it. An Equipment may give it to the creature it is
/// attached to, as The Masamune does. With `spells`, the filter of
/// [`TriggerSources::Permanents`] is read of spells you control too, and with `another`,
/// the abilities of the permanent that says it are left out: Echoes of Eternity's "a
/// colorless spell you control or another colorless permanent you control"
/// ([CR 112.1]): "A spell is a card on the stack." A copy of a spell is one too, so storm,
/// cascade and "when you cast this spell" count.
///
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
/// [CR 112.1]: https://yawgatog.com/resources/magic-rules/#R1121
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
    /// Those of the rooms of the dungeons its controller owns: "Room abilities of dungeons you own
    /// trigger an additional time." ([CR 309.4c]): "Each room ability is controlled by the player
    /// who owns the dungeon card that is that ability's source." The venture marker moves only
    /// once. Always with [`TriggerCause::Any`], since only moving the marker into a room has its
    /// ability trigger. Hama Pashar, Ruin Seeker says it.
    ///
    /// [CR 309.4c]: https://yawgatog.com/resources/magic-rules/#R3094c
    DungeonRoomsYouOwn,
}

impl TriggerSources {
    /// Whether an ability about these sources may name `cause`, and with `wider` spells too or
    /// "another". "A spell or another permanent" is said of the permanents a filter accepts, and
    /// only moving the venture marker into a room has its ability trigger.
    pub(crate) const fn takes(&self, cause: TriggerCause, wider: bool) -> bool {
        match self {
            TriggerSources::Permanents(_) => true,
            TriggerSources::ThisOrAttached(_) | TriggerSources::ThisOrYourEmblem => !wider,
            TriggerSources::DungeonRoomsYouOwn => !wider && matches!(cause, TriggerCause::Any),
        }
    }

    /// The filter its permanents must pass, if it has one.
    #[must_use]
    pub const fn filter(&self) -> Option<&Filter> {
        match self {
            TriggerSources::Permanents(filter) => Some(filter),
            TriggerSources::ThisOrAttached(filter) => Some(filter),
            TriggerSources::ThisOrYourEmblem | TriggerSources::DungeonRoomsYouOwn => None,
        }
    }
}

impl TriggerCause {
    /// The filter its permanents must pass, if it has one.
    #[must_use]
    pub const fn filter(&self) -> Option<&'static Filter> {
        match self {
            TriggerCause::PermanentEntering(filter)
            | TriggerCause::PermanentEnteringOrLeaving(filter) => Some(filter),
            TriggerCause::Any | TriggerCause::CreatureDying | TriggerCause::CreatureAttacking => {
                None
            }
        }
    }
}

impl super::Governed {
    /// Whether it asks if a permanent leaving the battlefield caused an ability to trigger
    /// ([`TriggerCause::CreatureDying`], [`TriggerCause::PermanentEnteringOrLeaving`]).
    #[must_use]
    pub const fn asks_of_leaving(&self) -> bool {
        matches!(
            self,
            super::Governed::DyingCausesNoTriggers(_)
                | super::Governed::TriggersAgain {
                    cause: TriggerCause::CreatureDying
                        | TriggerCause::PermanentEnteringOrLeaving(_),
                    ..
                }
        )
    }
}
