// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Tyrant {4}{B}
//! Creature — Beholder Skeleton, 4/6
//!
//! Menace
//! Negative Energy Cone — Whenever an attacking creature you control or a blocking creature an
//! opponent controls dies, create a 2/2 black Zombie creature token.
//! {5}{B}: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::DeathTyrant
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            Filter::Attacking,
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                            Filter::Blocking,
                        ]),
                    ])),
                )
            },
        )
        .effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::activated(Cost::mana(mana("{5}{B}")))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .flavor_words(&[FlavorWord::new(0, "Negative Energy Cone")])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
