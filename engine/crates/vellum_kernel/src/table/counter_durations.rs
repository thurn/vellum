//! The kind of counter that keeps a card's effect going, "for as long as that land has a blight
//! counter on it" ([`Duration::WhileAffectedHas`]), found once for the game's table.
//!
//! Implements: none. Reads card definitions.

use crate::ids::CardId;
use vellum_card::{CardDef, CounterKind, Duration, Effect};

/// The kind of counter an effect of `def` lasts for, if one lasts so.
///
/// # Panics
///
/// For a card that names two kinds, which a stored effect could not tell apart.
fn kind_of(def: &CardDef) -> Option<CounterKind> {
    let kinds = std::cell::RefCell::new(Vec::new());
    for face in def.faces {
        for effect in
            (face.abilities.iter().chain(face.grants)).flat_map(vellum_card::Ability::data_effects)
        {
            effect.any(&|instruction| {
                if let Effect::Modify {
                    duration: Duration::WhileAffectedHas(kind),
                    ..
                } = instruction
                    && !kinds.borrow().contains(kind)
                {
                    kinds.borrow_mut().push(*kind);
                }
                false
            });
        }
    }
    let kinds = kinds.into_inner();
    assert!(
        kinds.len() <= 1,
        "{}: its effects last while a permanent has counters of more than one kind",
        def.name
    );
    kinds.first().copied()
}

/// The kind of each card of `defs` that has one, by its game index.
pub(super) fn of(defs: &[&CardDef]) -> Vec<(usize, CounterKind)> {
    (defs.iter().enumerate())
        .filter_map(|(at, def)| kind_of(def).map(|kind| (at, kind)))
        .collect()
}

impl super::GameTable {
    /// The kind of counter that keeps an effect of `card` going, "for as long as [it] has a
    /// [kind] counter on it" ([`crate::store::Duration::WhileCounter`]). A card names one kind at
    /// most, so the effect need not say which.
    pub fn kept_by_counter(&self, card: impl CardId) -> Option<CounterKind> {
        (self.kept_by_counter.iter()).find_map(|&(at, kind)| (at == card.index()).then_some(kind))
    }
}
