//! Which objects of a view are drawn again, and which are kept from the view before.
//!
//! A step of a game changes few objects, and drawing all of them again for each seat at each
//! step was nearly a tenth of the cost of replaying a scene. A kept object also shares its
//! record with the view before ([`ObjectView`]), so what follows (the table a script starts
//! from, the comparison of two tables) passes over it without reading it.

use vellum_card::Governed;
use vellum_engine::event::ReplacementKind;
use vellum_engine::state::RuleKind;
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, Layout, Observation, SlotId, State, Zone};

use super::super::{ObjectId, ObjectView};
use super::object_view;

/// What a seat's latest view drew: its objects, and the position it drew them from.
pub struct Drawn<L: Layout> {
    state: Box<State<L>>,
    /// In slot order, as [`PlayerView::objects`](super::PlayerView::objects) is.
    objects: Vec<ObjectView>,
}

impl<L: Layout> Drawn<L> {
    /// `objects`, those of a finished view of the position `state`.
    pub fn new(state: &State<L>, objects: &[ObjectView]) -> Self {
        Self {
            state: Box::new(state.clone()),
            objects: objects.to_vec(),
        }
    }

    /// The object in `slot` as the view showed it.
    fn object(&self, slot: ObjectId) -> Option<&ObjectView> {
        let at = self.objects.binary_search_by_key(&slot, |o| o.slot).ok()?;
        Some(&self.objects[at])
    }
}

/// Draws the objects of one view, keeping those that nothing has changed since `before`.
pub(super) struct Drawing<'a, L: Layout> {
    pub(super) t: &'a GameTable,
    pub(super) obs: Observation<'a, L>,
    before: Option<&'a Drawn<L>>,
    /// Every permanent is unchanged since `before`, and no other has come or gone.
    same_permanents: bool,
}

impl<'a, L: Layout> Drawing<'a, L> {
    /// Keeps nothing without `before`, or when something that any object may read has changed
    /// since. A merged permanent shows the abilities and names of the cards under it, so a
    /// game that can merge cards draws every object.
    pub(super) fn new(
        t: &'a GameTable,
        obs: Observation<'a, L>,
        before: Option<&'a Drawn<L>>,
    ) -> Self {
        let before = before.filter(|drawn| {
            !t.can(Capability::Merges) && obs.shown().stores_unchanged(&drawn.state)
        });
        let same_permanents = before.is_some_and(|drawn| {
            let (now, then) = (obs.shown(), &*drawn.state);
            now.battlefield() == then.battlefield()
                && now.phased_out() == then.phased_out()
                && (now.battlefield().iter()).all(|&slot| now.object_unchanged(then, slot))
        });
        Self {
            t,
            obs,
            before,
            same_permanents,
        }
    }

    /// The view of the object in `slot`. One that was kept still has the marks the view before
    /// gave it ([`super::finish_objects`]).
    ///
    /// A permanent is kept only while every permanent is unchanged, since much of what it shows
    /// comes from others: the name an Aura sets, a restriction from an Equipment, a count. One
    /// drawn again that says the same still shares the record of the view before.
    pub(super) fn object(&self, slot: L::Slot) -> ObjectView {
        let was =
            (self.before).and_then(|drawn| Some((drawn, drawn.object(ObjectId(slot.num()))?)));
        let Some((drawn, was)) = was else {
            return object_view(self.t, self.obs, slot);
        };
        let state = self.obs.shown();
        if state.object_unchanged(&drawn.state, slot)
            && (self.same_permanents || state.object(slot).zone() != Zone::Battlefield)
            && !self.reads_more_than_itself(slot, was)
        {
            return was.clone();
        }
        let now = object_view(self.t, self.obs, slot);
        if now == *was { was.clone() } else { now }
    }

    /// Whether the view of the object in `slot`, which the view before drew as `was`, says
    /// something found by reading more than the object, what is stored about it and, for a
    /// permanent, the other permanents: a card in another zone, a rule in force, the turn or the
    /// open question. Each case here is one
    /// field that [`object_view`] fills so, and a field that comes to read more of the game
    /// needs a case of its own.
    fn reads_more_than_itself(&self, slot: L::Slot, was: &ObjectView) -> bool {
        let Self { t, obs, .. } = *self;
        let object = obs.object(slot);
        let known = obs.knows(slot);
        // `hidden_pick`: the open question's picks.
        if was.hidden_pick || obs.hidden_picks().contains(slot) {
            return true;
        }
        // `evidence`: the cards of the graveyard. Whether a card has a cost that collects any is
        // its own, so one that showed none still shows none.
        // `undergrowth` counts the graveyard too, for a card whose own ability says so, and
        // `party` the permanents.
        if was.evidence.is_some() || was.undergrowth.is_some() || was.party.is_some() {
            return true;
        }
        match object.zone() {
            Zone::Battlefield => {
                // `condition_progress` counts cards in other zones too. Which conditions a
                // permanent has is its own, so one that showed none still shows none.
                !was.condition_progress.is_empty()
                    // `attack_limit`: the direction its source chose last. Every creature shows
                    // or lacks it according to permanents other than itself.
                    || (t.rules_of(RuleKind::CantAttackYou).iter())
                        .any(|id| matches!(t.rule(id).what, Governed::AttackNearest(_)))
                    // The pile label lasts only until the chooser answers.
                    || was.designations.iter().any(|mark| matches!(mark, super::DesignationView::PileChoice { .. }))
                    // `ability_changes`: the condition of a ban on attacking or blocking.
                    || [
                        RuleKind::CantAttack,
                        RuleKind::CreaturesCantAttack,
                        RuleKind::PlayerCantAttack,
                        RuleKind::CantBlock,
                    ]
                        .into_iter()
                        .any(|kind| !t.rules_of(kind).is_empty())
                    // `doesnt_untap`: the condition of a rule that keeps it tapped.
                    || object.is_tapped()
                        && (!t.rules_of(RuleKind::StaysTapped).is_empty()
                            || t.replaces_any().replaces(ReplacementKind::Untap))
            }
            // `cost`: life for a spell cast from the top.
            Zone::Library => known && t.can(Capability::LibraryTop),
            Zone::Hand | Zone::Graveyard => {
                vellum_engine::costs_in_hand_change(t)
                    // `cost`: life beside it, while a rule lets the viewer cast it from there.
                    || object.zone() == Zone::Graveyard
                        && !t.rules_of(RuleKind::CastFromGraveyard).is_empty()
                    // `text`: the number of spells cast this turn.
                    || object.zone() == Zone::Hand && t.can(Capability::SpellsCast)
                    // `pt`: an ability that defines it, usually by a count.
                    || super::super::defined_pt::defines(t, obs, slot)
            }
            // `cost` and `pt` for a card in exile, by the permission to cast it; the modes,
            // the cost and the numbers of a spell. Few objects are in either at once.
            _ => true,
        }
    }
}
