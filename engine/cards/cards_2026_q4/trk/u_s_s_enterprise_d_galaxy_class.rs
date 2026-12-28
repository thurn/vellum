// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Enterprise-D, Galaxy-Class {3}
//! Legendary Artifact — Spacecraft, 4/5
//!
//! Whenever one or more charge counters are put on U.S.S. Enterprise-D for the first time each
//! turn, exile the top card of your library. You may play that card this turn.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
//! 7+ | Flying, vigilance
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::USSEnterpriseDGalaxyClass
    .abilities(&[
        Ability::triggered(&Trigger::counters_put(
            Some(CounterKind::Charge),
            vellum_card::Subject::This,
        ))
        .first_time_each_turn()
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<7>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .card();
