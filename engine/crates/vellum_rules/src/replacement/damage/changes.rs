//! The replacement and prevention effects that apply to damage ([CR 616.1], see the parent
//! module): where each comes from and what it does.
//!
//! Implements: none. The damage rules are the parent module's.
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use super::Removal;
use crate::card::ObjectAbility;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::CounterKind;
use vellum_card::AbilityIx;

/// A replacement or prevention effect of damage, by where it comes from: what [CR 614.5]
/// counts as having applied. "A replacement effect doesn't invoke itself repeatedly; it gets
/// only one opportunity to affect an event or any modified events that may replace that
/// event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Key<S> {
    /// The recipient's protection.
    Protection,
    /// The single prevention effect of the recipient's shield counters (CR 122.1c).
    ShieldCounter,
    /// A shield of the Effects store, by its timestamp.
    Shield(u16),
    /// A redirection by its timestamp and the permanent chosen as it resolved.
    Redirect(u16, S),
    /// A redirection to a player, by its timestamp.
    RedirectToPlayer(u16, Seat),
    /// A static ability of a permanent, which may be one of a card under it.
    Ability(S, ObjectAbility),
}

/// What an effect that applies does to the damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Change {
    /// Prevents all of it without using up a shield.
    PreventAll,
    /// Prevents what the shield can, and something follows for the player who made it or its target.
    PreventLinked,
    /// Uses up a shield that prevents the next instance of damage (see [CR 615.8]),
    /// "regardless of how much damage that is."
    ///
    /// [CR 615.8]: https://yawgatog.com/resources/magic-rules/#R6158
    PreventNextTime,
    /// Prevents up to what is left of a shield of an amount (see [CR 615.7]).
    ///
    /// [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157
    PreventSome,
    /// Prevents N of it, or of what each token of a stack deals of it, without using up a shield.
    PreventEach(u32),
    /// [`Change::PreventEach`], if the controller of the permanent with the ability chooses to
    /// ([`may_prevent`]).
    MayPreventEach(u32),
    /// Prevents N of it, or of what each token of a stack deals of it, and counts that against what
    /// the ability prevents of all the damage of its source at one time ([`per_source`]).
    PreventOfSource(u32),
    /// Prevents all but N of it, or of what each token of a stack deals of it.
    PreventAllBut(u8),
    /// Prevents what each of some tokens of a stack deals of it, those that deal N or less each, while
    /// others deal more ([`limits`](super::limits)). [`Change::PreventAll`] says it of all of them.
    PreventUpTo(u8),
    /// Has the source, or each token of a stack, that would deal more than N of it deal N
    /// ([`vellum_card::Rewrite::AtMost`]).
    AtMost(u8),
    /// Halves it, rounded down, or what each token of a stack deals of it: by preventing half of it,
    /// rounded up, or by having its source deal half as much instead.
    Half { prevents: bool },
    /// Multiplies it by N.
    Multiply(u8),
    /// [`Change::Multiply`] of all the damage one permanent deals at one time, which uses the effect
    /// up ([`Prevented::used_up`]).
    MultiplyNext(u8),
    /// Makes it N, or N from each token of a stack that would deal some of it.
    Exactly(u8),
    /// Adds N to it, or to what each token of a stack deals of it: "it deals that much damage plus
    /// N instead".
    Plus(u32),
    /// Takes N from it, or from what each token of a stack deals of it, to none at the least: "it
    /// deals that much damage minus N instead". No prevention (see CR 614.1a).
    Less(u32),
    /// Raises it to N, which it was below as the effects that apply were found: "that source
    /// deals damage equal to [this]'s power instead".
    AtLeast(u32),
    /// Deals it to the permanent with the ability, or to that permanent's host, instead of to
    /// the player or permanent it would be dealt to ([CR 614.9]): "Some effects replace damage dealt to one battle, creature,
    /// planeswalker, or player with the same damage dealt to another battle, creature,
    /// planeswalker, or player; such effects are called redirection effects."
    ///
    /// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
    RedirectTo { to_this: bool },
    /// Deals the damage to the permanent chosen as the effect began (see CR 614.9).
    RedirectToChosen,
    /// Deals it to the controller of the permanent it would be dealt to ([`to_controller`]).
    RedirectToController,
    /// Deals it to the controller of its source ([`vellum_card::Rewrite::DealtToSourceController`]).
    RedirectToSourceController,
    /// Deals as much of it as is left of the effect to what was chosen as the effect began, and
    /// uses that much up ([`redirect_next`]).
    RedirectNext,
    /// Deals all of it, and the rest of the damage dealt at the same time, to what was chosen as the
    /// effect began or to the controller of its source, and ends the effect ([`redirect_event`]).
    RedirectNextEvent,
    /// Leaves all of it, and the spell that began the effect deals as much to the controller of its
    /// source at the same time, which uses the effect up ([`by_maker`]). No prevention.
    AlsoDealt,
    /// Removes that many counters of this kind from the permanent that began the effect instead
    /// ([`by_maker`]). No prevention, so it replaces damage that can't be prevented too.
    RemoveCounters { kind: CounterKind },
    /// Deals all of it to the effect's controller, if they choose to ([`may_take`]).
    MayTake,
    /// The prevention effect of shield counters ([CR 122.1c]): "If damage would be dealt to
    /// this permanent, prevent that damage and remove a shield counter from it." It removes
    /// one counter however many the permanent has, unless [`Damage::shielded`] says one was
    /// already removed for damage dealt at the same time. With `prevents` unset the damage
    /// can't be prevented, and only the counter is removed ([CR 615.12]): "any additional
    /// effects they have will take place."
    ///
    /// [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    ShieldCounter { prevents: bool },
    /// Prevents all of it, and that many counters of this kind go on the permanent it would be
    /// dealt to ([`prevented`]). With `prevents` unset the damage can't be prevented, and only
    /// the counters are put (see CR 615.12).
    PreventForCounters { kind: CounterKind, prevents: bool },
    /// Puts that many counters of this kind on the permanent it would be dealt to instead, by the
    /// controller of the permanent with the ability. No prevention, so it replaces damage that
    /// can't be prevented too.
    AsCounters { kind: CounterKind },
    /// Puts that many counters of this kind on the permanent with the ability instead. As with
    /// [`Change::AsCounters`], it is no prevention.
    AsCountersOnThis { kind: CounterKind },
    /// Prevents all of it, and one counter of this kind goes on the permanent with the ability
    /// ([`prevented`]). With `prevents` unset the damage can't be prevented, and only the counter
    /// is put (see CR 615.12).
    PreventForCounter { kind: CounterKind, prevents: bool },
    /// Prevents all of it and removes counters of this kind ([`prevented`]). They are removed
    /// even when the damage can't be prevented (see CR 615.12).
    PreventForRemoval {
        removes: (CounterKind, Removal),
        prevents: bool,
    },
    /// Prevents all of it, and the reflexive ability at this place of the same face triggers for
    /// that amount ([`prevented`]). It applies only to damage that can be prevented.
    PreventForTrigger { then: AbilityIx },
    /// Prevents all of it, and then does this for the damage prevented ([`prevented`]). It applies
    /// only to damage that can be prevented, as it counts only what was "prevented this way".
    PreventAndThen(Follows),
    /// [`Change::PreventAndThen`] by a shield that is not used up, which the player `you` made
    /// ([`shield_follows`]).
    PreventByShieldAndThen {
        follows: Follows,
        you: Seat,
        prevents: bool,
    },
    /// Prevents all of it, and the owner of the permanent it would be dealt to shuffles that
    /// permanent into their library ([`super::prevented`]). With `prevents` unset the damage can't
    /// be prevented, and the permanent is shuffled away all the same (see CR 615.12).
    PreventForShuffle { prevents: bool },
    /// Prevents or replaces all of it, and these players each mill that many cards
    /// ([`prevented`]). With `prevents` unset the damage can't be prevented, and the cards are
    /// milled all the same (see CR 615.12). `cards` says whether they exile the cards instead.
    PreventForMill {
        /// Who mills, and how many cards for each damage.
        mills: (crate::PlayerSet, u8),
        prevents: bool,
        cards: Taken,
    },
    /// Prevents all of it, and the controller of the permanent with the ability and the player it
    /// would be dealt to each draw half that many cards, rounded down ([`prevented`]). With
    /// `prevents` unset the damage can't be prevented, and the cards are drawn all the same (see
    /// CR 615.12).
    PreventForDraw { prevents: bool },
    /// Prevents all of it, and the controller of its source draws that many cards ([`prevented`]).
    /// It applies only to damage that can be prevented.
    PreventForSourceDraw,
    /// Prevents all of it, and an opponent chosen by the controller of the permanent it would be
    /// dealt to gains control of that permanent ([`prevented`]). With `prevents` unset the damage
    /// can't be prevented, and the permanent changes hands all the same (see CR 615.12).
    PreventForControl { prevents: bool },
    /// The controller of the permanent it would be dealt to sacrifices that many permanents instead
    /// ([`prevented`]). No prevention, so it replaces damage that can't be prevented too.
    InsteadSacrifice,
    /// Uses up the effect, which destroys the permanent it would be dealt to instead
    /// ([`destroy_next`]). No prevention, so it replaces damage that can't be prevented too.
    DestroyInstead,
}

