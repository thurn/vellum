// Generated from the card store by `just card header`: notes go below the end marker.
//! Fugitive Droid {U}
//! Artifact Creature — Robot Scientist, 1/1
//!
//! This creature can't be blocked if an artifact entered the battlefield under your control this
//! turn.
//! {U}, Sacrifice this creature: Counter target spell that targets an artifact or creature you
//! control.
// End of the generated card header.
// Provisional (unread 4f857c8c44c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FugitiveDroid
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::AnyOf(&[
                            Filter::All(&[
                                Filter::Types(Types::ARTIFACT),
                                Filter::Whose(&Players::You),
                            ]),
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]),
                        ]),
                    }),
                    only: false,
                },
            ))
            .effect(&counter(target())),
    ])
    .card();
