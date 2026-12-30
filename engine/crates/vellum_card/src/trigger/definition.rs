//! The event, subject, player and timing of a triggered ability.

use super::{CastNumber, Subject, TriggerEvent};
use crate::continuous::Duration;
use crate::effect::Players;
use crate::mana::ManaCost;

/// What a triggered ability triggers on
/// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)): "Whenever a game event
/// or game state matches a triggered ability's trigger event, that ability automatically
/// triggers."
///
/// A product, so that a card says a new trigger with entries that exist: "whenever an
/// opponent casts a noncreature spell" is [`TriggerEvent::Casts`], a filter and
/// [`Players::EachOpponent`], not an entry of its own. The engine matches a trigger by its
/// event's kind, and a game's card table refuses a product no code of the engine matches
/// (`vellum_kernel`'s `TableError::Trigger`), so a definition that compiles and builds a
/// table triggers as it reads.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "batching and delayed timing describe separate properties"
)]
pub struct Trigger {
    /// What happens.
    pub event: TriggerEvent,
    /// An alternative event for the same ability, with its own subject and player.
    pub alternative: Option<&'static Trigger>,
    /// Which object it happens to or which does it, for an event that has one.
    pub subject: Subject,
    /// Which player it happens to or who does it, for an event that has one: any of these
    /// players, read for the ability's controller. [`Players::EachPlayer`] is "a player",
    /// whoever it is, and what a trigger says of an event that has no player.
    pub whose: Players,
    /// Whether one simultaneous zone change counts as a single occurrence for this ability.
    pub batched: bool,
    /// Whether this is a delayed triggered ability, which an effect makes and no object has
    /// printed ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)): "An effect
    /// may create a delayed triggered ability that can do something at a later time." It is
    /// said like any other, with the word "next", and triggers once
    /// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)): "A delayed
    /// triggered ability will trigger only once--the next time its trigger event
    /// occurs--unless it has a stated duration".
    pub delayed: bool,
    /// Whether a delayed step trigger waits for the next turn's occurrence of that step, or
    /// for [`Players::You`], for that step of its controller's next turn: the first turn of
    /// theirs to begin after the one in which the ability was created
    /// ([`Trigger::your_next_turn_step`]).
    pub next_turn: bool,
    /// Whether this delayed ability can trigger only in the extra turn an effect schedules.
    pub exact_turn: bool,
    /// Whether a one-shot delayed trigger expires with the turn that created it.
    pub this_turn: bool,
    /// Whether it waits for the step of the phase just added ([`Trigger::beginning_of_that_combat`]).
    pub that_phase: bool,
    /// The ordinal and scope of a cast event, if this trigger counts spells this turn.
    pub cast_number: Option<CastNumber>,
    /// How long a delayed triggered ability with a stated duration lasts ([`Trigger::until`]):
    /// it triggers every time its event happens until then, not once
    /// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)).
    pub until: Option<Duration>,
    /// Whether this delayed trigger happens only to an object with the card name that the
    /// resolution making it chose ([`Trigger::with_the_chosen_name`]).
    pub chosen_name: bool,
    /// Whether this delayed trigger happens only to a spell of the creature type that the
    /// resolution making it chose ([`Trigger::of_the_chosen_type`]). On a "becomes blocked by"
    /// trigger the chosen value is the blocker's color ([`Trigger::of_the_chosen_color`]).
    pub chosen_type: bool,
    /// "Whenever you and/or at least one permanent you control becomes the target": you count
    /// beside the permanents the subject accepts, and one spell or ability that targets any
    /// of them triggers it once ([`Trigger::or_you`]). Leyline of Combustion.
    pub or_you: bool,
    /// What the player this delayed ability is about may pay, any time they have priority before it
    /// triggers, to stop it from triggering ([`Trigger::cancelable_by`]). Of a
    /// [`Trigger::paid_action`], what its controller may pay to carry out its effect.
    pub cancel_cost: Option<ManaCost>,
}
