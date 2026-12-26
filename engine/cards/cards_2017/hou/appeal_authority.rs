// Generated from the card store by `just card header`: notes go below the end marker.
//! Appeal {G}
//! Sorcery
//!
//! Until end of turn, target creature gains trample and gets +X/+X, where X is the number of
//! creatures you control.
//!
//! Authority {1}{W}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Tap up to two target creatures your opponents control. Creatures you control gain vigilance
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(Filter::All(&[creature(), yours()]));

pub static CARD: CardDef = card_with_shape(
    Card::AppealAuthority,
    PrintedShape::Appeal,
    &[
        Printed::Appeal.abilities(&[Ability::spell()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::plus_pt_by(&Amount::Count(&YOURS), &Amount::Count(&YOURS)),
                ],
                Duration::EndOfTurn,
            ))]),
        Printed::Authority
            .abilities(&[Ability::spell()
                .target(&TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
                ))
                .effect(&sequence(&[
                    Effect::Tap(target()),
                    modify(
                        YOURS,
                        &[Modification::AddKeywords(Keywords::VIGILANCE)],
                        Duration::EndOfTurn,
                    ),
                ]))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
