//! Documentation for the rule changes about casting from the top of a library ([`super::Governed`]).
//!
//! # `CastTopWithCounter`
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
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
