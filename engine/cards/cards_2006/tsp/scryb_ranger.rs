// Generated from the card store by `just card header`: notes go below the end marker.
//! Scryb Ranger {1}{G}
//! Creature — Faerie Ranger, 1/1
//!
//! Flash
//! Flying, protection from blue
//! Return a Forest you control to its owner's hand: Untap target creature. Activate only once each
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrybRanger
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::return_to_hand(Filter::All(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Whose(&Players::You),
        ]))]))
        .once_each_turn()
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
