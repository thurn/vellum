// Generated from the card store by `just card header`: notes go below the end marker.
//! Choco-Comet {X}{R}{R}
//! Sorcery
//!
//! Choco-Comet deals X damage to any target.
//! Create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets
//! +1/+0 until end of turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Whenever a land you control enters, this token gets +1/+0 until end of turn."
static BIRD: CardDef = Token::BirdTokenG
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

pub static CARD: CardDef = Printed::ChocoComet
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::any_target()])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            create_tokens(you(), &BIRD, 1),
        ]))])
    .card()
    .creating(&[&BIRD]);
