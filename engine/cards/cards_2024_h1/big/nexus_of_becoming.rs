// Generated from the card store by `just card header`: notes go below the end marker.
//! Nexus of Becoming {6}
//! Artifact
//!
//! At the beginning of combat on your turn, draw a card. Then you may exile an artifact or creature
//! card from your hand. If you do, create a token that's a copy of the exiled card, except it's a
//! 3/3 Golem artifact creature in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NexusOfBecoming
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(3, 3),
        CopyChange::AddSubtype(Subtype::Golem),
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
    ])])
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                draw(you(), 1),
                may_choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
                if_then(
                    Condition::Did,
                    &create_copy_except(you(), those(), ExceptIx::new(0)),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
