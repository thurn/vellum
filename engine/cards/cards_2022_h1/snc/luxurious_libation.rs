// Generated from the card store by `just card header`: notes go below the end marker.
//! Luxurious Libation {X}{G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn. Create a 1/1 green and white Citizen creature
//! token.
// End of the generated card header.
// Provisional (unread 9d55e93d5953, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Luxurious Libation
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::LuxuriousLibation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::plus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &CITIZEN, 1),
        ]))])
    .card()
    .creating(&[&CITIZEN]);
