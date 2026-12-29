// Generated from the card store by `just card header`: notes go below the end marker.
//! Evereth, Viceroy of Plunder {2}{B}
//! Legendary Creature — Vampire Soldier, 2/2
//!
//! Flying
//! Sacrifice another creature or artifact: Put a +1/+1 counter on Evereth. If the sacrificed
//! permanent was a Treasure, Evereth gains lifelink until end of turn. Activate only as a sorcery.
//! When Evereth dies, you may pay {1}{B/R}. When you do, Evereth deals damage equal to its power to
//! each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EverethViceroyOfPlunder
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::AnyOf(&[creature(), Filter::Types(Types::ARTIFACT)]),
        )]))
        .as_a_sorcery()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Sacrifice),
                    Filter::Subtype(Subtype::Treasure),
                ),
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{1}{B/R}")),
            reflexive_carrying(Condition::Did, 2, &Amount::Power(Objects::This)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Carried,
        }),
    ])
    .card();
