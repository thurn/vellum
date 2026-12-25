// Generated from the card store by `just card header`: notes go below the end marker.
//! Braided Net {2}{U}
//! Artifact
//!
//! This artifact enters with three net counters on it.
//! {T}, Remove a net counter from this artifact: Tap another target nonland permanent. Its
//! activated abilities can't be activated for as long as it remains tapped.
//! Craft with artifact {1}{U}
//!
//! Braided Quipu
//! Artifact
//!
//! {3}{U}, {T}: Draw a card for each artifact you control, then put this artifact into its owner's
//! library third from the top.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BraidedNet,
    PrintedShape::BraidedNet,
    &[
        Printed::BraidedNet.abilities(&[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::Net,
                &Amount::Fixed(3),
            )),
            Ability::activated(Cost::of(
                ManaCost::NONE,
                &[CostPart::TAP, CostPart::remove(CounterKind::Net)],
            ))
            .target(&TargetSpec::permanent(nonland()).other())
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::EachPlayer,
                        what: Governed::ActivateAbilitiesOf(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileAffectedTapped,
                },
            ])),
            Ability::craft(Cost::of(
                mana("{1}{U}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ARTIFACT),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::BraidedQuipu.abilities(&[Ability::activated(Cost::of(
            mana("{3}{U}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    yours(),
                ]))),
            },
            put_into_library(this(), LibraryPosition::FromTop(3)),
        ]))]),
    ],
);
