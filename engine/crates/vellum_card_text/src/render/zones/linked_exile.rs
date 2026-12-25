//! "The cards exiled with this" where the cost that exiled them exiled the permanent too.

use super::Ctx;
use crate::cost::{CostAction, CostPart};
use crate::effect::{Objects, PutOnto};
use crate::ids::Zone;

impl Ctx {
    /// "Return all cards exiled with this Vehicle except this card to the battlefield tapped
    /// under their owners' control": an ability of the face exiles its own permanent together
    /// with the others its player chooses, and only the others are exiled with it.
    pub(super) fn return_all_exiled_but_this(
        &mut self,
        onto: &PutOnto,
        tapped: &str,
    ) -> Option<String> {
        let plain = onto.objects == Objects::ExiledWithThis
            && onto.under.is_none()
            && onto.attacking.is_none()
            && onto.counters.is_empty()
            && onto.changed.is_empty();
        let exiles_both = |parts: &[CostPart]| {
            parts.contains(&CostPart::EXILE)
                && parts.iter().any(|part| {
                    matches!(part, CostPart::Chosen(CostAction::Exile, others)
                        if others.zone == Zone::Battlefield)
                })
        };
        let mut abilities = self.face?.abilities.iter();
        if !plain || !abilities.any(|ability| exiles_both(ability.cost().parts())) {
            return None;
        }
        let this = self.this.clone();
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(format!(
            "return all cards exiled with {this} except this card to the battlefield{tapped} \
             under their owners' control"
        ))
    }
}
