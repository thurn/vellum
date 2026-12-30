// Generated from the card store by `just card header`: notes go below the end marker.
//! The Meep {2}{B}
//! Legendary Creature — Alien, 0/4
//!
//! Ward—Pay 3 life.
//! Whenever The Meep attacks, you may sacrifice another creature. If you do, creatures you control
//! have base power and toughness X/X until end of turn, where X is the sacrificed creature's mana
//! value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMeep
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(3)])),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
                ),
                if_then(
                    Condition::Did,
                    &modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        &[Modification::SetBasePt(
                            &Amount::ManaValue(Objects::Sacrificed),
                            &Amount::ManaValue(Objects::Sacrificed),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
