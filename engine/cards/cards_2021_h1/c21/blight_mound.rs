// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Mound {2}{B}
//! Enchantment
//!
//! Attacking Pests you control get +1/+0 and have menace.
//! Whenever a nontoken creature you control dies, create a 1/1 black and green Pest creature token
//! with "When this token dies, you gain 1 life."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Blight Mound
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::BlightMound
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Attacking,
                Filter::Subtype(Subtype::Pest),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &PEST, 1)),
    ])
    .card()
    .creating(&[&PEST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOUND: &str = Card::BlightMound;
    const PEST: &str = "Pest Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Blight Mound replaces a dead creature with a Pest that attacks as a 2/1",
            )
            .battlefield(P0, &[MOUND, Prop::GreenCreature])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(PEST, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PEST),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        ];
}
