// Generated from the card store by `just card header`: notes go below the end marker.
//! Writ of Return {3}{B}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield tapped.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WritOfReturn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(Players::You),
                tapped: true,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[],
                changed: &[],
            }),
            cipher(),
        ]))])
    .card();
