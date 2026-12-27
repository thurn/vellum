//! The source of the damage that a waiting ability triggered on, carried beside the permanent
//! dealt it.
//!
//! Implements: none. Stores it for the rules of damage triggers (see CR 603.2).

use super::TriggerInfo;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;

impl<L: Layout> State<L> {
    /// `info`, whose object is the permanent dealt damage, naming `dealer`, its source, too
    /// ([`vellum_card::Objects::TriggeredDealer`]). It takes the place of the event's player, as
    /// what [`State::carry_beside`] carries does. It is marked as an entrant with no X is, so that
    /// its last known information is kept from the moment it leaves the battlefield (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    ///
    /// # Errors
    ///
    /// [`Full`] if there is no room for the row.
    #[cold]
    #[inline(never)]
    pub fn carry_dealer(
        &mut self,
        info: TriggerInfo<L>,
        dealer: ObjectRef<L>,
    ) -> Result<TriggerInfo<L>, Full> {
        let info = self.carry_beside(info, dealer)?;
        if let Some(row) = self.carried_objects.as_mut_slice().last_mut() {
            row.entrant = L::Count::ONE;
        }
        Ok(info)
    }

    /// The source that the ability with `info` carries ([`State::carry_dealer`]), whether or not it
    /// is where it was. A token that has left a stack of them since is a later row of the group,
    /// so the first is the one that stayed.
    pub fn carried_dealer(&self, info: TriggerInfo<L>) -> Option<ObjectRef<L>> {
        if !info.carries_group() {
            return None;
        }
        (self.carried_objects.iter())
            .find(|row| row.group == info.subject)
            .and_then(super::CarriedObject::object)
    }
}
