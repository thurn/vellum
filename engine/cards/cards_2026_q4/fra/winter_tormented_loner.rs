// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter, Tormented Loner {2}{B}
//! Legendary Creature — Human Warlock, 0/3
//!
//! When Winter enters, you may sacrifice a creature or planeswalker. When you do, each opponent
//! sacrifices a creature of their choice.
//! Winter gets +1/+0 for each creature and planeswalker card in your graveyard.
// End of the generated card header.
// Provisional (unread 3c38f4794ce5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterTormentedLoner
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    1,
                ),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                )),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
