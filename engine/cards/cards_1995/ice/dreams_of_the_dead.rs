// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreams of the Dead {3}{U}
//! Enchantment
//!
//! {1}{U}: Return target white or black creature card from your graveyard to the battlefield. That
//! creature gains "Cumulative upkeep {2}." If the creature would leave the battlefield, exile it
//! instead of putting it anywhere else. (At the beginning of its controller's upkeep, that player
//! puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age
//! counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamsOfTheDead
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            Filter::Colors(Colors::WHITE.union(Colors::BLACK)),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield(target())),
            modify(those(), &[Modification::grant(0)], Duration::Indefinite),
            exile_instead_if_it_leaves(those()),
        ]))])
    .grants(&[Ability::cumulative_upkeep(Cost::mana(mana("{2}")))])
    .card();
