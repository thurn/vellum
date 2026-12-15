//! The card vocabulary rejects these uses of its public API at compile time. Ignite selects
//! this file by name so a broken documentation example elsewhere cannot fail the check.
//!
//! The first target cannot be used as the first ability.
//!
//! ```compile_fail,E0308
//! use vellum_card::{AbilityIx, SpecIx};
//!
//! let ability: AbilityIx = SpecIx::new(0);
//! ```
//!
//! Reading a color word or subtype word requires the object's text changes.
//!
//! ```compile_fail,E0616
//! use vellum_card::{ColorWords, Colors};
//!
//! let red: Colors = ColorWords::new(Colors::RED).0;
//! ```
//!
//! ```compile_fail,E0616
//! use vellum_card::{Filter, Subtype};
//!
//! if let Filter::SubtypeWord(word) = Filter::Subtype(Subtype::Aura) {
//!     let aura: Subtype = word.0;
//! }
//! ```
//!
//! The card constructor rejects a spell that uses the mana ability builder.
//!
//! ```compile_fail,E0080
//! use vellum_card::prelude::*;
//!
//! pub static CARD: CardDef = card(
//!     "Invalid mana spell",
//!     &[Face::EMPTY
//!         .types(Types::INSTANT)
//!         .abilities(&[Ability::spell().effect(&add_mana(you(), ManaSet::one(ManaColor::Black)))])],
//! );
//! ```
