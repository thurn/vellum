// Generated from the card store by `just card header`: notes go below the end marker.
//! Dramatic Finale {W/B}{W/B}{W/B}{W/B}
//! Enchantment
//!
//! Creature tokens you control get +1/+1.
//! Whenever one or more nontoken creatures you control die, create a 2/1 white and black Inkling
//! creature token with flying. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dramatic Finale
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
)
.batched();
static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DramaticFinale
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &INKLING, 1)),
    ])
    .card()
    .creating(&[&INKLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FINALE: &str = Card::DramaticFinale;
    const WRATH: &str = Card::DayOfJudgment;
    const INKLING: &str = "Inkling Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Dramatic Finale makes one Inkling for two creatures that die at once, and pumps it",
    )
    .interaction(&[WRATH])
    .battlefield(
        P0,
        &[
            FINALE,
            Prop::Vanilla,
            Prop::Vanilla,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .hand(P0, &[WRATH])
    .actions(&[
        ME.casts(WRATH),
        Resolve,
        Resolve,
        ME.controls(INKLING, 1),
        ME.token_pt(INKLING, 3, 2),
    ])];
}
