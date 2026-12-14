//! The rule changes resolved effects make for one object that are about something besides
//! it: the attackers a creature must block if able, and the players who goaded it.
//!
//! Implements: none. Reads the Effects store's rule changes, cited where the rules read them.

use super::{Affects, Kinds, Payload};
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::player_set::PlayerSet;
use crate::rule_changes::RuleId;
use crate::state::State;
use crate::store::SeatBoundKind;

impl<L: Layout> State<L> {
    /// The objects the rule change the game numbered `rule` is about for `object`, of the
    /// effects that started it for that pair ([`Continuous::RuleWith`]), each once for each
    /// such effect: the attackers a creature must block if able. An object that has left
    /// since is still named, as it was, and is current no more ([`State::is_current`]).
    #[cold]
    #[inline(never)]
    pub fn rule_partners(
        &self,
        object: ObjectRef<L>,
        rule: RuleId,
    ) -> impl Iterator<Item = ObjectRef<L>> + '_ {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let Payload::RuleWith(id, other) = e.payload else {
                return None;
            };
            (id == rule && e.affected == affected).then_some(other)
        })
    }

    /// The players who have goaded the creature `object` and whose goading lasts now
    /// (see [CR 701.15a]): "Until the next turn of the controller of that spell or ability,
    /// that creature is goaded." Each is the player of an effect on it that started `goaded`,
    /// the game's number for [`vellum_card::GOADED`], and lasts until that player's next turn.
    /// Each player counts once (see [CR 701.15d]): "Once a player has goaded a creature, the
    /// same player goading it again has no effect."
    ///
    /// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
    /// [CR 701.15d]: https://yawgatog.com/resources/magic-rules/#R70115d
    #[cold]
    #[inline(never)]
    pub fn goaders(&self, object: ObjectRef<L>, goaded: RuleId) -> PlayerSet {
        let affected = Affects::object(object);
        let mut goaders = PlayerSet::default();
        for e in self.effects.of(Kinds::RULE) {
            if e.affected == affected
                && e.payload == Payload::Rule(goaded)
                && let Some((SeatBoundKind::NextTurn, player)) = e.duration.seated()
            {
                goaders.insert(player);
            }
        }
        goaders
    }
}
