//! [`CostAction`]: what a cost part does to the object or objects it is paid with.

use super::CostPart;
use crate::counter::CounterKind;

/// How many counters [`CostAction::RemoveCounters`] removes.
///
/// The stack entry of an ability whose cost leaves the number open keeps it as its X, and the
/// effect reads it as [`crate::Amount::X`] where the card says X, and as
/// [`crate::PaidAmount::CountersPaid`] where it says "removed this way" or "that much".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Removed {
    /// "Remove two +1/+1 counters": the number the card prints, 2 or more.
    Exactly(u8),
    /// "Remove X storage counters", for the one X of the activated ability it is in, which its
    /// controller announces as they activate it ([CR 107.3a]): "If a spell or activated ability
    /// has a mana cost, alternative cost, additional cost, and/or activation cost with an {X},
    /// [-X], or X in it, and the value of X isn't defined by the text of that spell or ability,
    /// the controller of that spell or ability chooses and announces the value of X as part of
    /// casting the spell or activating the ability." X is at most the number of counters there
    /// (CR 118.3). Molten Slagheap and Cruel Sadist.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    X,
    /// "Remove any number of storage counters", none included ([CR 107.1c]): "If a rule or
    /// ability instructs a player to choose “any number,” that player may choose any positive
    /// number or zero". The player says how many as they announce the ability, as for X, which
    /// no player can tell from saying it as they pay. Fountain of Cho and Black Mana Battery.
    ///
    /// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
    AnyNumber,
    /// "Remove that many reprieve counters": as many as the amount says when the cost is asked
    /// for. Only an optional payment of an effect takes it, as that effect resolves
    /// ([CR 118.12]), so no spell or activated ability does. A source with fewer counters can't
    /// pay ([CR 118.3]): "A player can't pay a cost without having the necessary resources to
    /// pay it fully." Magnanimous Magistrate.
    ///
    /// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    For(&'static crate::Amount),
    /// "Remove all elixir counters": every counter of the kind there is as the cost is paid. It
    /// can be paid with none there. Essence Bottle and Molten Hydra.
    All,
}

