// Generated from the card store by `just card header`: notes go below the end marker.
//! Beckon Apparition {W/B}
//! Instant
//!
//! Exile target card from a graveyard. Create a 1/1 white and black Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 246426def832, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Beckon Apparition
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BeckonApparition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(you(), &SPIRIT, 1),
        ]))])
    .card()
    .creating(&[&SPIRIT]);
