// Generated from the card store by `just card header`: notes go below the end marker.
//! Chamber Sentry {X}
//! Artifact Creature — Construct, 0/0
//!
//! This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
//! {X}, {T}, Remove X +1/+1 counters from this creature: It deals X damage to any target.
//! {W}{U}{B}{R}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ChamberSentry
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of(
            mana("{X}"),
            &[CostPart::TAP, CostPart::remove_x(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        }),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
