//! The full rules of the variants of [`Governed`] about what spells and
//! abilities cost to cast or activate, one section for each variant. The module holds no code:
//! the variants' doc comments link here so that the enum stays short.
//!
//! # `SpellCosts`
//!
//! What casting the spells a filter accepts costs, read of each spell's own
//! characteristics, as "Noncreature spells cost {1} more to cast." says. It changes the
//! total cost ([CR 601.2f]): "The total cost is the mana cost or alternative cost (as
//! determined in rule 601.2b), plus all additional costs and cost increases, and minus
//! all cost reductions." Made with [`When::AsUsual`]: the spells are cast when they
//! always may be. A [`Filter::InZone`] in `spells` is the zone the spell is cast from, as
//! "Spells you cast from your graveyard cost {2} less to cast." says. For whose zone it is, see
//! [`Filter::for_each_cast_zone`].
//!
//! With `nth`, it changes only the cost of the nth of those spells each player casts in a
//! turn, counting the ones cast before the permanent that says it arrived: "The first
//! non-Lemur creature spell with flying you cast during each of your turns costs {1} less
//! to cast." is the first, on a static ability whose condition is that it is your turn. A
//! spell counts once it becomes cast ([CR 601.2i]), so not while its own cost is determined.
//!
//! # `AbilityCosts`
//!
//! "Enchanted artifact's activated abilities cost {2} less."
//!
//! What activating the activated abilities of some sources costs, as "Enchanted
//! artifact's activated abilities cost {2} less to activate." says
//! ([`crate::continuous::AbilityCost`]). Made with [`When::AsUsual`].
//!
//! # `AbilityCostsBy`
//!
//! [`Governed::AbilityCosts`] by an amount the game counts.
//!
//! [`Governed::AbilityCosts`] for a reduction by an amount that the game counts, as
//! "Activated abilities of creatures you control cost {X} less to activate, where X is
//! Agatha's power." says. `cost` has everything but the number, so its `less` and `more` are
//! 0. "This" of the amount is the permanent with the static ability, and "you" its
//! controller. Made with [`RuleChange::ability_costs_less_by`].
//!
//! # `AbilityCostPart`
//!
//! "Activated abilities of these cost this much more to activate: this cost part."
//!
//! "Activated abilities of [sources] cost an additional 'Sacrifice a land' to activate": each
//! activation has `part` in its cost too ([CR 601.2f]): "The total cost is the mana cost or
//! alternative cost ..., plus all additional costs and cost increases, and minus all cost
//! reductions." `cost` says which abilities, whoever controls the sources, with no number of its
//! own. With [`crate::AbilityCost::for_each_symbol`] the part is added once for each mana symbol of a
//! color in the activation cost, for sources in every zone. The player who activates the ability pays with permanents of theirs, once for each
//! permanent that says it, after the mana, so that a land may make mana first. An ability whose
//! controller can't pay is not activated. Made with [`RuleChange::ability_costs_also`]. Brutal
//! Suppression.
//!
//! # `AlternativeCost`
//!
//! "You may pay {0} rather than pay their mana costs."
//!
//! Casting the spells a filter accepts from `from`, or from any zone where it is `None`,
//! for `cost` rather than their mana costs: "You may pay {W}{U}{B}{R}{G} rather than pay the
//! mana cost for spells you cast." says (Leyline of Mutation), or with `cost` `None`, "You
//! may cast spells from your hand without paying their mana costs." A cost of {0} is `Some`.
//! Either is an alternative cost ([CR 118.9]): "An alternative cost is a cost listed in a
//! spell's text, or applied to it from another effect, that its controller may pay rather than
//! paying the spell's mana cost." So X is 0 (see CR 107.3b), and it is never paid with another
//! alternative cost (see CR 118.9a). Additional costs and cost increases are still paid.
//! [`When::AsUsual`] keeps normal timing, as with Omniscience, and [`When::AsInstant`] allows
//! the cast as though the spell had flash when this cost is used, as with Aluren.
//!
//! With `parts`, the caster also pays counters, as "by paying {E} rather than paying their mana
//! costs" says (Primal Prayers), and `cost` is `Some`.
//! Or `parts` is the discard of one card that shares a color with the spell, and `cost` is {0}:
//! "Rather than pay the mana cost for a spell, its controller may discard a card that shares a
//! color with that spell." (Dream Halls).
//!
//! With `nth`, it is offered only for the nth of those spells each player casts in a turn,
//! counted as [`Governed::SpellCosts`] counts them. With `own_turn`, it is offered to each
//! player only during that player's own turn. "The first spell each player casts during each
//! of their turns may be cast without paying its mana cost." (Weftwalking) is both.
//!
//! With `once_each_turn`, the permanent that says it offers it for one spell each turn, which
//! its controller chooses by casting a spell for it, as "Once each turn, you may pay {0}
//! rather than pay the mana cost for a spell you cast from exile." says (Warped Space). The
//! permanent remembers the use as it does that of an ability's
//! [`crate::Limit::OnceEachTurn`], so a second such permanent offers it once more.
//!
//! A `cost` of mana has no {X}, is made with [`When::AsUsual`] unless it has `parts`,
//! and has neither `nth` nor `own_turn`, and only such a cost has `once_each_turn`. A game's
//! cards may name one such cost of spells cast from any zone, and one of spells cast from a
//! named zone ([`crate::KeyedGrants::MOST`]).
//!
//! # `KeyedCost`
//!
//! "Each legendary spell you cast has web-slinging {G}{W}{U}."
//!
//! The spells a filter accepts have a keyword that names another way to pay for them, with
//! this cost, as "Each legendary spell you cast that's one or more colors has web-slinging
//! {G}{W}{U}." says. The players are those who cast the spells. The keyword's cost is an
//! alternative cost (see [CR 118.9]): "An alternative cost is a cost listed in a spell's
//! text, or applied to it from another effect, that its controller may pay rather than
//! paying the spell's mana cost." It is offered beside the spell's mana cost and any cost
//! of the same keyword that the spell prints. The filter reads the spell as it is proposed,
//! in whatever zone it is cast from. Made with [`When::AsUsual`]. A game's cards may name at most
//! [`crate::KeyedGrants::MOST`] different ones.
//!
//! # `CastFreeOnceEachTurn`
//!
//! A free cast once each of your turns.
//!
//! "Once during each of your turns, you may cast a [spell] from [zones] without paying its mana
//! cost." An alternative cost of nothing ([CR 118.9]), so X is 0 (see CR 107.3b) and additional
//! costs are still paid. The permanent that says it offers it for one spell on each of its
//! controller's turns, spent as a spell is cast for it. A library means its top card. It gives a
//! cost and no permission: that card may be cast for it only where another effect lets the
//! player cast it. Made with [`When::AsUsual`].
//!
//! # `LifeForManaValueOnce`
//!
//! Paying life equal to mana value instead of mana cost once each of your turns.
//!
//! "Once during each of your turns, you may cast a [spell] [from zones] by paying life equal to
//! its mana value rather than paying its mana cost." An alternative cost ([CR 118.9]), so X is 0
//! (see CR 107.3b), additional costs and cost increases still apply (see CR 601.2f), and no other
//! alternative cost may be combined with it (see CR 118.9a). The permanent that says it offers it
//! for one spell on each of its controller's turns, spent as a spell is cast for it. It gives a
//! cost and no permission: a card outside the hand may be cast for it only where another effect
//! lets the player cast it. Made with [`When::AsUsual`].
//!
//! # `CollectEvidenceInstead`
//!
//! The spells a filter accepts may be cast by collecting evidence N rather than for their mana
//! costs, as "You may collect evidence 10 rather than pay the mana cost for spells you cast."
//! says: an alternative cost ([CR 118.9]): "An alternative cost is a cost listed in a spell's
//! text, or applied to it from another effect, that its controller may pay rather than paying
//! the spell's mana cost." So X is 0 (see CR 107.3b), and it is never paid with another
//! alternative cost (see CR 118.9a). A spell cast so did not have evidence collected by its
//! own cost ([CR 701.59c]): "A spell that has an ability that allows a player to collect
//! evidence as an additional cost to cast it may have another ability that refers to whether
//! evidence was collected. These abilities are linked." Made with [`When::AsUsual`]. A game's
//! cards may name one amount, and then no cost of spells cast from a named zone
//! ([`crate::KeyedGrants::MOST`]).
//!
//! # `GrantPayment`
//!
//! The spells a filter accepts have a keyword that lets their caster do something else than
//! pay some of their mana: delve, convoke or improvise, as "Spells you cast have delve." says.
//! Such a keyword works while the spell is on the stack, once its total cost is determined
//! ([CR 702.66a], [CR 702.51a], [CR 702.126a]), so the rule is read of the face being cast as
//! its caster pays. A spell that prints the keyword gains nothing by having it twice
//! ([CR 702.66c]): "Multiple instances of delve on the same spell are redundant." A spell
//! with both convoke and improvise pays with convoke alone. The players are those who cast
//! the spells. Made with [`When::AsUsual`]. Teval, Arbiter of Virtue.
//!
//! # `LifeForMana`
//!
//! "For each {B} in a cost, you may pay 2 life."
//!
//! "For each {B} in a cost, you may pay 2 life rather than pay that mana.": the players may
//! pay each symbol of this color in any cost they pay as they would a Phyrexian one
//! ([CR 107.4f]): "A Phyrexian mana symbol represents a cost that can be paid either with one
//! mana of its color or by paying 2 life." A hybrid symbol with a half of the color is one
//! they may choose to pay with that color, and generic mana never is, whatever mana pays it.
//! The cost itself is unchanged, so this applies once it is totaled. Made with
//! [`When::AsUsual`].
//!
//! # `ManaAbilitiesCostLife`
//!
//! "This land's mana costs 1 life more."
//!
//! "Mana abilities of this land cost an additional 1 life to activate.": each activated mana
//! ability of these permanents takes this much more life, those of their basic land types
//! ([CR 305.6]) and those an effect grants them among them. It is a cost increase ([CR 601.2f]),
//! paid with the ability's other costs. Made with [`When::AsUsual`] for "you", of the permanent
//! with the ability ([`Objects::This`]). Thran Portal says it.
//!
//! # `PayMoreForCounters`
//!
//! Pay any more mana for that many counters.
//!
//! "As an additional cost to cast creature spells, you may pay any amount of mana. If you do,
//! that creature enters with that many additional +1/+1 counters on it."
//!
//! # `SpellXAtMost`
//!
//! "X can't be greater than [amount]", of a spell's own X.
//!
//! "X can't be greater than [amount]", said by a spell of the X in its own cost. The value
//! of X is announced as the spell is cast ([CR 601.2b]), and the amount is read then, so no
//! later change matters. It is read off the face being cast, never a rule in force: made with
//! [`RuleChange::spell_x_at_most`] on a static ability that works on the stack.
//!
//! # `SpellXIs`
//!
//! "X is [amount] as you cast this spell."
//!
//! "X is the number of [cards] in an opponent's graveyard as you cast this spell", said by a spell
//! of the X in its own cost. The text defines X, so the player doesn't choose it ([CR 107.3c]): "If
//! a spell or activated ability has an {X}, [-X], or X in its cost and/or its text, and the value of
//! X is defined by the text of that spell or ability, then that's the value of X while that spell or
//! ability is on the stack." The amount is read as X would be announced, and later changes don't
//! matter. X is still that number when the spell is cast without paying its mana cost. Where the
//! amount names "an opponent" ([`crate::Players::ChosenForCost`]), the caster picks which, and each
//! different number is one value to announce. Made with [`RuleChange::spell_x_is`] on a static
//! ability that works on the stack. Spoils of War.
//!
//! [CR 107.3c]: https://yawgatog.com/resources/magic-rules/#R1073c
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//! [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
//! [CR 701.59c]: https://yawgatog.com/resources/magic-rules/#R70159c
//! [CR 702.126a]: https://yawgatog.com/resources/magic-rules/#R702126a
//! [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
//! [CR 702.66a]: https://yawgatog.com/resources/magic-rules/#R70266a
//! [CR 702.66c]: https://yawgatog.com/resources/magic-rules/#R70266c
//!
//! # `UnlockCosts`
//!
//! What the players pay to unlock doors, by a fixed change ([`RuleChange::unlock_costs`]).
//!
//! # `Equip`
//!
//! When equip abilities can be activated, or what the first one costs ([`EquipRule`]).

// The names that the sections link to.
#[cfg(doc)]
use super::EquipRule;
#[cfg(doc)]
use super::{Governed, RuleChange, When};
#[cfg(doc)]
use crate::effect::Objects;
#[cfg(doc)]
use crate::filter::Filter;
