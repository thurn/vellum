//! What a look at the top of a library takes from the cards looked at.

#[allow(unused_imports, reason = "the documentation links them")]
use super::LibraryRest;
use super::{Choose, ChooseTotal, PutTo};
use crate::effect::{Amount, Condition, Players};
#[allow(unused_imports, reason = "the documentation links them")]
use crate::effect::{Effect, Objects};
use crate::filter::Filter;

/// Which of the cards a player looks at they take into their hand ([`Effect::Dig`]).
#[derive(Clone, Copy, Debug)]
pub enum Taken {
    /// Take none into your hand.
    None,
    /// "Put [up to] [n] [filter] cards from among them [somewhere]": that many cards the
    /// filter accepts, of the player's choice, or all of them if there are no more (CR 609.3),
    /// moved together. See [`Choose`].
    Choose(&'static Choose),
    /// [`Taken::Choose`] of at most `amount` cards, not of its count (see CR 107.3a).
    ChooseAmount(&'static Choose, &'static Amount),
    /// "Reveal the top [n] cards of your library. You may put any number of [filter] cards from
    /// among them [somewhere]": a [`Taken::Choose`] of cards that every player is shown first
    /// ([CR 701.20a]): "To reveal a card, show that card to all players for a brief time." The
    /// rest are all the cards still in the library, with a card chosen that could not enter the
    /// battlefield, such as an Aura with nothing to enchant.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    ChooseRevealed(&'static Choose),
    /// [`Taken::ChooseRevealed`] under a total mana value of `budget` or less, limiting the count too.
    ChooseRevealedTotal {
        choice: &'static Choose,
        budget: &'static Amount,
    },
    /// "From among those cards", of the ones the effect looked at with an earlier
    /// [`Effect::LookAt`] and not of the top of the library again, `look` of them: Birthing
    /// Ritual's "Look at the top seven cards of your library. Then you may sacrifice a creature.
    /// If you do, you may put a creature card ... from among those cards onto the battlefield".
    /// Where the sacrifice shuffled the library, as Darksteel Colossus's does, those cards are
    /// new objects the effect can't find ([CR 701.20d]): "If cards in a player's library are
    /// shuffled or otherwise reordered, any revealed cards that are reordered stop being revealed
    /// and become new objects." So it takes none, and there is no rest.
    ///
    /// [CR 701.20d]: https://yawgatog.com/resources/magic-rules/#R70120d
    ChooseLooked(&'static Choose),
    /// [`Taken::Choose`] of the first, "then" of the second from among the cards left.
    ChooseThen(&'static Choose, &'static Choose),
    /// [`Taken::ChooseThen`] of cards that every player is shown first ([CR 701.20a]): "To
    /// reveal a card, show that card to all players for a brief time." A card that both
    /// picks accept may be either one's. In the Presence of Ages.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    ChooseThenRevealed(&'static Choose, &'static Choose),
    /// [`Taken::Choose`] of the first; "if you don't", of the second, from among the same
    /// cards ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The
    /// controller of the spell or ability follows its instructions in the order written."
    /// Planar Genesis.
    ChooseElse(&'static Choose, &'static Choose),
    /// "Put any number of [cards] with total mana value N or less from among them
    /// [somewhere]". See [`ChooseTotal`].
    ChooseTotal(&'static ChooseTotal),
    /// Put `base` cards into hand, or `instead` if the condition holds before taking any.
    PutIf {
        base: u8,
        condition: &'static Condition,
        instead: u8,
    },
    /// "Put [amount] cards from among them into your hand", the number read as the instruction
    /// applies (see CR 608.2h), or all of them if there are fewer
    /// ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "If an effect attempts
    /// to do something impossible, it does only as much as possible."
    IntoHand(&'static Amount),
    /// Reveal all the cards, then optionally put one card the filter accepts into hand.
    MayTakeRevealed(Filter),
    /// "You may cast a spell with mana value less than [amount] from among them without paying
    /// its mana cost." The player casts it as the ability resolves (see CR 608.2g), and the
    /// cards not cast are the rest. The outcome is the spell cast.
    MayCastFreeBelow(&'static Amount),
    /// [`Taken::MayCastFreeBelow`] with no limit: "You may cast a spell from among them without
    /// paying its mana cost." Aetherworks Marvel.
    MayCastFree,
    /// "Reveal the top card of your library. You may cast it without paying its mana cost if it's a
    /// spell with [mana value less than amount]. If you don't cast it, put it into your hand", the
    /// last by [`LibraryRest::Hand`]. Rashmi, Eternities Crafter.
    RevealMayCastBelowOrHand(&'static Amount),
    /// "Exile up to [max] [filter] cards from among them, then shuffle. [Chooser] may choose one of
    /// the exiled cards and put it onto the battlefield under their control. Put the rest onto the
    /// battlefield under your control." The outcome is the exiled cards. Dubious Challenge.
    ExileThenShare {
        filter: &'static Filter,
        max: u8,
        chooser: &'static Players,
    },
    /// [`Taken::MayCastFreeBelow`] of cards revealed first (see CR 701.20a), the amount
    /// itself included. Sunbird's Invocation.
    RevealMayCastFreeAtMost(&'static Amount),
    /// Reveal all the cards, then for each card type, optionally put a card of that type
    /// into hand. A card with multiple types can count for any one of them.
    OneOfEachType,
    /// As [`Taken::OneOfEachType`], restricted to card types among noncreature spells the
    /// player cast this turn.
    OneOfEachCastNoncreatureType,
    /// "Reveal the top N cards of your library. For each card type, you may exile a card of
    /// that type from among them." As [`Taken::OneOfEachType`], but the cards are exiled and
    /// linked to the source ([CR 607.2a]), so that later instructions name those still in
    /// exile as [`crate::Objects::ExiledWithThis`]. The outcome is the exiled cards.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExiledOneOfEachType,
    /// "Reveal them. Choose a card of each of these kinds" (a [`crate::Filter::AnyOf`]), "put one
    /// of the chosen cards onto the battlefield, the other chosen cards into your hand". As many
    /// kinds are filled as can be and no card for two ([CR 609.3]), and one chosen permanent card
    /// goes to `first`. Selective Adaptation.
    ///
    /// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
    OneOfEachThenOne {
        kinds: &'static Filter,
        first: PutTo,
        others: PutTo,
    },
    /// "Reveal the top N cards of your library. You may put a creature card and/or a land card
    /// from among them [somewhere]": the filter is a [`Filter::AnyOf`] of the kinds named, and
    /// the player may take one card for each, in their order. The cards taken are moved together,
    /// so permanents enter at the same time ([CR 608.2c]): "The controller of the spell or ability
    /// follows its instructions in the order written." A card of two of the kinds counts for the
    /// one it is taken for. A card taken that could not enter the battlefield goes with the rest,
    /// as after [`Taken::ChooseRevealed`]. Ojer Kaslem, Deepest Growth.
    ///
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    OneOfEach(&'static Filter, PutTo),
    /// "You may reveal an Angel card, a Demon card, and/or a Dragon card from among them and put
    /// them into your hand": as [`Taken::OneOfEach`], but the cards are only looked at
    /// ([CR 701.20e]), so the other players see the chosen ones alone, each revealed as it goes
    /// to hand ([CR 701.20a]). Kaalia, Zenith Seeker.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    /// [CR 701.20e]: https://yawgatog.com/resources/magic-rules/#R70120e
    OneOfEachLooked(&'static Filter),
    /// One card of each of [`Filter::COLOR_PAIRS`] to hand, all revealed (Niv-Mizzet Reborn).
    OneOfEachColorPair,
    /// "Exile [n] of them face down", or all of them if there are fewer (CR 609.3), as hideaway
    /// says of one
    /// ([CR 702.75a](https://yawgatog.com/resources/magic-rules/#R70275a)): "look at the top N
    /// cards of your library. Exile one of them face down and put the rest on the bottom of
    /// your library in a random order." The player chooses among the cards looked at, and each
    /// is linked to the ability's source as [`crate::Effect::ExileLinked`] links a card, so the
    /// source's other abilities find it as [`crate::Objects::ExiledWithThis`]. The outcome is
    /// the exiled cards. The player who exiled a card keeps knowing it (see CR 406.3), and its
    /// owner does not see it. Shelldock Isle, Mosswort Bridge, Fight Rigging and Rabble Rousing
    /// exile one, and Black Cat, Cunning Thief two.
    FaceDown(u8),
    /// "Reveal the group and put every match at the stated destination": every card is
    /// revealed (CR 701.20a), and each one `filter` accepts goes to `to`, with nothing to
    /// choose. The rest go where the dig's `rest` says. Depala, Pilot Exemplar's "reveal the
    /// top X cards of your library, put all Dwarf and Vehicle cards from among them into your
    /// hand". The outcome is the cards taken.
    RevealAllMatching { filter: Filter, to: PutTo },
    /// "Reveal the top [n] cards. Put a random [card] from among them [somewhere]": every card
    /// is revealed (CR 701.20a), and one of those `filter` accepts, picked uniformly at random,
    /// goes to `to`, with nothing to choose. With none it accepts, nothing is taken. The rest go
    /// where the dig's `rest` says. The outcome is the card taken. Getaway Barrel.
    RandomRevealed { filter: Filter, to: PutTo },
    /// "Reveal the top [n] cards. Put one of them into your hand. Then choose an opponent. They
    /// put one on the bottom of your library. Then you put one into your hand", and so on in
    /// turn until the last goes to your hand, as Memories Returning says (see CR 608.2c: "The
    /// controller of the spell or ability follows its instructions in the order written").
    /// `other` is who takes turns with you. With fewer cards the order is the same and stops
    /// when none is left (CR 609.3).
    Alternate { other: Players },
    /// "Separate them into a face-down pile and a face-up pile. An opponent chooses one of those
    /// piles. Put that pile into your hand and the other into your graveyard." The player who
    /// looked puts each card into one pile ([CR 700.3a]): "Each of the affected objects must be
    /// put into exactly one of those piles, unless the effect specifies otherwise." `chooser` is
    /// who chooses a pile: with [`Players::EachOpponent`], the player picks which opponent (see
    /// CR 608.2d). It is a reference because a second [`Players`] held here would make every
    /// [`Effect`] larger. The outcome is the cards of the pile put into the hand.
    ///
    /// [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a
    FaceDownPile { chooser: &'static Players },
    /// "Reveal the top five cards of your library and separate them into two piles. An opponent
    /// chooses one of those piles. Put that pile into your hand and the other into your
    /// graveyard": every card is revealed first, then the piles are made and chosen as for
    /// [`Taken::FaceDownPile`], but both lie face up. The outcome is the cards of the other pile
    /// that reached the graveyard, which a "for each card put into your graveyard this way"
    /// counts as [`Amount::ThatMany`]. Intrude on the Mind.
    RevealedPiles { chooser: &'static Players },
    /// Like [`Taken::RevealedPiles`], but the player puts one card from the chosen pile into
    /// their hand and all other revealed cards on the bottom of their library in any order.
    OneFromRevealedPileRestBottom { chooser: &'static Players },
    /// "Choose an opponent. They look at the top [n] cards of your library and separate them into
    /// a face-down pile and a face-up pile. Put one pile into your hand and the other into your
    /// graveyard": [`Taken::FaceDownPile`] with the roles swapped. `separator` looks and makes
    /// the piles ([CR 700.3a]), and the player whose library it is chooses the pile. With
    /// [`Players::EachOpponent`], that player picks which opponent. The outcome is the cards of
    /// the pile put into the hand. Sauron's Ransom.
    ///
    /// [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a
    SeparatedBy { separator: &'static Players },
    /// [`Taken::RevealedPiles`] with the roles swapped: "An opponent separates those cards".
    OpponentSeparatesPiles,
    /// Two piles of the look's count each, exiled face down, of which `chooser` picks yours.
    ExiledPiles { chooser: &'static Players },
    /// "[Opponent] looks at the top [n] cards of your library and separates them into two face-down
    /// piles. Exile one of those piles. Search the other pile for a card, put it into your hand,
    /// then shuffle the rest of that pile into your library" (Phyrexian Portal). `separator` looks
    /// and makes the piles, either of which may be empty, and the player whose library it is knows
    /// only how many cards each has. With fewer than [n] cards in the library the card's condition
    /// keeps it from happening. The outcome is the card put into the hand.
    SearchOneOfTwoPiles { separator: &'static Players },
    /// "Exile any number of them in a face-down pile and the rest in a face-up pile. Defending
    /// player chooses one of those piles. Put that pile into your hand": the player who looked
    /// makes the piles, either of which may be empty ([CR 700.3d]), and `chooser` picks one of
    /// them, seeing the cards of the face-up pile and how many the other has. The pile that was not
    /// chosen stays in exile, its cards face down if they were, so the look's rest, which is
    /// [`LibraryRest::Graveyard`] as for the other piles, names no card. The outcome is the cards
    /// of the pile put into the hand. The Celestial Toymaker.
    ///
    /// [CR 700.3d]: https://yawgatog.com/resources/magic-rules/#R7003d
    ExiledFaceDownPile { chooser: &'static Players },
}
