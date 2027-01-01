// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Headhunter {B/R}{B/R}{B/R}{B/R}
//! Creature — Human Knight, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {B/R}{B/R}{B/R}, Sacrifice another creature or an artifact: This creature deals 2 damage to
//! target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteHeadhunter
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{B/R}{B/R}{B/R}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::All(&[creature(), Filter::ANOTHER]),
            Filter::Types(Types::ARTIFACT),
        ]))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(2),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEADHUNTER: &str = Card::EliteHeadhunter;
    const COATING: &str = Card::LiquimetalCoating;
    const BEARS: &str = Card::GrizzlyBears;

    const TABLE: Scenario = Scenario::setup()
        .interaction(&[COATING])
        .battlefield(
            P0,
            &[HEADHUNTER, COATING, Card::Swamp, Card::Swamp, Card::Swamp],
        )
        .battlefield(P1, &[BEARS]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Elite Headhunter that is an artifact can be sacrificed to its own ability")
            .actions(&[
                ME.activates(COATING, 0),
                ME.targets(HEADHUNTER),
                Resolve,
                ME.activates(HEADHUNTER, 0),
                ME.targets(BEARS),
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(HEADHUNTER),
                Resolve,
                ME.controls(HEADHUNTER, 0),
                THEM.controls(BEARS, 0),
            ]),
    ];
}
