// Generated from the card store by `just card header`: notes go below the end marker.
//! Prepare {1}{W}
//! Instant
//!
//! Untap target creature. It gets +2/+2 and gains lifelink until end of turn.
//!
//! Fight {3}{G}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Target creature you control fights target creature an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PrepareFight,
    PrintedShape::Prepare,
    &[
        Printed::Prepare.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &sequence(&[
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::LIFELINK),
                    ],
                    Duration::EndOfTurn,
                ),
            ]),
        )]),
        Printed::Fight
            .abilities(&[Ability::spell()
                .targeting(&[
                    TargetSpec::permanent(creature_you_control()),
                    TargetSpec::permanent(Filter::All(&[
                        creature(),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                ])
                .effect(&fight(target(), nth_target(1)))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
