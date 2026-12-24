// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenger en-Dal {1}{W}
//! Creature — Human Spellshaper, 1/1
//!
//! {2}{W}, {T}, Discard a card: Exile target attacking creature. Its controller gains life equal to
//! its toughness.
// End of the generated card header.
// Provisional (unread d7f2013d0643, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AvengerEnDal
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
    ))
    .effect(&sequence(&[
        exile(target()),
        Effect::GainLife {
            player: controller_of(target()),
            amount: Amount::Toughness(Objects::Target(SpecIx::new(0))),
        },
    ]))])
    .card();
