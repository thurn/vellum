// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Miasma {1}{B}
//! Sorcery
//!
//! Target player discards a card. If a land card is discarded this way, return Psychic Miasma to
//! its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicMiasma
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 1),
            if_then(
                Condition::Is(Objects::Discarded, Filter::Types(Types::LAND)),
                &return_to_hand(this()),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
