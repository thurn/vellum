// Generated from the card store by `just card header`: notes go below the end marker.
//! Mnemonic Deluge {6}{U}{U}{U}
//! Sorcery
//!
//! Exile target instant or sorcery card from a graveyard. Copy that card three times. You may cast
//! the copies without paying their mana costs. Exile Mnemonic Deluge.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MnemonicDeluge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(instant_or_sorcery()))
        .effect(&sequence(&[
            exile(target()),
            Effect::MayCastUpTo {
                player: Players::You,
                cards: those(),
                terms: &CastTerms::FREE,
                max: CastBudget::copies(3),
            },
            exile(this()),
        ]))])
    .card();
