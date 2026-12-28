// Generated from the card store by `just card header`: notes go below the end marker.
//! Hired Muscle {1}{B}{B}
//! Creature — Human Warrior, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! At the beginning of the end step, if there are two or more ki counters on this creature, you may
//! flip it.
//!
//! Scarmaker
//! Legendary Creature — Spirit, 4/4
//!
//! Remove a ki counter from Scarmaker: Target creature gains fear until end of turn. (It can't be
//! blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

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
    Card::HiredMuscle,
    PrintedShape::HiredMuscle,
    &[
        Printed::HiredMuscle.abilities(&[KI, FLIP_WITH_TWO_KI]),
        Printed::Scarmaker.abilities(&[Ability::activated(REMOVE_KI)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FEAR)],
                Duration::EndOfTurn,
            ))]),
    ],
);
