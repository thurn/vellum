// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapling Nursery {6}{G}{G}
//! Enchantment
//!
//! Affinity for Forests (This spell costs {1} less to cast for each Forest you control.)
//! Landfall — Whenever a land you control enters, create a 3/4 green Treefolk creature token with
//! reach.
//! {1}{G}, Exile this enchantment: Treefolk and Forests you control gain indestructible until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sapling Nursery
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static TREEFOLK: CardDef = Token::TreefolkToken.keywords(Keywords::REACH).card();

static AFFINITY: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ]))));

pub static CARD: CardDef = Printed::SaplingNursery
    .abilities(&[
        Ability::affinity(&AFFINITY),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &TREEFOLK, 1)),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::This(CostAction::Exile)])).effect(
            &modify(
                permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Treefolk),
                        Filter::Subtype(Subtype::Forest),
                    ]),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card()
    .creating(&[&TREEFOLK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
