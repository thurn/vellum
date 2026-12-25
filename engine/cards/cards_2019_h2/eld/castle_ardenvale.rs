// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Ardenvale
//! Land
//!
//! This land enters tapped unless you control a Plains.
//! {T}: Add {W}.
//! {2}{W}{W}, {T}: Create a 1/1 white Human creature token.
// End of the generated card header.
// Provisional (unread 58b51d5b30e1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Castle Ardenvale
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef =
    Printed::CastleArdenvale
        .abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_you_control(
                1,
                &Filter::Subtype(Subtype::Plains),
            )),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
            Ability::activated(Cost::of(mana("{2}{W}{W}"), &[CostPart::TAP]))
                .effect(&create_tokens(you(), &HUMAN, 1)),
        ])
        .card()
        .creating(&[&HUMAN]);