/// What paying a cost part does to an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CostAction {
    /// [CR 701.26a](https://yawgatog.com/resources/magic-rules/#R70126a): "To tap a
    /// permanent, turn it sideways from an upright position. Only untapped permanents can be
    /// tapped." Of the object the cost is on, the tap symbol
    /// ([CR 107.5](https://yawgatog.com/resources/magic-rules/#R1075)): "The tap symbol in an
    /// activation cost means 'Tap this permanent.'"
    Tap,
    /// Of the object the cost is on, the untap symbol ([CR 107.6]): "The untap symbol in an
    /// activation cost means 'Untap this permanent.' A permanent that's already untapped can't
    /// be untapped again to pay the cost." Silkbind Faerie's "{1}{W/U}, {Q}: Tap target
    /// creature." and Pili-Pala's "{2}, {Q}: Add one mana of any color."
    ///
    /// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
    Untap,
    /// [CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a): "To sacrifice a
    /// permanent, its controller moves it from the battlefield directly to its owner's
    /// graveyard."
    Sacrifice,
    /// [CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a): "To discard a card,
    /// move it from its owner's hand to that player's graveyard." Only a card in a hand can
    /// be discarded, so an ability that discards the card it is on is activated from its
    /// owner's hand, as cycling is.
    Discard,
    /// "Put a card from your hand on top of your library" as a cost ([CR 601.2h]): the card
    /// moves privately from the activating player's hand to the top of their library.
    PutOnTop,
    /// [CR 701.13a](https://yawgatog.com/resources/magic-rules/#R70113a): "To exile an
    /// object, move it to the exile zone from wherever it is."
    Exile,
    /// Exile chosen cards from any player's graveyard (see [CR 701.13a]). Unlike
    /// [`CostAction::Exile`] with `Zone::Graveyard`, which takes only from the payer's own
    /// graveyard, this accepts cards in any graveyard. Thelon of Havenwood.
    ///
    /// [CR 701.13a]: https://yawgatog.com/resources/magic-rules/#R70113a
    ExileAny,
    /// "Exile two creature cards from a single graveyard" as a cost (see [CR 118.3]): "A player
    /// can't pay a cost without having the necessary resources to pay it fully." As
    /// [`CostAction::ExileAny`], except that all the cards are in one player's graveyard, so the
    /// first card chosen fixes it, and the cost can be paid only if one graveyard holds enough.
    /// Night Soil.
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    ExileFromOneGraveyard,
    /// [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a): "To reveal a card,
    /// show that card to all players for a brief time."
    Reveal,
    /// "Reveal the creature type you chose": shows every player the value the object the cost is on
    /// remembers of a secret choice ([`crate::ChoiceEffect::ChooseSecretly`]). Only the player who
    /// made that choice can pay it. The ability reads the value as the chosen one
    /// ([`crate::Filter::Chosen`]). A Killer Among Us.
    RevealChoice,
    /// "Reveal the player you chose": reveals, as payment, the opponent the object the cost is on
    /// remembers ([`crate::ChoiceEffect::RememberOpponentSecretly`]). Only the player who chose can
    /// pay it (see [CR 118.3]): "A player can't pay a cost without having the necessary resources
    /// to pay it fully." The ability reads the opponent as the chosen player
    /// ([`crate::Players::Chosen`]). Stalking Leonin.
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    RevealChosenOpponent,
    /// "Remove a [kind] counter from" it, or with no kind "Remove a counter from" it, as Loch
    /// Mare's and Flitterwing Nuisance's: a counter of any kind, which its player chooses as
    /// they pay where it has more than one kind (CR 601.2h). Of chosen permanents, one counter
    /// for each pick, and the same permanent may be picked again
    /// ([`CostPart::remove_counters_among`], [`CostPart::remove_any_counters_among`]).
    RemoveCounter(Option<CounterKind>),
    /// "Remove X counters from [a permanent]": the announced X counters, of any mix of kinds, all from
    /// the one permanent its player chooses ([`CostPart::remove_x_counters_from_one`]). X is at most
    /// the counters on whichever permanent has the most ([CR 118.3]): "A player can't pay a cost
    /// without having the necessary resources to pay it fully." Where the permanent has more
    /// counters than X and of several kinds, its player chooses the kind of each one as they pay.
    /// Moxite Refinery.
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    RemoveCountersFromOne,
    /// Return a permanent to its owner's hand.
    ReturnToHand,
    /// Return a permanent to its owner's hand to pay a beam me up cost ([CR 702.196b]): "If a
    /// creature can't be beamed up, its controller can't return it to its owner's hand to pay the
    /// portion of a beam me up cost that requires them to return a creature they control to its
    /// owner's hand." It is [`CostAction::ReturnToHand`] but for the permanents that may pay it:
    /// none that a rule change keeps from being beamed up
    /// ([`crate::PermanentRule::CantBeBeamedUp`]).
    ///
    /// [CR 702.196b]: https://yawgatog.com/resources/magic-rules/#R702196b
    BeamUp {
        /// Whether the permanent that gives the spell's card beam me up can't pay it either.
        not_granter: bool,
    },
    /// Put this permanent on the bottom of its owner’s library as a cost ([CR 601.2h]): "The
    /// player pays the total cost." The ability stays on the stack without it, and is the
    /// activating player's whoever owns the card ([CR 400.3]): "If an object would go to any
    /// library, graveyard, or hand other than its owner’s, it goes to its owner’s corresponding
    /// zone." Timestream Navigator.
    ///
    /// [CR 400.3]: https://yawgatog.com/resources/magic-rules/#R4003
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    Bottom,
    /// "Remove N [kind] counters from" it, for N of 2 or more ([`CostAction::RemoveCounter`]
    /// is the one-counter form). It can be paid only if the object has N counters of the kind
    /// ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay
    /// it fully." Experiment One's "Remove two +1/+1 counters from this creature", Mindless
    /// Automaton's and Golem Foundry's "Remove three charge counters from this artifact".
    ///
    /// With no kind, N counters of any kinds in total, chosen one at a time, as Loch Mare's
    /// "Remove two counters from this creature".
    ///
    /// Instead of a number the card may say X, any number or all of them ([`Removed`]).
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    RemoveCounters(Option<CounterKind>, Removed),
    /// "Put N [kind] counters on" it: every counter on the one object chosen, as blight's
    /// ([CR 701.68a](https://yawgatog.com/resources/magic-rules/#R70168a)): "To “blight N”
    /// means to put N -1/-1 counters on a creature you control." Wild Unraveling and
    /// Bogslither's Embrace both offer blight as a cost.
    PutCounters(CounterKind, u8),
    /// Put the announced X counters on one chosen permanent, as "blight X" does
    /// ([`CostPart::blight_x`]). An X of 0 changes nothing, whichever permanent is chosen. Soul
    /// Immolation.
    PutXCounters(CounterKind),
    /// "Choose" it, and nothing more ([`CostPart::Choose`]).
    Choose,
    /// "Exert [this]" ([CR 701.43a]): "To exert a permanent, you choose to have it not untap
    /// during your next untap step." It is done to the object the cost is on, as Basri,
    /// Tomorrow's Champion's "{W}, {T}, Exert Basri" does. It can always be paid
    /// ([CR 701.43b]): "A permanent can be exerted even if it’s not tapped or has already been
    /// exerted in a turn." The optional exert of an attacking creature is
    /// [`crate::Ability::exert`].
    ///
    /// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
    /// [CR 701.43b]: https://yawgatog.com/resources/magic-rules/#R70143b
    Exert,
    /// "Unattach [this Equipment]" ([CR 701.3d]): "To “unattach” an Equipment from a creature means
    /// to move it away from that creature so the Equipment is on the battlefield but is not
    /// equipping anything." Only of the Equipment that granted the ability
    /// ([`CostPart::unattach_granter`]), whoever controls it. It stays unattached if the ability is
    /// countered or doesn't resolve. Toralf's Hammer.
    ///
    /// [CR 701.3d]: https://yawgatog.com/resources/magic-rules/#R7013d
    Unattach,
    /// "Put distinct exiled cards owned by opponents into their owners' graveyards"
    /// ([`CostPart::process`]), which players call processing. The cards may be any opponent's,
    /// whatever exiled them, and each goes to its own owner's graveyard. Processor Assault.
    Process,
    /// "Put a card exiled with this [permanent] into its owner's graveyard"
    /// ([`CostPart::exiled_with_this_to_graveyard`]). The card is linked to the object the cost is
    /// on ([CR 607.2a]), whoever owns it: "The second ability refers only to cards in the exile
    /// zone that were put there as a result of an instruction to exile them in the first ability."
    /// An effect names the card as [`crate::Objects::Paid`]. Void Maw and Jester's Scepter.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    PutExiledWithThis,
}

