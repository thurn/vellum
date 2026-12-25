// Generated from the card store by `just card header`: notes go below the end marker.
//! Norwood Priestess {2}{G}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: You may put a green creature card from your hand onto the battlefield. Activate only during
//! your turn, before attackers are declared.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorwoodPriestess
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::GREEN),
                    ]),
                ),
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
        ]))])
    .card();
