//! Documentation for the rule changes about casting from the top of a library ([`super::Governed`]).
//!
//! # `CastTopWithCounter`
//!
//! "You may cast [filter] spells from the top of your library. If you cast a creature spell this
//! way, that creature enters with an additional [kind] counter on it." ().
//!
//! "You may cast Mutant, Ninja, or Turtle spells from the top of your library. If you cast a creature
//! spell this way, that creature enters with an additional +1/+1 counter on it." It permits the casts
//! that [`Governed::CastFromLibraryTop`](super::Governed::CastFromLibraryTop) does, for the card's own
//! costs and at its normal timing, any number of times. Only a creature cast via this top-card
//! permission enters with that additional counter ([CR 614.1c]): "Effects that read “[This permanent]
//! enters with . . . ,” “As [this permanent] enters . . . ,” or “[This permanent] enters as . . . ” are
//! replacement effects." The counter belongs to the spell, so it is placed whatever becomes of the
//! permanent that gave the permission. A copy of the spell was not cast ([CR 707.10]), so it has none.
//! A player who may cast the creature from there in another way as well uses this one. Looking at the
//! card and playing it as a land are permissions of their own. Made with
//! [`When::AsUsual`](super::When::AsUsual). Mikey & Don, Party Planners.
//!
//! # `PlayFromLibraryTopOnceEachTurn`
//!
//! One such land play or cast each turn.
//!
//! "Once each turn, you may play a historic land or cast a historic spell from the top of your
//! library": as [`Governed::CastFromLibraryTopOnceEachTurn`](super::Governed), but playing a land that
//! the filter accepts uses the same permission as casting a spell does ([CR 701.18b]): "To play a card
//! means to play that card as a land or to cast that card as a spell, whichever is appropriate." A
//! land played this way uses a land play, so it is played only on its player's own turn (see CR
//! 305.3), while a spell with flash uses the permission on any turn. A linked ability made with
//! [`crate::Trigger::plays_this_way`] of any card, "When you do", triggers on either. A player whom
//! another permission lets play the card too uses this one where such an ability is linked to it.
//! Made with [`When::AsUsual`](super::When::AsUsual), and only by a static ability. The Fourth Doctor.
//!
//! [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
//!
//! # `ControlSearchAndExileFound`
//!
//! Control each affected player only while they search. Exile what they find and give this effect's
//! controller permission to play it with flexible color.

#[cfg(doc)]
use super::Governed;
