// Generated from the card store by `just card header`: notes go below the end marker.
//! Romulan Bird-of-Prey {1}{U}
//! Artifact — Spacecraft, 4/4
//!
//! Cloaking Device — As long as this Spacecraft isn't a creature, it has hexproof.
//! Whenever you cast a noncreature spell, if this Spacecraft isn't a creature, put two charge
//! counters on it.
//! Station
//! 8+ | Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RomulanBirdOfPrey
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Not(&Condition::Is(
                this(),
                Filter::Types(Types::CREATURE),
            ))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&Condition::Not(&Condition::Is(
                this(),
                Filter::Types(Types::CREATURE),
            )))
            .effect(&add_counters(this(), CounterKind::Charge, 2)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .flavor_words(&[FlavorWord::new(0, "Cloaking Device")])
    .card();
