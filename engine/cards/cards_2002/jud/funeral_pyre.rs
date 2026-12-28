// Generated from the card store by `just card header`: notes go below the end marker.
//! Funeral Pyre {W}
//! Instant
//!
//! Exile target card from a graveyard. Its owner creates a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FuneralPyre
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::Any))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(Players::OwnerOf(target()), &SPIRIT, 1),
        ]))])
    .card()
    .creating(&[&SPIRIT]);
