// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Amulet {2}
//! Artifact
//!
//! Whenever you cast an instant, sorcery, or Wizard spell, put a charge counter on this artifact.
//! {2}, {T}, Remove all charge counters from this artifact: It deals that much damage to target
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
            Filter::Subtype(Subtype::Wizard),
        ])
    },
);

pub static CARD: CardDef = Printed::RelicAmulet
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove_all(CounterKind::Charge)],
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Paid(PaidAmount::CountersPaid),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
