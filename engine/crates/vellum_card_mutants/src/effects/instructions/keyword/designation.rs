//! Neighbours of the instructions that give or end a designation ([`DesignationEffect`]).

use vellum_card::{DesignationEffect, Effect, KeywordEffect};

use super::super::super::super::Kind;
use super::given::status;

pub(super) fn neighbours(effect: DesignationEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        DesignationEffect::Suspect(objects) => status(
            objects,
            |it| KeywordEffect::Designation(DesignationEffect::Suspect(it)),
            add,
        ),
        DesignationEffect::Unsuspect(objects) => status(
            objects,
            |it| KeywordEffect::Designation(DesignationEffect::Unsuspect(it)),
            add,
        ),
        DesignationEffect::Ungoad(objects) => status(
            objects,
            |it| KeywordEffect::Designation(DesignationEffect::Ungoad(it)),
            add,
        ),
        DesignationEffect::GoadNamedHere => {
            add(Kind::Keyword, "goads nothing".to_owned(), Effect::NOTHING);
        }
        DesignationEffect::Detain(objects) => status(
            objects,
            |it| KeywordEffect::Designation(DesignationEffect::Detain(it)),
            add,
        ),
        DesignationEffect::BecomeRenowned(objects) => {
            status(
                objects,
                |it| KeywordEffect::Designation(DesignationEffect::BecomeRenowned(it)),
                add,
            );
        }
        DesignationEffect::BecomeSaddled(objects) => status(
            objects,
            |it| KeywordEffect::Designation(DesignationEffect::BecomeSaddled(it)),
            add,
        ),
    }
}
