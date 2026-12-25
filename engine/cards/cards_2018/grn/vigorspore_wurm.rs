// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigorspore Wurm {5}{G}
//! Creature — Wurm, 6/4
//!
//! Undergrowth — When this creature enters, target creature gains vigilance and gets +X/+X until
//! end of turn, where X is the number of creature cards in your graveyard.
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread b9837c6bb293, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigorsporeWurm
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .undergrowth()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::pt_by(
                        &Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Types(Types::CREATURE),
                        )),
                        &Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Types(Types::CREATURE),
                        )),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
