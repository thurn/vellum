// Generated from the card store by `just card header`: notes go below the end marker.
//! Grip of Phyresis {2}{U}
//! Instant
//!
//! Gain control of target Equipment, then create a 0/0 black Phyrexian Germ creature token and
//! attach that Equipment to it.
// End of the generated card header.
// Provisional (unread cb4e1cdc603b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grip of Phyresis
static PHYREXIAN_GERM: CardDef = Token::PhyrexianGermToken.card();

pub static CARD: CardDef = Printed::GripOfPhyresis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Equipment),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            create_tokens(you(), &PHYREXIAN_GERM, 1),
            attach(target(), those()),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::And]).refers(&[
        (0, Reference::That(ReferenceNoun::Equipment)),
        (1, Reference::It),
    ])])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
