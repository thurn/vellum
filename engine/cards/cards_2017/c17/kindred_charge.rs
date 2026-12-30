// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindred Charge {4}{R}{R}
//! Sorcery
//!
//! Choose a creature type. For each creature you control of the chosen type, create a token that's
//! a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_OF_YOURS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Chosen(ChosenKind::CreatureType),
]);

pub static CARD: CardDef = Printed::KindredCharge
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            for_each_object(
                permanents(CHOSEN_OF_YOURS),
                &create_copy(you(), Objects::Each),
            ),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();
