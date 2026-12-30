//! [`FaceDownEffect`]: the instructions that exile cards face down, or that put or turn
//! permanents face down, reached through [`KeywordEffect::FaceDown`].

use crate::characteristics::Subtype;
#[cfg(doc)]
use crate::effect::{Effect, KeywordEffect};
use crate::effect::{FaceDownWay, Objects, Players};

/// An instruction about cards exiled face down, or permanents put onto the battlefield or turned
/// face down (CR 406.3, CR 708).
#[derive(Clone, Copy, Debug)]
pub enum FaceDownEffect {
    /// "Exile [cards] face down" (see CR 406.3). Nobody may look at them for it, and only a player
    /// who knew a card before it moved still knows it, as the owner of one from their hand or the
    /// player who searched for it does.
    ExileFaceDown(Objects),
    /// "Exile [cards] face down", linked to the object whose ability it is, whose other abilities
    /// find them among "the cards exiled with this" ([`Objects::ExiledWithThis`]). No player looks
    /// at them ([CR 406.3]): "Cards “exiled face down” can’t be examined by any player except when
    /// instructions allow it." Once the source has left, the cards are linked to nothing
    /// ([CR 607.2a]): the other ability "refers only to cards in the exile zone that were put there
    /// as a result of an instruction to exile them in the first ability." Connecting the Dots.
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExileFaceDownLinked(Objects),
    /// "[Player] exiles [cards] face down", of cards that `viewer` "may look at ... for as long as
    /// they remain exiled" ([CR 406.3]): "once a player is allowed to look at a card exiled face
    /// down, that player may continue to look at that card until it leaves the exile zone". No one
    /// else may, the player whose cards they are among them. The outcome is the cards that are in
    /// exile. Outrageous Robbery.
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    ExileFaceDownSeenBy { cards: Objects, viewer: Players },
    /// "Exile [cards] face down. You may look at that card for as long as it remains exiled.":
    /// [`FaceDownEffect::ExileFaceDownLinked`], for cards that `viewer` may look at as
    /// [`FaceDownEffect::ExileFaceDownSeenBy`] says. Jacob Hauken, Inspector and the permanent it
    /// transforms into each say it, and what either exiled stays linked to the one permanent
    /// ([CR 712.15]): "When a double-faced permanent transforms or converts, it doesn't become a
    /// new object."
    ///
    /// [CR 712.15]: https://yawgatog.com/resources/magic-rules/#R71215
    ExileFaceDownLinkedSeenBy { cards: Objects, viewer: Players },
    /// "Exile [permanents] in a face-down pile, shuffle that pile, then cloak them"
    /// ([CR 701.24a]): "To shuffle a library or a face-down pile of cards, randomize the cards
    /// within it so that no player knows their order." So no opponent can tell which cloaked
    /// creature is which card. A token exiled this way does not come back ([CR 111.8]). The
    /// outcome is the permanents cloaked. Expose the Culprit.
    ///
    /// [CR 111.8]: https://yawgatog.com/resources/magic-rules/#R1118
    /// [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
    CloakShuffled(Objects),
    /// [`FaceDownEffect::CloakShuffled`] followed by "They enter tapped." ([CR 614.1c]): the
    /// permanents cloaked enter tapped. Become Anonymous.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    CloakShuffledTapped(Objects),
    /// "Exile these objects face down, shuffle that pile and manifest its cards": as
    /// [`FaceDownEffect::CloakShuffled`], but the cards are manifested, so they have no ward
    /// ([CR 701.40a]): "It becomes a 2/2 face-down creature card with no text, no name, no
    /// subtypes, and no mana cost." A card exiled this way is one that reached exile, so a token
    /// and a card a replacement effect put elsewhere stay where they are. The outcome is the
    /// permanents manifested. Ghastly Conscription.
    ///
    /// [CR 701.40a]: https://yawgatog.com/resources/magic-rules/#R70140a
    ManifestShuffled(Objects),
    /// "Return [cards] to the battlefield face down under their owners' control" ([CR 708.3]):
    /// "Objects that are put onto the battlefield face down are turned face down before they enter
    /// the battlefield". Each is a 2/2 creature that was neither manifested nor cloaked, so it has
    /// no ward and can't be turned face up for its mana cost. The outcome is the permanents
    /// returned. Yarus, Roar of the Old Gods.
    ///
    /// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
    ReturnFaceDown(Objects),
    /// "Return [cards] to the battlefield face down under [player's] control":
    /// [`FaceDownEffect::ReturnFaceDown`], under the control of the one player named and not of
    /// their owners. Ashcloud Phoenix.
    ReturnFaceDownUnder(Objects, Players),
    /// "Return [cards] to the battlefield under [player's] control face down and tapped. It's a
    /// 2/2 [subtype] artifact creature", as on Missy. They enter tapped, with the face the way
    /// names, which lists their characteristics (CR 708.2a). Only a way whose cards enter
    /// together, neither manifested nor cloaked, is well-formed.
    ReturnFaceDownTappedAs(Objects, Players, FaceDownWay),
    /// "Note the name of [card] and put it onto the battlefield face down", under your control, with
    /// the face `way` names. The permanent remembers the name for its ability with
    /// [`FaceDownEffect::MayCastCopyWithNotedName`] (see CR 607.2d). Magar of the Magic Strings.
    PutFaceDownWithNotedName { objects: Objects, way: FaceDownWay },
    /// "You may create a copy of the card with the noted name. You may cast the copy without paying
    /// its mana cost." A permanent with no noted name, such as a copy, does nothing.
    MayCastCopyWithNotedName,
    /// "Return [cards] to the battlefield face down under their owners' control. They're [subtype]
    /// lands" ([CR 708.2a], [CR 708.3]): each enters face down with only the land card type and
    /// `subtype` as its sole subtype, no name, no colors, no mana cost and no other abilities
    /// beyond the basic land type's intrinsic mana ability (CR 305.6). Not manifested, so it can't
    /// be turned face up for its mana cost. Yedora, Grave Gardener.
    ///
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    /// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
    ReturnFaceDownLand { cards: Objects, subtype: Subtype },
    /// "Turn [permanents] face down. They're [what the way lists]": [`Effect::TurnFaceDown`] with
    /// the characteristics of [`FaceDownWay::face`] in place of a plain 2/2's ([CR 708.2a]): "If a
    /// face-up permanent is turned face down by a spell or ability that doesn't list any
    /// characteristics for that object, it becomes a 2/2 face-down creature with no text, no name,
    /// no subtypes, and no mana cost." The way is one that is no keyword action
    /// ([`FaceDownWay::enter_together`]). Cyber Conversion.
    ///
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    TurnFaceDownAs(Objects, FaceDownWay),
}
