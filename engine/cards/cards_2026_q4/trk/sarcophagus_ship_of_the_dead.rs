// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarcophagus, Ship of the Dead {2}{R}
//! Legendary Artifact — Spacecraft, 4/4
//!
//! Other creatures you control get +1/+0.
//! Whenever a creature dies, if Sarcophagus isn't a creature, put a charge counter on it.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
//! 10+ | Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarcophagusShipOfTheDead
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .only_if(&Condition::Not(&Condition::Is(
            this(),
            Filter::Types(Types::CREATURE),
        )))
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<10>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