impl CostAction {
    /// Whether the cards it takes may be in any player's graveyard, not the payer's alone.
    #[inline]
    pub const fn takes_from_any_graveyard(self) -> bool {
        matches!(
            self,
            CostAction::ExileAny | CostAction::ExileFromOneGraveyard
        )
    }
}

impl CostPart {
    /// "Put this permanent on the bottom of its owner's library", or of an ability that works in a
    /// graveyard, "Put this card from your graveyard on the bottom of your library".
    pub const BOTTOM: CostPart = CostPart::This(CostAction::Bottom);

    /// "Put a [filter] card from your hand on top of your library".
    pub const fn put_on_top(filter: crate::Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::PutOnTop,
            super::Chosen {
                zone: crate::Zone::Hand,
                filter,
                other: false,
                measure: super::Measure::Count(1),
            },
        )
    }
}

impl super::Cost {
    /// What kind of secret choice of its object paying it reveals, if it does
    /// ([`CostAction::RevealChoice`], [`CostAction::RevealChosenOpponent`]).
    pub const fn reveals_secret(&self) -> Option<crate::ChosenKind> {
        let parts = self.parts();
        let mut i = 0;
        while i < parts.len() {
            if matches!(parts[i], CostPart::This(CostAction::RevealChoice)) {
                return Some(crate::ChosenKind::CreatureType);
            }
            if matches!(parts[i], CostPart::This(CostAction::RevealChosenOpponent)) {
                return Some(crate::ChosenKind::Opponent);
            }
            i += 1;
        }
        None
    }
}
