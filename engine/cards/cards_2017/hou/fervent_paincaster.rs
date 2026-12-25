// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Paincaster {2}{R}
//! Creature — Human Wizard, 3/1
//!
//! {T}: This creature deals 1 damage to target player or planeswalker.
//! {T}, Exert this creature: It deals 1 damage to target creature. (An exerted creature won't untap
//! during your next untap step.)
// End of the generated card header.
// Provisional (unread 99497b72a7bc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerventPaincaster
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::EXERT]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
