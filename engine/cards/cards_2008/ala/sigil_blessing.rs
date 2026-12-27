// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil Blessing {G}{W}
//! Instant
//!
//! Until end of turn, target creature you control gets +3/+3 and other creatures you control get
//! +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigilBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            modify(
                except_those(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
