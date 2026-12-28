//! The full rules of the variants of [`Governed`](super::Governed) that limit how often a player
//! does something in a turn, one section for each variant. The module holds no code: the variants'
//! doc comments link here so that the enum stays short.
//!
//! # `CastNamed`
//!
//! Casting the spells with the card name the permanent with the ability chose as it entered, as
//! Meddling Mage's "Spells with the chosen name can't be cast." and Nevermore's say
//! (see CR 601.3): "A player can begin to cast a spell only if a rule or effect allows that player
//! to cast it and no rule or effect prohibits that player from casting it." The name is read of
//! the face being cast.
//!
//! # `MoreSpellsThisTurn`
//!
//! "You can cast only one more spell this turn.": this many more spells from when the effect
//! begins, however many its controller cast before ([CR 601.3]): "A player can begin to cast a
//! spell only if a rule or effect allows that player to cast it and no rule or effect prohibits
//! that player from casting it." So a permission or an instruction to cast another spell does not
//! help. A resolving effect alone says it, of "you", with [`When::Never`] until the end of the
//! turn. It keeps the total it allows, the spells its controller had cast this turn plus this
//! number, so two such effects each keep their own. Irencrag Feat.
//!
//! # `VentureCap`
//!
//! Venturing into the dungeon ([CR 701.49]), more than this many times in a turn. With
//! [`When::Never`], "Each opponent can't venture into the dungeon more than once each turn.":
//! each further instruction to venture does nothing. The ventures of the turn count from its
//! beginning, also those made before the change began, and so does venturing into Undercity.
//! Keen-Eared Sentry says it.
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 701.49]: https://yawgatog.com/resources/magic-rules/#R70149
//! [`When::Never`]: super::When::Never
