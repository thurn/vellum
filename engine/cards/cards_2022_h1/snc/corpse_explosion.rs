// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Explosion {1}{B}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Corpse Explosion deals damage equal to the exiled card's power to each creature and each
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseExplosion
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::AnyOf(&[
            creature(),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        amount: Amount::Power(Objects::Paid(CostAction::Exile)),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Corpse Explosion deals damage to planeswalkers equal to the exiled card's power",
    )
    .interaction(&[Card::JaceBeleren, Card::HillGiant])
    .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Mountain])
    .battlefield(P1, &[Card::JaceBeleren])
    .hand(P0, &[Card::CorpseExplosion])
    .graveyard(P0, &[Card::HillGiant])
    .actions(&[
        ME.casts(Card::CorpseExplosion),
        ME.has(Zone::Exile, Card::HillGiant, 1),
        Resolve,
        THEM.controls(Card::JaceBeleren, 0),
    ])];
}
