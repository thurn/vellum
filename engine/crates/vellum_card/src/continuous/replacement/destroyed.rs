//! A permanent's destruction, or the loss of the game, replaced by an effect
//! ([`Replaced::Destroyed`], [`Replaced::LosingGame`]).

use super::{Replaced, Replacement, Rewrite};
use crate::ability::Ability;
use crate::effect::{Objects, Players};
use crate::filter::Filter;

impl Replacement {
    /// "If [objects] would be destroyed, instead [the ability's body]" ([CR 614.1a]): "Effects that
    /// use the word “instead” are replacement effects." `objects` is [`Objects::AttachedTo`], what
    /// the permanent with the ability is attached to: "if enchanted land would be destroyed". It
    /// replaces a destruction by an effect and one for damage ([CR 701.8b]): "The only ways a
    /// permanent can be destroyed are as a result of an effect that uses the word “destroy” or as
    /// a result of the state-based actions that check for lethal damage (see rule 704.5g) or
    /// damage from a source with deathtouch (see rule 704.5h)." A sacrifice is neither.
    ///
    /// The body is an instruction that asks nothing. "You" in it is the controller of the
    /// permanent with the ability, and [`Objects::TriggeredOn`] is the permanent that would have
    /// been destroyed, wherever the one with the ability has gone since: "that land".
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 701.8b]: https://yawgatog.com/resources/magic-rules/#R7018b
    pub const fn if_destroyed(objects: Objects) -> Replacement {
        Replacement {
            replaces: Replaced::Destroyed(objects),
            rewrite: Rewrite::Instead,
        }
    }

    /// "If another [permanent the filter accepts] would be destroyed, instead [the ability's body]":
    /// [`Replacement::if_destroyed`] for permanents this one is not attached to. The filter is read
    /// for the controller of the permanent with the ability, of each permanent as it is just before
    /// it would be destroyed, and need not say "another": the ability never saves its own permanent.
    /// One effect replaces the destruction of every such permanent, those destroyed together with
    /// its own permanent among them. (`Dr. McCoy, Surly Surgeon`)
    pub const fn if_another_destroyed(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::DestroyedMatching(objects),
            rewrite: Rewrite::Instead,
        }
    }

    /// "If you would lose the game, instead [the ability's body]" ([CR 614.1a]): "Effects that use
    /// the word “instead” are replacement effects." It replaces a loss as a state-based action and
    /// one that an effect states ([CR 104.3e]): "An effect may state that a player loses the game."
    /// It does not replace a concession, nor the loss that follows from another player's win. "You"
    /// in the body is the controller of the permanent with the ability, which stays where it is
    /// unless the body moves it. (Lich's Mirror)
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 104.3e]: https://yawgatog.com/resources/magic-rules/#R1043e
    pub const IF_YOU_WOULD_LOSE: Replacement = Replacement {
        replaces: Replaced::LosingGame(Players::You),
        rewrite: Rewrite::Instead,
    };

    /// "If this creature would be destroyed, regenerate it." ([`Rewrite::Regenerate`]): a
    /// destruction-replacement effect of the permanent's own, which does what a regeneration shield
    /// does ([CR 701.19b]) as often as the permanent would be destroyed. An effect that says it can't
    /// be regenerated destroys it (see CR 701.19c).
    ///
    /// [CR 701.19b]: https://yawgatog.com/resources/magic-rules/#R70119b
    pub const fn regenerates_if_destroyed() -> Replacement {
        Replacement {
            replaces: Replaced::Destroyed(Objects::This),
            rewrite: Rewrite::Regenerate,
        }
    }
}

impl Replaced {
    /// Whether this is a permanent's destruction.
    pub const fn is_destruction(self) -> bool {
        matches!(
            self,
            Replaced::Destroyed(_) | Replaced::DestroyedMatching(_)
        )
    }
}

impl Ability {
    /// Whether this replaces a destruction ([`Replacement::if_destroyed`]), so that its body may
    /// name what would have been destroyed.
    pub(crate) const fn replaces_destroyed(&self) -> bool {
        matches!(
            self.replacement(),
            Some(Replacement {
                replaces: Replaced::Destroyed(_) | Replaced::DestroyedMatching(_),
                ..
            })
        )
    }
}
