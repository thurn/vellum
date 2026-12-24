//! Whether an ability drafted from Phase's parse is the same value as the ability an audited
//! card file writes for the same Oracle text, for `vellum_scenario same` and the `agree` step of
//! `just card ingest`.
//!
//! [`vellum_card::Ability`] derives `Debug` and not `PartialEq`. Its `Debug` output prints what
//! each `&'static` reference points at, so two definitions written differently, one with prelude
//! helpers and one with the translator's constructors, print the same text exactly when they hold
//! the same value.

use vellum_card::CardDef;

/// The two abilities compared, as `Debug` prints them.
pub struct Compared {
    pub draft: String,
    pub audited: String,
}

impl Compared {
    pub fn same(&self) -> bool {
        self.draft == self.audited
    }
}

/// Compares the ability at `ability` on `draft`'s first face with the first ability of
/// `audited`'s first face. None when either is missing.
pub fn compare(draft: &CardDef, ability: usize, audited: &CardDef) -> Option<Compared> {
    let drafted = draft.faces.first()?.abilities.get(ability)?;
    let checked = audited.faces.first()?.abilities.first()?;
    Some(Compared {
        draft: format!("{:?}", drafted.without_wording()),
        audited: format!("{:?}", checked.without_wording()),
    })
}
