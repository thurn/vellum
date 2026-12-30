//! What makes a triggered ability trigger, and whose it is, for the rule changes that ask.

use crate::effect::Objects;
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
    /// "If you gaining life causes a triggered ability ... to trigger": the controller of the
    /// permanent that says this gained life, so only an ability that triggers on that event is
    /// caused by it ([CR 119.9]): "Some triggered abilities are written, 'Whenever [a player]
    /// gains life, . . . .' Such abilities are treated as though they are written, 'Whenever a
    /// source causes [a player] to gain life, . . . .'" An ability that triggers at another time
    /// and asks whether its controller gained life this turn is not. Dr. Beverly Crusher.
    ///
    /// [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
    YouGainLife,
    /// "If a player drawing a card causes a triggered ability ... to trigger": any player's draw,
    /// so "whenever you draw a card" and "whenever a player draws their second card each turn"
    /// are both caused by it. Several cards are drawn one at a time ([CR 121.2]): "If a player
    /// is instructed to draw multiple cards, that player performs that many individual card
    /// draws." An ability that triggers at another time and asks how many cards a player drew
    /// is not caused by it. Krang, the All-Powerful.
    ///
    /// [CR 121.2]: https://yawgatog.com/resources/magic-rules/#R1212
    CardDrawn,
    /// "If you casting or copying an instant or sorcery spell causes a triggered ability ... to
    /// trigger": the permanent triggered from its controller casting or copying a matching spell.
    /// "You" is the controller of the permanent that says this, and the filter is read of the
    /// spell on the stack. "Whenever you cast or copy", "whenever a player casts", "whenever you
    /// play a card" and "whenever a spell or ability is put onto the stack" are caused by it, once for each spell or copy ([CR 707.10]): "To copy a
    /// spell, activated ability, or triggered ability means to put a copy of it onto the stack; a
    /// copy of a spell isn't cast". A copy of a card made in another zone is no copy of a spell
    /// until it is cast. Becoming the target of a spell, committing a crime and spending mana are
    /// other events, though a player may do each while casting a spell. Veyran, Voice of Duality.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    CastOrCopySpell(&'static Filter),
    /// Your creature dealing combat damage to a player caused this trigger: "If a creature you
    /// control dealing combat damage to a player causes a triggered ability of a permanent you
    /// control to trigger, that ability triggers an additional time." ([CR 603.2d]): "An ability
    /// may state that a triggered ability triggers additional times." "You" is the controller of
    /// the permanent that says this. Combat damage dealt to a planeswalker or battle, noncombat
    /// damage, and triggered abilities caused by a result of that damage (such as gaining life
    /// from lifelink) do not count. Felix Five-Boots.
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    YourCreatureHitsPlayer,
    /// "If a creature you control being dealt damage causes a triggered ability ... to trigger": a
    /// creature you control was dealt damage, in combat or not, whoever controls the source. "You"
    /// is the controller of the permanent that says this. An ability that triggers when a creature
    /// is dealt damage or when a source deals damage to one is caused by it
    /// ([CR 603.2d]): "An ability may state that a triggered ability triggers additional times."
    /// One that triggers on a result of the damage, such as life gained from lifelink or the
    /// creature dying, is not. Wayta, Trainer Prodigy.
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    DamageToYourCreature,
    /// "If a creature you control attacking causes a triggered ability ... to trigger": as
    /// [`TriggerCause::CreatureAttacking`], but only creatures declared as attackers by the
    /// controller of the permanent that says this. An opponent's attack that makes one of your
    /// abilities trigger, such as "whenever a creature attacks you", is not one. The creatures are
    /// that player's as they are declared, whoever owns them ([CR 508.1a]): "The chosen creatures
    /// must be untapped, they can't also be battles, and each one must either have haste or have
    /// been controlled by the active player continuously since the turn began." Wulfgar of
    /// Icewind Dale.
    ///
    /// [CR 508.1a]: https://yawgatog.com/resources/magic-rules/#R5081a
    ControlledCreatureAttacking,
    /// A permanent turning face up caused this trigger: "If turning a face-down permanent face up
    /// causes a triggered ability of a permanent you control to trigger, that ability triggers an
    /// additional time." ([CR 603.2d]): "An ability may state that a triggered ability triggers
    /// additional times." The permanent is any player's, however it was turned, and the one that
    /// says this may be the one that turned. An ability that triggers at another time and asks
    /// whether a permanent was turned face up this turn is not caused by it. Panoptic Projektor.
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    TurningFaceUp,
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
/// entering or leaving the battlefield, a creature dying, a creature attacking, a player
/// drawing a card or its controller casting or copying a spell caused ([`TriggerCause`]). Each static ability that says it adds one, so two make an ability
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
    /// Those of the permanent this one is attached to, whoever controls it: "If a triggered ability
    /// of equipped creature triggers, that ability triggers an additional time." ([CR 301.5a]):
    /// "The creature an Equipment is attached to is called the 'equipped creature.'" Attached to
    /// nothing, it names no abilities. Wizard's Staff.
    ///
    /// [CR 301.5a]: https://yawgatog.com/resources/magic-rules/#R3015a
    Host,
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
    /// Those of the permanents a resolving spell or ability names, whoever controls them then or
    /// later: "Choose another target creature you control. For as long as [this] remains tapped, if
    /// a triggered ability of that creature triggers, that ability triggers an additional time."
    /// Only [`crate::Effect::ChangeRule`] says it, always with [`TriggerCause::Any`], and each
    /// such effect adds one. Lwaxana Troi, Charming Guest.
    Object(Objects),
}

impl TriggerSources {
    /// Whether an ability about these sources may name `cause`, and with `wider` spells too or
    /// "another". "A spell or another permanent" is said of the permanents a filter accepts, and
    /// only moving the venture marker into a room has its ability trigger.
    pub(crate) const fn takes(&self, cause: TriggerCause, wider: bool) -> bool {
        match self {
            TriggerSources::Permanents(_) => true,
            TriggerSources::ThisOrAttached(_)
            | TriggerSources::Host
            | TriggerSources::ThisOrYourEmblem => !wider,
            TriggerSources::DungeonRoomsYouOwn | TriggerSources::Object(_) => {
                !wider && matches!(cause, TriggerCause::Any)
            }
        }
    }

    /// The filter its permanents must pass, if it has one.
    #[must_use]
    pub const fn filter(&self) -> Option<&Filter> {
        match self {
            TriggerSources::Permanents(filter) => Some(filter),
            TriggerSources::ThisOrAttached(filter) => Some(filter),
            TriggerSources::Host
            | TriggerSources::ThisOrYourEmblem
            | TriggerSources::DungeonRoomsYouOwn
            | TriggerSources::Object(_) => None,
        }
    }
}

impl TriggerCause {
    /// The filter its permanents, or for [`TriggerCause::CastOrCopySpell`] its spells, must pass,
    /// if it has one.
    #[must_use]
    pub const fn filter(&self) -> Option<&'static Filter> {
        match self {
            TriggerCause::PermanentEntering(filter)
            | TriggerCause::PermanentEnteringOrLeaving(filter)
            | TriggerCause::CastOrCopySpell(filter) => Some(filter),
            TriggerCause::Any
            | TriggerCause::CreatureDying
            | TriggerCause::CreatureAttacking
            | TriggerCause::YouGainLife
            | TriggerCause::CardDrawn
            | TriggerCause::YourCreatureHitsPlayer
            | TriggerCause::DamageToYourCreature
            | TriggerCause::ControlledCreatureAttacking
            | TriggerCause::TurningFaceUp => None,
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
