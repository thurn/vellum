// Generated from the card store by `just card header`: notes go below the end marker.
//! Briarbridge Patrol {3}{G}
//! Creature — Human Warrior, 3/3
//!
//! Whenever this creature deals damage to one or more creatures, investigate. (Create a Clue token.
//! It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! At the beginning of each end step, if you sacrificed three or more Clues this turn, you may put
//! a creature card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
use vellum_card::{Dealing, Subject};

static CLUES: Filter = Filter::Subtype(Subtype::Clue);

pub static CARD: CardDef = Printed::BriarbridgePatrol
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to_one_or_more(
            Subject::This,
            Dealing::Any,
            &creature(),
        ))
        .effect(&investigate()),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::SacrificedMatching(&CLUES),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ])),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
