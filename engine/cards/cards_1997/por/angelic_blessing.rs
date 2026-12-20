// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Blessing {2}{W}
//! Sorcery
//!
//! Target creature gets +3/+3 and gains flying until end of turn. (It can't be blocked except by
//! creatures with flying or reach.)
// End of the generated card header.
// Phase draft f50e31a2bc11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
