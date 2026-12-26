// Generated from the card store by `just card header`: notes go below the end marker.
//! Chitterspitter {2}{G}
//! Artifact
//!
//! At the beginning of your upkeep, you may sacrifice a token. If you do, put an acorn counter on
//! this artifact.
//! Squirrels you control get +1/+1 for each acorn counter on this artifact.
//! {G}, {T}: Create a 1/1 green Squirrel creature token.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chitterspitter
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::Chitterspitter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &sacrifice_chosen(you(), Filter::Token, 1)),
            if_then(Condition::Did, &add_counters(this(), CounterKind::Acorn, 1)),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Squirrel),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Acorn),
                &Amount::Counters(Objects::This, CounterKind::Acorn),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SQUIRREL,
            1,
        )),
    ])
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPITTER: &str = Card::Chitterspitter;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Chitterspitter trades a token for an acorn counter at upkeep")
                .battlefield(P0, &[SPITTER, Card::Forest])
                .actions(&[
                    ME.activates(SPITTER, 2),
                    Resolve,
                    ME.controls("Squirrel Token", 1),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.yes(),
                    ME.controls("Squirrel Token", 0),
                ]),
        ];
}
