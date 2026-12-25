// Generated from the card store by `just card header`: notes go below the end marker.
//! Form a Posse {X}{R}{W}
//! Sorcery
//!
//! Create X 1/1 red Mercenary creature tokens with "{T}: Target creature you control gets +1/+0
//! until end of turn. Activate only as a sorcery."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The 1/1 red Mercenary creature token.
static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::FormAPosse
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &MERCENARY,
        Amount::X,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&MERCENARY]);
