//! Documentation for the rule changes about cards in graveyards ([`super::Governed`]).
//!
//! # `CountedAsNamedBySpell`
//!
//! "Effects from spells named [name] count it as a card named [name]." ().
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
//! # `GraveyardKeyed`
//!
//! "[Cards] in your graveyard have [keyword cost]. You may cast [those] spells from your graveyard
//! using their [keyword] abilities." ().
//!
//! "Creature cards in your graveyard have sneak {3}{B}. You may cast creature spells from your
//! graveyard using their sneak abilities." It gives the keyword's cost to each card that `cards`
//! accepts in the graveyard of the player it applies to, and permits casts from there for that keyword
//! alone: the card's mana cost, and any other way to pay for it, needs a permission of its own. A card
//! that prints the keyword too may be cast for either cost ([CR 118.9a]): "Only one alternative cost
//! can be applied to any one spell as it’s being cast." The keyword's own timing holds, so sneak is
//! offered only in its caster's declare blockers step ([CR 702.190a]). The keyword is one with such a
//! window, and nothing in the filter turns on the value of X. Made with
//! [`When::AsUsual`](super::When::AsUsual) for "you". Ninja Teen.
//!
//! [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
//! [CR 702.190a]: https://yawgatog.com/resources/magic-rules/#R702190a
//! [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
//!
//! # `CastFromOwnGraveyardExiling`
//!
//! Cast matching spells from your graveyard and exile them instead of returning them there.
//!
//! # `CastFromGraveyardForLife`
//!
//! Cast matching spells from your graveyard by paying life equal to their mana value rather than
//! paying their mana cost (see CR 601.2f, CR 118.9).
