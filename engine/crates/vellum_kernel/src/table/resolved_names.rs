//! The names that resolving effects of the game's cards set for permanents, as "it becomes a
//! legendary creature named Mileva, the Stalwart" does ([`Modification::SetName`]), numbered so
//! that a stored effect holds a number.
//!
//! Implements: none. Reads card definitions.

use vellum_card::{CardDef, Modification};

/// The names, each once, in the order of the cards.
///
/// # Panics
///
/// For a game with more than 256 of them.
pub(super) fn of(defs: &[&CardDef]) -> Vec<&'static str> {
    let names = std::cell::RefCell::new(Vec::new());
    let faces = defs.iter().flat_map(|def| def.faces);
    for effect in faces
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects)
    {
        effect.any(&|instruction| {
            // What a permanent is put onto the battlefield as counts too, as "return this card to
            // the battlefield. She's a land named Moon" does.
            let modifications = instruction.modifications().iter();
            for name in modifications.filter_map(Modification::sets_name) {
                if !names.borrow().contains(&name) {
                    names.borrow_mut().push(name);
                }
            }
            false
        });
    }
    let names = names.into_inner();
    assert!(
        names.len() <= 256,
        "a stored effect numbers a name in a byte"
    );
    names
}

impl super::GameTable {
    /// The protections that stored effects name by number, in order.
    #[inline]
    pub(crate) fn protections(&self) -> &[vellum_card::Protection] {
        &self.protections
    }

    /// The number of `name` among the names resolving effects set, if one sets it.
    pub fn number_of_resolved_name(&self, name: &str) -> Option<u8> {
        let at = self.resolved_names.iter().position(|&n| n == name)?;
        u8::try_from(at).ok()
    }

    /// The name with this number ([`crate::state::LayerChange::SetName`]).
    pub fn resolved_name(&self, number: u8) -> &'static str {
        self.resolved_names[usize::from(number)]
    }
}
