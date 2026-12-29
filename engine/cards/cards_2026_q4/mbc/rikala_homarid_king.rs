// Generated from the card store by `just card header`: notes go below the end marker.
//! Rikala, Homarid King {1}{G}{U}
//! Legendary Creature — Lobster Noble, 0/4
//!
//! At the beginning of your upkeep, put a tide counter on Rikala. Then if there are four or more
//! tide counters on Rikala, remove them.
//! Creatures you control get +1/+0 for each tide counter on Rikala.
//! Whenever you tap an Island for mana, if there are three or more tide counters on Rikala, add an
//! additional {U}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TIDE_COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::Tide);

pub static CARD: CardDef = Printed::RikalaHomaridKing
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Tide, 1),
            if_then(
                Condition::Compare(TIDE_COUNTERS, Comparison::AtLeast, Amount::Fixed(4)),
                &remove_all_counters_of_kind(&Objects::This, CounterKind::Tide),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &TIDE_COUNTERS,
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Subtype(Subtype::Island)),
            Added::Of(ManaSet::one(ManaColor::Blue)),
        ))
        .only_if(&Condition::Compare(
            TIDE_COUNTERS,
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .card();