impl Change {
    /// Whether it deals the damage to another permanent or player (see CR 614.9).
    pub(super) fn redirects(self) -> bool {
        matches!(
            self,
            Self::RedirectTo { .. }
                | Self::RedirectToChosen
                | Self::RedirectToController
                | Self::RedirectToSourceController
                | Self::RedirectNext
                | Self::RedirectNextEvent
                | Self::MayTake
        )
    }
}

impl Change {
    /// Whether it prevents the damage and has cards drawn for it.
    pub(super) fn has_cards_drawn(self) -> bool {
        matches!(
            self,
            Change::PreventForDraw { .. } | Change::PreventForSourceDraw
        )
    }
}

/// What becomes of the cards that players take for damage prevented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Taken {
    /// Milled, or with `instead` milled in place of damage that nothing prevents.
    Mill { instead: bool },
    /// Milled, and as many of these counters go on the permanent with the ability.
    MillForCounters(CounterKind),
    /// Exiled from the top of the library, or with `instead` exiled in place of damage that nothing
    /// prevents.
    ExileTop { instead: bool },
    /// Exiled from the graveyard, of the player's choice.
    ExileFromGraveyard,
    /// The same, and a player whose graveyard holds fewer loses the game.
    ExileFromGraveyardOrLose,
}

/// What an ability does for each 1 damage that it prevented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Follows {
    /// Its controller gains 1 life ([`vellum_card::Rewrite::PreventAndGainLife`]).
    GainLife,
    /// A counter of this kind goes on the permanent that would be dealt the damage
    /// ([`vellum_card::Rewrite::PreventAndAddCountersToDamaged`]).
    Counters(CounterKind),
    /// Its controller creates one of this token
    /// ([`vellum_card::Rewrite::PreventAndCreateTokens`]).
    Tokens(vellum_card::AddedToken),
}

/// An effect that applies to the damage now: where it comes from, what it does, the shield's
/// place in the store for a shield, and the object a player choosing an order is shown for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Candidate<S> {
    pub(super) key: Key<S>,
    pub(super) change: Change,
    pub(super) at: usize,
    pub(super) shown: Option<S>,
}

/// The scratch lists in [`replaced`] hold this many effects in `Small` and grow in `Large`.
pub(super) const MOST: usize = 16;

/// The effects that have applied to one damage.
pub(super) type Applied<L> = <L as Layout>::Queue<Option<Key<<L as Layout>::Slot>>, MOST>;

pub(super) type Candidates<L> = <L as Layout>::Queue<Option<Candidate<<L as Layout>::Slot>>, MOST>;
