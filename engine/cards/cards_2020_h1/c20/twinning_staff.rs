// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinning Staff {3}
//! Artifact
//!
//! If you would copy a spell one or more times, instead copy it that many times plus an additional
//! time. You may choose new targets for the additional copy.
//! {7}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the
//! copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinningStaff
    .abilities(&[
        Ability::replacing(&Replacement::copies_spell_again(Players::You)),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), yours()]),
            ))
            .effect(&copy_spell(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Twinning Staff adds a second copy to a Fork")
            .interaction(&[
                Card::Badlands,
                Card::Disfigure,
                Card::Fork,
                Card::ScalebanesElite,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                    Card::TwinningStaff,
                    Card::GrizzlyBears,
                    Card::ScalebanesElite,
                ],
            )
            .hand(P0, &[Card::Disfigure, Card::Fork])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Disfigure),
                Action::cast(P0, Card::Fork),
                Action::choose(P0, DecisionKind::Target, Card::ScalebanesElite),
                Action::choose(P0, DecisionKind::Target, Card::ScalebanesElite),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Disfigure),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Fork),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::GrizzlyBears),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::ScalebanesElite),
                    count: 1,
                }),
            ])];
}
