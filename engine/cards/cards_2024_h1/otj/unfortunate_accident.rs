// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfortunate Accident {B}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {2}{B} — Destroy target creature.
//! + {1} — Create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets
//!   +1/+0 until end of turn. Activate only as a sorcery."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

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

pub static CARD: CardDef = Printed::UnfortunateAccident
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(&destroy(target()), &[TargetSpec::creature()]).costed(mana("{2}{B}"), None),
        Mode::new(&create_tokens(you(), &MERCENARY, 1), &[]).costed(mana("{1}"), None),
    ]))])
    .card()
    .creating(&[&MERCENARY]);
