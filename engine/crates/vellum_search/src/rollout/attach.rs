//! Whether to move an Aura or Equipment that the seat may attach to something else.

use vellum_engine::layout::Layout;
use vellum_engine::{Choice, Decision, Opt};

use super::Pick;
use super::policy::Policy;

impl<L: Layout> Policy<'_, L> {
    /// The answer to an optional host for one Aura or Equipment: the most valuable permanent
    /// offered, if it is worth more than the one it is attached to now. One attached to an
    /// opponent's permanent, as Pacifism is, stays there.
    pub(super) fn may_attach_to(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let host =
            (d.about.one_per_stack().sole()).and_then(|slot| self.obs.object(slot).attached_to());
        let kept = host.map_or(-1, |host| self.value(host).max(0));
        let stays = host.is_some_and(|host| self.obs.controller(host) != self.me);
        pick.choose(d, |c| match c.option() {
            Some(Opt::Done) => Some(0),
            Some(Opt::Object(slot)) if !stays => {
                Some(self.value(slot).max(0) - kept).filter(|&gain| gain > 0)
            }
            _ => None,
        })
    }
}
