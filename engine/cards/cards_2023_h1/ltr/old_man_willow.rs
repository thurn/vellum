// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Man Willow {2}{B}{G}
//! Legendary Creature — Treefolk, */*
//!
//! Old Man Willow's power and toughness are each equal to the number of lands you control.
//! Whenever Old Man Willow attacks, you may sacrifice another creature or a token. When you do,
//! target creature an opponent controls gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::OldManWillow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&YOUR_LANDS, &YOUR_LANDS)],
        }),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(
                    you(),
                    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Token]),
                ),
            ),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
