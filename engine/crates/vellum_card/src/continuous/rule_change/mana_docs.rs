//! The full rules of the variants of [`Governed`] about spending mana as though it
//! were mana of another color or type, one section for each variant. The module holds no code: the
//! variants' doc comments link here so that the enum stays short.
//!
//! # `SpendAsAnyColor`
//!
//! "You may spend mana as though it were mana of any color to activate abilities of [permanents]"
//! ().
//!
//! Spending mana as though it were mana of any color to activate abilities of the
//! permanents a filter accepts, as "You may spend mana as though it were mana of any color
//! to activate abilities of creatures you control." says. Made with [`When::AsUsual`]:
//! colored and hybrid symbols in those activation costs may be paid with mana of any type,
//! while `{C}` symbols still require colorless mana (see CR 107.4c).
//!
//! # `SpendColorAsAnyColor`
//!
//! "You may spend blue mana as though it were mana of any color to pay the activation costs of
//! [objects'] abilities.", of [`Objects::This`] (see CR 609.4b). Quicksilver Elemental.
//!
//! # `SpendAnyTypeToCast`
//!
//! "You can spend mana of any type to cast creature spells.": each symbol of what a spell the
//! filter accepts costs, `{C}` too, may be paid with mana of any type, from whatever zone and
//! for whatever cost it is cast ([CR 609.4b]): "this affects only how the player may pay a
//! cost. It doesn't change that cost, and it doesn't change what mana was actually spent to
//! pay that cost. The same is true for effects that say “mana of any type can be spent.”"
//! Made with [`When::AsUsual`] for "you". Vizier of the Menagerie.
//!
//! # `SpendAsAnyColorToCast`
//!
//! "You may spend mana as though it were mana of any color to cast Case spells.": each colored
//! and hybrid symbol of what a spell the filter accepts costs may be paid with mana of any
//! type, while `{C}` symbols still require colorless mana (see CR 107.4c). It is
//! [`Governed::SpendAnyTypeToCast`] otherwise: whatever zone and cost the spell is cast from
//! and for. Made with [`When::AsUsual`] for "you". Case File Auditor.
//!
//! # `SpendAnyTypeForOneSpell`
//!
//! "For one spell this turn, you may spend mana as though it were mana of any type to pay that
//! spell's mana cost. (Additional costs are still paid normally.)" ([CR 609.4b]): a permission of a
//! resolved effect that one spell uses up. It need not be the next spell: the player is asked as they
//! pay for each spell whose mana cost it would let other mana pay, until they use it. `{C}` symbols
//! are of a type too, and `{S}` symbols still ask for a snow source. It pays no alternative cost and
//! no additional one. Two such effects serve two spells. Made with [`When::AsUsual`] for "you", of
//! [`crate::Effect::ChangeRule`]. North Star.
//!
//! # `TapOthersLandsForMana`
//!
//! "You may tap lands you don't control for mana. Spend this mana only to cast spells.": these
//! players may activate the mana abilities with {T} in their costs of every untapped land that
//! another player controls, whether an opponent, a teammate or anyone else at the table
//! ([CR 106.12]): "To “tap [a permanent] for mana” is to activate a mana ability of that permanent
//! that includes the {T} symbol in its activation cost." The player who activates such an ability
//! controls it, so "you" in it is that player, who gets the mana and pays the rest of the cost
//! ([CR 109.5]): "For an activated ability, this is the player who activated the ability." What
//! triggers on a player tapping a land for mana sees that player too. What stops a land's own
//! controller from activating the ability, as an ability already used this turn does, stops these
//! players as well.
//!
//! The mana of those lands pays only for casting spells (see CR 106.6), whichever ability of the
//! land made it. Mana that another permanent adds as the land is tapped is not of the land and has
//! no such restriction. The players choose to tap each of those lands by hand: no payment is
//! planned with them. Made with [`When::AsUsual`]. Piracy.
//!
//! [CR 106.12]: https://yawgatog.com/resources/magic-rules/#R10612
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
//! [`Governed::SpendAnyTypeToCast`]: super::Governed::SpendAnyTypeToCast
//! [`Objects::This`]: crate::Objects::This
//! [`When::AsUsual`]: super::When::AsUsual
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b

#[cfg(doc)]
use super::Governed;
