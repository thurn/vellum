//! The full rules of the variants of [`Governed`](super::Governed) about spending mana as though it
//! were mana of another color or type, one section for each variant. The module holds no code: the
//! variants' doc comments link here so that the enum stays short.
//!
//! # `SpendAsAnyColor`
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
//! [`Governed::SpendAnyTypeToCast`]: super::Governed::SpendAnyTypeToCast
//! [`Objects::This`]: crate::Objects::This
//! [`When::AsUsual`]: super::When::AsUsual
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
