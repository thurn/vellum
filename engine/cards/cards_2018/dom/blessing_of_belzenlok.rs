// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessing of Belzenlok {B}
//! Instant
//!
//! Target creature gets +2/+1 until end of turn. If it's legendary, it also gains lifelink until
//! end of turn.
// End of the generated card header.
// Provisional (unread fe35b303be96, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BlessingOfBelzenlok
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
