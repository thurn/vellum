// Generated from the card store by `just card header`: notes go below the end marker.
//! The Kingpin of Crime {1}{W}{B}
//! Legendary Creature — Human Villain, 1/5
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! Whenever you attack, you may pay 2 life. If you do, until end of turn, creatures you control
//! with toughness greater than their power assign combat damage equal to their toughness rather
//! than their power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BY_TOUGHNESS: RuleChange = assigns_combat_damage(
    permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::stat(Stat::Toughness, Comparison::MoreThan, StatValue::OwnPower),
    ])),
    Assigns::Toughness,
);

pub static CARD: CardDef = Printed::TheKingpinOfCrime
    .abilities(&[
        Ability::EXTORT,
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Any,
            Declared::ANY,
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
            if_then(
                if_you_do(),
                &change_rule(&BY_TOUGHNESS, Duration::EndOfTurn),
            ),
        ])),
    ])
    .card();
