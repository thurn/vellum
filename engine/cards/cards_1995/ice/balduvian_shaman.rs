// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Shaman {U}
//! Creature — Human Cleric Shaman, 1/1
//!
//! {T}: Change the text of target white enchantment you control that doesn't have cumulative upkeep
//! by replacing all instances of one color word with another. (For example, you may change "black
//! creatures can't attack" to "blue creatures can't attack.") That enchantment gains "Cumulative
//! upkeep {1}." (At the beginning of its controller's upkeep, that player puts an age counter on
//! it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianShaman
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Colors(Colors::WHITE),
            Filter::Whose(&Players::You),
            Filter::Not(&with_cumulative_upkeep()),
        ])))
        .effect(&sequence(&[
            change_text(target(), TextWords::Colors, Duration::Indefinite),
            modify(target(), &[Modification::grant(0)], Duration::Indefinite),
        ]))])
    .grants(&[Ability::cumulative_upkeep(Cost::mana(mana("{1}")))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Enchantment))])])
    .card();
