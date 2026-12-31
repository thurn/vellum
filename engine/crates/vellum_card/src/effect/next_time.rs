//! [`NextTime`]: instructions about the next time something would happen.

use super::{Effect, Objects, Players};
use crate::{TurnPhase, Types};

/// An effect that waits for the next time something happens to a player or a permanent, and ends
/// with it ([`crate::KeywordEffect::NextTime`]).
#[derive(Clone, Copy, Debug)]
pub enum NextTime {
    /// "[Player] skips their next untap step" (see [CR 614.10a]). It waits however many turns it
    /// takes, and two such effects skip two untap steps. Dovin, Architect of Law.
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    SkipUntapStep(Players),
    /// "[Player] skips their next draw step" (see [CR 614.10a]). It waits however many turns it
    /// takes, and two such effects skip two draw steps. Molten Firebird.
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    SkipDrawStep(Players),
    /// "[Player] skips their next [phase] phase" (see [CR 614.10a]). It waits however many turns
    /// it takes, and two such effects skip two occurrences of that phase. A phase already in
    /// progress cannot be skipped. Stonehorn Dignitary.
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    SkipPhase(Players, TurnPhase),
    /// "That player skips their next phase of this kind this turn" (see [CR 614.10a]). As
    /// [`NextTime::SkipPhase`], but the skip ends with the turn. Moment of Silence.
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    SkipPhaseThisTurn(Players, TurnPhase),
    /// "[Player] skips their next turn" (see [CR 614.10a]). It waits however many turns it takes,
    /// and two such effects skip the next two turns. A turn already in progress cannot be skipped.
    /// Magosi, the Waterveil.
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    SkipTurn(Players),
    /// "The next time [permanents] adapt this turn, they adapt as though they had no +1/+1
    /// counters on them" (see [CR 701.46a]). It is used up by that adapting even if the permanent
    /// had no counters. Biomancer's Familiar.
    ///
    /// [CR 701.46a]: https://yawgatog.com/resources/magic-rules/#R70146a
    AdaptAsBare(Objects),
    /// "The next time [permanents] would be destroyed this turn, remove all damage marked on it
    /// instead" (see [CR 614.8]). It isn't regeneration, so it neither taps the permanent nor removes
    /// it from combat, and an effect that says the permanent can't be regenerated doesn't stop it.
    /// Two of these on one permanent are used one at a time. Pyramids.
    ///
    /// [CR 614.8]: https://yawgatog.com/resources/magic-rules/#R6148
    SurviveDestruction(Objects),
    /// "During your next untap step, as you untap your permanents, return [permanents] to their
    /// owners' hands" (see [CR 502.3]). It is no trigger: it is part of the turn-based action, so
    /// nobody can respond. A permanent returns even if it could not untap or was untapped already,
    /// and one that has left the battlefield since is a new object and stays (see CR 400.7). "Your"
    /// is the controller of the ability, whoever controls the permanent then. If that player skips
    /// their untap step, it waits for the next one. Undiscovered Paradise.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    ReturnAsYouUntap(Objects),
    /// "Tap [objects]. Those [creatures] don't untap during [player]'s next untap step": mark
    /// every selected object for the named player's next untap even if it was already tapped
    /// (see [CR 502.3]). The set is chosen once, as this is carried out, and the named player is
    /// fixed then, so a permanent that changes controller untaps in its new controller's untap
    /// step and a blinked one is a new object (see [CR 400.7]). Sleep.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    TapAndSkipUntapOf { objects: Objects, player: Players },
    /// "[Objects] doesn't/don't untap during [player]'s next untap step", without tapping them
    /// (see [CR 502.3]). The set and the named player are fixed as this is carried out, so a
    /// permanent that changes controller still untaps in its new controller's untap step, and
    /// skips only the named player's next untap step if they control it then. Spectral Force.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    SkipUntapOf { objects: Objects, player: Players },
    /// "[Objects] doesn't/don't untap during its/their controller's next two untap steps" (see
    /// [CR 502.3]), `steps` of them, one or two. Each untap step of whoever controls the permanent
    /// then counts, also one in which it was untapped already, and two such effects at once use up
    /// the same steps. [`crate::Effect::SkipNextUntap`] says one step. Telekinesis.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    SkipUntaps { objects: Objects, steps: u8 },
    /// "[Permanents of these types] [player] controls don't untap during that player's next untap
    /// step" (see [CR 502.3]). Unlike [`crate::Effect::SkipNextUntap`], it names no objects: a
    /// permanent that arrives or changes controller before the step stays tapped too. One step
    /// uses it up, and it waits past a skipped one. Icebreaker Kraken.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    KeepTapped(Players, Types),
    /// "[Permanents of these types] don't untap during [player]'s next untap step" (see
    /// [CR 502.3]), whoever controls them: one of another player that would untap in that step, as
    /// Seedborn Muse says, stays tapped too. Otherwise as [`NextTime::KeepTapped`]. Blinding Beam.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    KeepAllTapped(Players, Types),
    /// "The next time you would lose the game this turn, instead [effect]" (see [CR 614.1a]):
    /// "Effects that use the word “instead” are replacement effects." It replaces one loss, for a
    /// state-based action or an effect that says "you lose the game", and ends with it or with the
    /// turn, and two such effects replace two losses. "You" is the player who controlled the spell or
    /// ability. It replaces neither a concession (see CR 104.3a) nor another player's win (see
    /// CR 104.2b), and it waits while that player can't lose the game (see CR 614.17). Stunning
    /// Reversal.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    LoseGame { instead: &'static Effect },
}
