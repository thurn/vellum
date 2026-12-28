//! What the card table refuses of a change to the words of every spell and permanent.

use super::super::{Checked, Malformed};
use crate::continuous::LayerSpec;
use crate::effect::Objects;

/// Whether a static ability may have every color word read as its permanent's chosen color
/// ([`crate::Modification::ReadColorWordsAsChosen`]): the engine reads it of every permanent and spell at
/// once, always, and beside no other change.
pub(in crate::check) const fn reads_words_as_chosen(layer: &LayerSpec) -> Checked {
    let every_permanent = matches!(
        layer.affected,
        Objects::All {
            zone: crate::Zone::Battlefield,
            filter: crate::Filter::Any,
        }
    );
    if every_permanent && layer.condition.is_none() && layer.modifications.len() == 1 {
        Ok(())
    } else {
        Err(Malformed::ColorWordsAsChosen)
    }
}
