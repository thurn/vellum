// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercurial Chemister {3}{U}{R}
//! Creature — Human Wizard, 2/3
//!
//! {U}, {T}: Draw two cards.
//! {R}, {T}, Discard a card: This creature deals damage to target creature equal to the discarded
//! card's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostAction;

pub static CARD: CardDef = Printed::MercurialChemister
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&draw(you(), 2)),
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::ManaValue(Objects::Paid(CostAction::Discard)),
        }),
    ])
    .card();
