// Generated from the card store by `just card header`: notes go below the end marker.
//! Gremlin Infestation {3}{R}
//! Enchantment — Aura
//!
//! Enchant artifact
//! At the beginning of your end step, this Aura deals 2 damage to enchanted artifact's controller.
//! When enchanted artifact is put into a graveyard, create a 2/2 red Gremlin creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gremlin Infestation
static GREMLIN: CardDef = Token::GremlinToken.card();

pub static CARD: CardDef = Printed::GremlinInfestation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&deal_damage_to(controller_of(Objects::AttachedTo), 2)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens(you(), &GREMLIN, 1)),
    ])
    .card()
    .creating(&[&GREMLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A noncreature artifact put into a graveyard leaves a Gremlin")
                .interaction(&[Card::Naturalize])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::GremlinInfestation, Card::Naturalize])
                .battlefield(P1, &[Prop::Artifact])
                .actions(&[
                    ME.casts(Card::GremlinInfestation),
                    Resolve,
                    ME.casts(Card::Naturalize),
                    ME.targets(Prop::Artifact),
                    Resolve,
                    Resolve,
                    ME.controls("Gremlin Token", 1),
                ]),
        ];
}
