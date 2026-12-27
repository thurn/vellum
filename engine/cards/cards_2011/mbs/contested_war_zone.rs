// Generated from the card store by `just card header`: notes go below the end marker.
//! Contested War Zone
//! Land
//!
//! Whenever a creature deals combat damage to you, that creature's controller gains control of this
//! land.
//! {T}: Add {C}.
//! {1}, {T}: Attacking creatures get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DAMAGES_YOU: Trigger = Trigger::deals_damage_to(
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
    Players::You,
    true,
);

pub static CARD: CardDef = Printed::ContestedWarZone
    .abilities(&[
        Ability::triggered(&DAMAGES_YOU).effect(&modify(
            this(),
            &[Modification::ControlBy(&Players::ControllerOf(
                Objects::TriggeredOn,
            ))],
            Duration::Indefinite,
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
