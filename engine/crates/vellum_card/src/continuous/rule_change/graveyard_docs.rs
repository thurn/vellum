//! Documentation for the rule changes about cards in graveyards ([`super::Governed`]).
//!
//! # `CountedAsNamedBySpell`
//!
//! "If this card is in a graveyard, effects from spells named Muscle Burst count it as a card named
//! Muscle Burst." The card with the ability passes [`Filter::Named`](crate::Filter::Named) of
//! `counted_as` where the effect of a spell whose name is `by_spell` counts or finds cards in
//! graveyards, whoever controls the spell and whoever owns the card. It keeps its own name too, and
//! nothing else sees the other one: an ability, or a spell with another name, does not. The rules
//! read it off each card as such an effect looks for the name, so it is never a rule in force.
//! Made with [`RuleChange::counted_as_named`](crate::RuleChange::counted_as_named) on a static
//! ability that works in a graveyard ([CR 113.6b]): "An ability that states which zones it functions
//! in functions only from those zones." Diligent Farmhand, Pardic Firecat.
//!
//! [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
