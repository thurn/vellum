// Generated from the card store by `just card header`: notes go below the end marker.
//! Taigam, Sidisi's Hand {3}{U}{B}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Skip your draw step.
//! At the beginning of your upkeep, look at the top three cards of your library. Put one of them
//! into your hand and the rest into your graveyard.
//! {B}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaigamSidisisHand
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&dig_choose(
            you(),
            3,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        )),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::TAP, CostPart::exile_x_from_graveyard(Filter::Any)],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
