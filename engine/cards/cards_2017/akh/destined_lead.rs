// Generated from the card store by `just card header`: notes go below the end marker.
//! Destined {1}{B}
//! Instant
//!
//! Target creature gets +1/+0 and gains indestructible until end of turn.
//!
//! Lead {3}{G}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! All creatures able to block target creature this turn do so.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DestinedLead,
    PrintedShape::Destined,
    &[
        Printed::Destined.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Lead
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::MustBlock(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
