// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithful Squire {1}{W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! At the beginning of the end step, if there are two or more ki counters on this creature, you may
//! flip it.
//!
//! Kaiso, Memory of Loyalty
//! Legendary Creature — Spirit, 3/4
//!
//! Flying
//! Remove a ki counter from Kaiso: Prevent all damage that would be dealt to target creature this
//! turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KI: Ability = Ability::triggered(&Trigger::casts(
    Players::You,
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Subtype(Subtype::Arcane),
    ]),
))
.effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1)));

const FLIP_WITH_TWO_KI: Ability =
    Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
        .only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Ki),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&may(you(), &flip(this())));

const REMOVE_KI: Cost = Cost::of_parts(&[CostPart::remove(CounterKind::Ki)]);

pub static CARD: CardDef = card_with_shape(
    Card::FaithfulSquire,
    PrintedShape::FaithfulSquire,
    &[
        Printed::FaithfulSquire.abilities(&[KI, FLIP_WITH_TWO_KI]),
        Printed::KaisoMemoryOfLoyalty
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::activated(REMOVE_KI)
                .target(&TargetSpec::creature())
                .effect(&prevent_damage(
                    Recipients::Permanents(target()),
                    Prevention::All,
                    None,
                    PreventSide::To,
                    false,
                ))]),
    ],
);
