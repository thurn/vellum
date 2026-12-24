// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursecloth Wrappings {2}{B}{B}
//! Artifact
//!
//! Zombies you control get +1/+1.
//! {T}: Target creature card in your graveyard gains embalm until end of turn. The embalm cost is
//! equal to its mana cost. (Exile that card and pay its embalm cost: Create a token that's a copy
//! of it, except it's a white Zombie in addition to its other types and has no mana cost. Embalm
//! only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseclothWrappings
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Zombie), yours()])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ])))
            .effect(&grant_card_ability(target(), 0)),
    ])
    .grants(&[Ability::embalm_for_its_mana_cost(0)])
    .excepts(&[EMBALMED])
    .card();
