//! [`NextSpellEffect`]: what is said of the next spell a player casts this turn, reached through
//! [`KeywordEffect::NextSpell`].

use crate::characteristics::Keywords;
#[cfg(doc)]
use crate::effect::KeywordEffect;
use crate::effect::{Amount, NextSpellFlash, Players};
use crate::filter::Filter;

/// An instruction about the next spell a player casts this turn, which that spell ends as it
/// becomes cast.
#[derive(Clone, Copy, Debug)]
pub enum NextSpellEffect {
    /// "The next spell [player] casts this turn can't be countered": a mark on the player until
    /// end of turn, which the next spell they cast takes with it as it becomes cast
    /// ([CR 601.2i]), so that the spell is under [`crate::CANT_BE_COUNTERED`]. A copy of a spell
    /// is not cast, so it takes no mark. Mistrise Village.
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    NextSpellCantBeCountered(Players),
    /// "The next spell [player] casts this turn has improvise" (or delve, or convoke): until end
    /// of turn or until they cast a spell, the player is under the rule change of
    /// [`crate::NEXT_SPELL_HAS`] for the keyword, so that it applies while that spell is paid
    /// for. It ends as the spell becomes cast, whether or not the spell used it
    /// ([CR 611.2f]): such effects "begin to apply at the time that player next puts an
    /// appropriate spell on the stack". A copy of a spell is not cast. The keywords are one of
    /// those three alone. Archway of Innovation.
    ///
    /// [CR 611.2f]: https://yawgatog.com/resources/magic-rules/#R6112f
    NextSpellHas(Players, Keywords),
    /// "The next spell [player] casts this turn costs {N} less to cast": until end of turn or until
    /// they cast a spell, the player is under the rule change of
    /// [`crate::NEXT_SPELL_COSTS_LESS`] for N, so that it is among the reductions of that spell's
    /// total cost ([CR 601.2f]). It ends as the spell becomes cast, whether or not the spell had
    /// generic mana to reduce. Two such effects both reduce the same spell. A copy of a spell is
    /// not cast. Peerless Samurai.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    NextSpellCostsLess(Players, u8),
    /// "The next [kind of] spell [player] casts this turn can be cast as though it had flash", and
    /// what else is said of that spell ([`NextSpellFlash`]). Quicken, Savage Summoning.
    NextSpellMayFlash(NextSpellFlash),
    /// "The next [kind of] spell [player] casts this turn can be cast without paying its mana cost"
    /// ([CR 118.9]), of a [`crate::RuleChange::cast_without_paying`] for "you" from any zone, which
    /// says the kind of spell ([`super::super::free_spells`]). Until end of turn, or until that spell
    /// becomes cast, the player is under the rule change. The spell ends it even if its mana cost
    /// was paid ([CR 611.2f]), and one of another kind leaves it. World War Hulk. The rule change may
    /// name spells "of the chosen type", a card type its source chose as it entered
    /// ([`super::super::names_chosen_card_type`]): Apex Observatory.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    /// [CR 611.2f]: https://yawgatog.com/resources/magic-rules/#R6112f
    NextSpellFree(Players, &'static crate::RuleChange),
    /// Give the next matching spell this turn one instance of storm as it is cast ([`super::super::storm_spells`]).
    NextSpellHasStorm(Players, &'static crate::RuleChange),
    /// Reduce the next spell's generic cost this turn by the resolved amount.
    NextSpellReduction(Amount),
    /// Offer life equal to mana value instead of the next spell's mana cost this turn.
    NextSpellLifeCost,
    /// Give the next matching spell cascade this turn.
    NextSpellCascade(Filter),
    /// Give the next spell that player casts this turn cascade.
    NextCascadeFor(Players),
}
