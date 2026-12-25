// Generated from the card store by `just card header`: notes go below the end marker.
//! Rundvelt Hordemaster {1}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! Other Goblins you control get +1/+1.
//! Whenever this creature or another Goblin you control dies, exile the top card of your library.
//! If it's a Goblin creature card, you may cast that card until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const GOBLIN_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RundveltHordemaster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Goblin),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&GOBLIN_DIES).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            if_then(
                Condition::CardIs(
                    those(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Goblin),
                    ]),
                ),
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN,
                ),
            ),
        ])),
    ])
    .card();
