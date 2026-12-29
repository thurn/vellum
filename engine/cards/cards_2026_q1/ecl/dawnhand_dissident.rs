// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhand Dissident {B}
//! Creature — Elf Warlock, 1/2
//!
//! {T}, Blight 1: Surveil 1.
//! {T}, Blight 2: Exile target card from a graveyard.
//! During your turn, you may cast creature spells from among cards you own exiled with this
//! creature by removing three counters from among creatures you control in addition to paying their
//! other costs.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may cast creature spells from among cards you own exiled with this creature by removing
/// three counters from among creatures you control in addition to paying their other costs."
static CAST_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LinkedCast(&LinkedCast {
        filter: creature(),
        own_only: true,
        extra: &[CostPart::remove_any_counters_among(3, creature())],
        ..LinkedCast::PLAIN
    }),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DawnhandDissident
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::blight(1)]))
            .effect(&surveil(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::blight(2)]))
            .target(&TargetSpec::graveyard_card(Filter::Any))
            .effect(&exile_linked(target())),
        Ability::rule_change(&CAST_EXILED).only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
