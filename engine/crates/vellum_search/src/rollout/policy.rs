//! [`Policy`]: one decision's view, and the rules' scores for what it offers.

use crate::bounded::Quantity as _;
use std::cell::Cell;

use vellum_engine::card::{
    Ability, AbilityKind, Behavior, CastingOption, Castings, CostPart, Effect, Face, FaceIx,
    Keywords, ObjectAbility, Objects, Players, Quantities, TriggerEvent, Types,
};
use vellum_engine::filter::Filter;
use vellum_engine::layout::Queue;
use vellum_engine::table::Capability;
use vellum_engine::{
    Candidates, Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Seat,
    TurnStep, Zone, ZoneKey,
};

use super::{Candidate, LIBRARY_LOW, Pick, PolicyWeights, Rules};
use crate::bounded;
use crate::values::{CardInfo, CardValues};

mod combat;
mod costs;
mod cycling;
pub(super) mod entry;
mod gift;
mod limits;
mod mana;
mod mounts;
mod paid_action;
mod sacrifice;
mod special;
pub(super) mod untap;
pub(super) use special::special_choice;

/// The keep score of a land while mana is scarce.
const SCARCE_LAND: i32 = 80;

/// Decisions one turn may have made before the policy stops casting spells and activating
/// abilities, so a loop it keeps choosing (Aluren recasting a creature that returns to its hand)
/// ends with the policy passing rather than running on. A turn of a search never gets here:
/// search plays under 500 decisions a turn ([`vellum_engine::Limits::DEFAULT`]). A player's game
/// reports a stall at five times that, so a loop that the policy plays for the opponent ends
/// well before the report.
const RUNAWAY_TURN_DECISIONS: u16 = 1000;

/// One decision's view, for the rules above.
pub(crate) struct Policy<'a, L: Layout> {
    pub(crate) values: &'a CardValues,
    pub(crate) t: &'a GameTable,
    pub(crate) obs: Observation<'a, L>,
    pub(crate) me: Seat,
    /// Whether permanents are valued as the expert values them ([`crate::expert`]).
    pub(crate) expert: bool,
    pub(super) rules: Rules,
    pub(crate) weights: PolicyWeights,
    /// [`Policy::may_draw`], once asked: every option of a decision may ask it.
    pub(super) may_draw: Cell<Option<bool>>,
}

impl<L: Layout> Policy<'_, L> {
    /// The opponent harmful effects and attacks aim at when nothing better decides
    /// ([`crate::threat::leader`]): the only opponent in a game of two.
    #[inline]
    pub(crate) fn leader(&self) -> Seat {
        crate::threat::leader(self.values, self.obs, self.me)
    }

    pub(crate) fn info(&self, slot: L::Slot) -> Option<CardInfo> {
        self.obs.card(slot).map(|card| self.values.get(card))
    }

    /// What an object is worth: its card's value, plus a creature's power and a
    /// planeswalker's loyalty as they stand on the battlefield, where a land is worth at most
    /// `PolicyWeights::land_max`. An unknown card is worth 0. It is never more than
    /// [`bounded::WORTH`] either way, so callers may add to it and sum it in plain arithmetic.
    pub(crate) fn value(&self, slot: L::Slot) -> i32 {
        bounded::worth(self.unbounded_value(slot))
    }

    /// [`Self::value`] before its bound.
    fn unbounded_value(&self, slot: L::Slot) -> i32 {
        let Some(info) = self.info(slot) else {
            return 0;
        };
        let mut v = i32::from(info.value);
        let o = self.obs.object(slot);
        if o.zone() == Zone::Battlefield {
            if self.expert
                && let Some(v) = crate::expert::appraise(self, slot, v)
            {
                return v;
            }
            let d = self.obs.derived(slot);
            // A modal double-faced card played as its land face is worth a land.
            if d.types.intersects(Types::LAND) {
                v = v.min(self.weights.land_max);
            }
            if d.types.intersects(Types::CREATURE) {
                v = v.saturating_add(self.weights.power.saturating_mul(d.power.quantity().max(0)));
            }
            if d.types.intersects(Types::PLANESWALKER) {
                // The weights may be tuned to any size, so the products saturate.
                v = v.saturating_add(
                    self.weights
                        .loyalty
                        .saturating_mul(o.counters().loyalty.quantity()),
                );
            }
        }
        v
    }

    pub(crate) fn is_land(&self, slot: L::Slot) -> bool {
        self.obs.card(slot).is_some_and(|card| {
            self.t
                .def(card)
                .faces
                .iter()
                .any(|f| f.types.intersects(Types::LAND))
        })
    }

    /// What a card in hand is worth keeping: a land is worth much while lands are short and
    /// little once there are six.
    #[allow(
        clippy::disallowed_methods,
        reason = "the policy's card knowledge reads the printed front face of a card it may play"
    )]
    pub(crate) fn in_hand(&self, slot: L::Slot) -> i32 {
        // A rollout never casts a pile spell. Keep it for the prover, along
        // with the mana to cast it. Its payoff can start in the library.
        if self.rules.goals
            && self.t.win_goal(self.me).contains(Quantities::OWN_LIBRARY)
            && let Some(card) = self.obs.card(slot)
        {
            let info = self.values.get(card);
            if info.empties_own
                || (info.library_win_on_entry && self.obs.library(self.me).len() <= LIBRARY_LOW)
            {
                return self.value(slot).max(SCARCE_LAND);
            }
            if self.obs.turn().number() == 0
                && let Some(a) = self.t.def(card).front().spell_ability()
                && let Behavior::Data(e) = a.body()
                && e.changes().contains(Quantities::MANA)
            {
                return self.value(slot).max(SCARCE_LAND - 1);
            }
        }
        if !self.is_land(slot) {
            return self.value(slot);
        }
        // To the expert, a modal double-faced card with a spell in front is worth the spell
        // at least.
        let spell = self.expert
            && self
                .obs
                .card(slot)
                .is_some_and(|c| !self.t.def(c).front().types.intersects(Types::LAND));
        let mine = |zone| self.obs.zone(ZoneKey::Of(self.me, zone));
        let lands = (mine(Zone::Hand) | mine(Zone::Battlefield)).filter(|s| self.is_land(s));
        let lands = self.obs.shown().each_token(lands).count();
        let land = if lands > 5 { 5 } else { SCARCE_LAND };
        if spell {
            land.max(self.value(slot))
        } else {
            land
        }
    }

    /// How many cards the deciding player holds.
    fn hand_size(&self) -> u32 {
        let hand = self.obs.zone(ZoneKey::Of(self.me, Zone::Hand));
        self.obs.shown().unstacked(hand).count()
    }

    /// Keep a hand of two to five lands, and any hand of five cards or fewer, judging the hand
    /// left once a card per counted mulligan goes to the bottom: the least worth keeping, as
    /// the pick for the bottom ([`Purpose::PutOnBottom`]) takes them.
    pub(crate) fn keep(&self) -> bool {
        let mut kept = self.obs.zone(ZoneKey::Of(self.me, Zone::Hand));
        for _ in 0..self.obs.owed_to_bottom(self.me) {
            // Of the least wanted alike, the first in candidate order goes: the policy's pick.
            match kept.min(|slot| (self.in_hand(slot), slot)) {
                Some((_, least)) => kept.remove(least),
                None => break,
            }
        }
        let state = self.obs.shown();
        let lands = state
            .unstacked(kept.filter(|slot| self.is_land(slot)))
            .count();
        state.unstacked(kept).count() <= 5 || (2..=5).contains(&lands)
    }

    /// Whether `o` is a cast or activation whose least Phyrexian life payment would leave
    /// this seat at five life or less.
    #[cold]
    #[inline(never)]
    pub(super) fn phyrexian_too_costly(&self, o: Opt<L>) -> bool {
        if !matches!(o, Opt::Cast { .. } | Opt::Activate { .. }) {
            return false;
        }
        let least = vellum_engine::phyrexian_least_life(self.obs.shown(), self.t, self.me, o);
        least > 0 && self.obs.player(self.me).life().quantity_i64() - i64::from(least) <= 5
    }

    /// The score of a priority action or a cast offer; 0 is passing.
    pub(crate) fn action(&self, o: Opt<L>) -> i32 {
        self.action_with::<false>(o)
    }

    fn action_with<const RESTRICTED: bool>(&self, o: Opt<L>) -> i32 {
        if self.rules.hold && self.held(o) {
            return 0;
        }
        if self.obs.shown().budgets().decisions >= RUNAWAY_TURN_DECISIONS
            && matches!(o, Opt::Cast { .. } | Opt::Activate { .. })
        {
            return 0;
        }
        match o {
            Opt::PlayLand(slot) | Opt::PlayLandFace { slot, .. } => 1000 - self.value(slot),
            Opt::Cast { slot, how } => self.cast(slot, how.face(), how.costs()),
            Opt::Activate { slot, ability } => match ability {
                ObjectAbility::Own(i) => self.activate::<RESTRICTED>(slot, i.get()),
                ObjectAbility::Granted(_) | ObjectAbility::Merged(..) | ObjectAbility::Lent(..) => {
                    0
                }
                // Worth what [`Self::activate`] says of an ability printed on a graveyard card or
                // of a printed ninjutsu.
                ObjectAbility::CardGrant(_) => 15,
            },
            // A locked half does for its cost what casting it would have done.
            Opt::Unlock { slot, door } => self.cast(slot, door.face(), Castings::NONE),
            // Worth what plotting a card from a hand is ([`Self::activate`]).
            Opt::PlotTop(_) => 3,
            Opt::CancelDelayed(at) => self.paid_for(at),
            _ => 0,
        }
    }

    /// Save a one-shot library win until the library is low. A checked plan
    /// can still use the trigger earlier when it leads to a win.
    pub(crate) fn saves_library_win(&self, info: CardInfo, face: FaceIx) -> bool {
        self.rules.goals
            && face == FaceIx::FRONT
            && info.library_win_on_entry
            && self.obs.library(self.me).len() > LIBRARY_LOW
    }

    /// Save instant-speed plays for the opponent's end step, except in windows
    /// where the opportunity could go away or drawing can inform this turn.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face an option casts, or the face up of a permanent"
    )]
    fn held(&self, o: Opt<L>) -> bool {
        let (Opt::Cast { slot, .. } | Opt::Activate { slot, .. }) = o else {
            return false;
        };
        let turn = self.obs.turn();
        let ours = turn.active() == self.me;
        let step = turn.step();
        if step == TurnStep::End && (!ours || self.hand_size() > 7) {
            return false;
        }
        let top = self.obs.stack().last();
        let main = ours
            && top.is_none()
            && matches!(step, TurnStep::PrecombatMain | TurnStep::PostcombatMain);
        let Some(card) = self.obs.card(slot) else {
            return false;
        };
        let face = match o {
            Opt::Cast { how, .. } => how.face(),
            _ => self.obs.object(slot).face(),
        };
        let f = self.t.def(card).face(face);
        if matches!(o, Opt::Cast { .. })
            && self.values.get(card).ends_turn != 0
            && self.before_attacking()
        {
            return true;
        }
        let (ability, permanent_spell) = match o {
            Opt::Cast { how, .. } => {
                let costs = how.costs();
                if main
                    && !f.types.intersects(Types::INSTANT)
                    && !f.keywords.intersects(Keywords::FLASH)
                {
                    return false;
                }
                (f.spell_ability_with(costs), !f.is_instant_or_sorcery())
            }
            Opt::Activate {
                ability: ObjectAbility::Own(i),
                ..
            } => {
                let a = &f.abilities[i.index()];
                if main && a.cost().is_loyalty() {
                    return false;
                }
                (Some(a), false)
            }
            // The policy already scores granted abilities as a pass.
            _ => return false,
        };

        if main {
            return !(face == FaceIx::FRONT
                && ability.is_some_and(|a| self.values.get(card).draws(index_of(f, a))));
        }

        let costs = match o {
            Opt::Cast { how, .. } => how.costs(),
            _ => Castings::NONE,
        };
        let target = ability.and_then(|a| self.cast_target(a, f, costs));
        let enters_target = if permanent_spell {
            targeted_enters(f).next().and_then(|a| a.targets().first())
        } else {
            None
        };
        let response_target = if permanent_spell {
            enters_target
        } else {
            target
        };
        if top.is_some_and(|e| e.controller() != self.me && e.spell().is_some())
            && response_target.is_some_and(|spec| spec.kind.spells())
        {
            return false;
        }
        if ours {
            let combat = matches!(
                step,
                TurnStep::BeginningOfCombat
                    | TurnStep::DeclareAttackers
                    | TurnStep::DeclareBlockers
                    | TurnStep::FirstStrikeDamage
                    | TurnStep::CombatDamage
                    | TurnStep::EndOfCombat
            );
            // A throw is removal that chooses no target.
            let throws = ability.is_some_and(|a| self.values.get(card).throws(index_of(f, a)));
            !(combat && (target.is_some() || enters_target.is_some() || throws))
        } else {
            !self
                .obs
                .battlefield()
                .iter()
                .any(|&slot| self.obs.is_attacking(slot) && self.creature(slot))
        }
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face an option casts, or the face up of a permanent"
    )]
    pub(crate) fn cast(&self, slot: L::Slot, face: FaceIx, costs: Castings) -> i32 {
        let Some(card) = self.obs.card(slot) else {
            return 0;
        };
        let info = self.values.get(card);
        let f = self.t.def(card).face(face);
        if self.rules.never_casts(info)
            || self.saves_library_win(info, face)
            || (info.costs_everything && !self.wins_with(f))
            || (info.wheel && self.hand_size() > 3)
            || (info.one_shot_mana != 0 && self.wastes_cast_mana(slot, face, info, f, costs))
        {
            return 0;
        }
        let drains = info.draws != 0
            && f.abilities
                .iter()
                .enumerate()
                .any(|(i, a)| a.kind() == AbilityKind::Triggered && info.draws(i as u8));
        if face == FaceIx::FRONT && drains && !self.may_draw() {
            return 0;
        }
        let mut v = i32::from(info.value);
        let mut evoked = false;
        for option in costs.paid(f, self.t.keyed_grants()) {
            v += match option {
                // Escape and flashback: a card back from the graveyard, for its cost. Buyback: the
                // card back in hand. Mutate: a cheaper creature, and its mutate trigger. Awaken:
                // everything the spell does, and a land creature besides.
                CastingOption::Kicker { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Offspring(_)
                | CastingOption::StickerKicker(_)
                | CastingOption::Additional { .. }
                | CastingOption::Replicate { .. }
                | CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Buyback(_)
                | CastingOption::BuybackParts { .. }
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::Mutate { .. } => 10,
                // Jump-start and beam me up: a card back from the graveyard, for a discard or a
                // creature returned to hand.
                CastingOption::Keyed { keyword, .. } if keyword.exiles_on_leave() => 10,
                // Harmonize: a card back from the graveyard, for a creature tapped.
                CastingOption::Reduced { keyword, .. } if keyword.exiles_on_leave() => 10,
                // Miracle: the same spell, cheaper, as its card is drawn.
                CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
                | CastingOption::Fuse
                | CastingOption::Prototype { .. }
                | CastingOption::Miracle(_)
                // Not offered until each mechanism is built, and unvalued until then.
                | CastingOption::Madness(_) | CastingOption::MadnessPaying { .. }
                | CastingOption::Foretell(_)
                | CastingOption::Blitz { .. }
                | CastingOption::Reduced { .. }
                | CastingOption::Bestow { .. }
                | CastingOption::Disturb(_)
                | CastingOption::MoreThanMeetsTheEye(_)
                | CastingOption::FromExile
                | CastingOption::Retrace
                | CastingOption::ReducingSacrifice { .. } | CastingOption::OptionalSacrificeMany { .. } | CastingOption::ReducingExileFromHand { .. } | CastingOption::ReducingExileFromGraveyard { .. } | CastingOption::ReducingTap { .. } | CastingOption::Assist | CastingOption::RemoveCountersForReduction { .. }
                | CastingOption::Bargain
                | CastingOption::Casualty(_) | CastingOption::CasualtyX { .. } | CastingOption::Evidence(_) | CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_)
                | CastingOption::AdditionalForFlash { .. } | CastingOption::FlashUntilCleanup
                | CastingOption::Conspire
                | CastingOption::Entwine { .. }
                | CastingOption::Multikicker(_)
                | CastingOption::Repeated(_)
                | CastingOption::Squad(_)
                | CastingOption::SquadCost(_)
                // Spectacle, surge, web-slinging, sneak and freerunning: the same spell for
                // another cost.
                | CastingOption::Keyed { .. }
                | CastingOption::KeyedParts { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Aftermath => 0,
                // Dash trades a lasting blocker for an immediate attacker and keeps the card.
                CastingOption::Impending { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Dash(_)
                | CastingOption::Warp { .. } => -10,
                // Evoke trades the permanent for its enters ability
                // ([CR 702.74a](https://yawgatog.com/resources/magic-rules/#R70274a)):
                // "When this permanent enters, if its evoke cost was paid, its controller
                // sacrifices it."
                CastingOption::Evoke { .. } => {
                    evoked = true;
                    -30
                }
                CastingOption::Gift => self.gift_worth(f),
                // What it costs besides mana, as Force of Will's card from hand and life.
                CastingOption::Alternative { cost, parts, .. }
                | CastingOption::AlternativeAsInstant { cost, parts, .. } => {
                    let life_cost: i64 = parts
                        .iter()
                        .filter_map(|part| match part {
                            CostPart::Life(amount) => Some(i64::from(*amount)),
                            _ => None,
                        })
                        .sum();
                    if life_cost > 0 && self.obs.player(self.me).life().quantity_i64() - life_cost <= 5 {
                        return 0;
                    }
                    if cost.is_zero() && parts.is_empty() {
                        10
                    } else {
                        -20
                    }
                }
            };
        }
        // Overloaded, a spell hits each permanent its first target's filter accepts
        // ([CR 702.96a](https://yawgatog.com/resources/magic-rules/#R70296a)): "change its
        // text by replacing all instances of the word 'target' with the word 'each.'"
        let overloaded = costs
            .listed(f)
            .any(|o| o.kind() == Some(vellum_engine::card::CastingKind::Overload));
        if overloaded
            && let Some(spec) = (f.spell_ability()).and_then(|a| self.cast_target(a, f, costs))
            && self.sweep(spec) < self.weights.removal_min
        {
            return 0;
        }
        match f.spell_ability_with(costs) {
            Some(a) if face == FaceIx::FRONT && info.draws(index_of(f, a)) && !self.may_draw() => 0,
            Some(a)
                if info.throws != 0
                    && face == FaceIx::FRONT
                    && info.throws(index_of(f, a))
                    && !self.worth_throwing(slot, a) =>
            {
                0
            }
            Some(a) => {
                let i = index_of(f, a);
                let spec = self.cast_target(a, f, costs);
                self.worth_targeting(spec, info.friendly(i), info.bounces(i), v, false)
            }
            None => self.enters_worth(f, info, v, self.rules.waste && evoked),
        }
    }

    /// `v` for a permanent spell, or 0 for a noncreature one whose targeted enters trigger
    /// would find nothing worth it: Portable Hole cast onto a board with no nonland permanent of
    /// mana value 2 or less exiles nothing, for the trigger is removed from the stack
    /// ([CR 603.3d](https://yawgatog.com/resources/magic-rules/#R6033d)): "If a choice is required when the
    /// triggered ability goes on the stack but no legal choices can be made for it, ... the
    /// ability is simply removed from the stack." A creature keeps its body unless
    /// the waste rule is pricing an evoke, which must have a worthwhile target.
    fn enters_worth(&self, f: &Face, info: CardInfo, v: i32, require_target: bool) -> i32 {
        if f.types.intersects(Types::CREATURE) && !require_target {
            return v;
        }
        let mut enters = targeted_enters(f).peekable();
        if require_target && enters.peek().is_none() {
            return 0;
        }
        enters.fold(v, |v, a| {
            let i = index_of(f, a);
            let spec = a.targets().first();
            self.worth_targeting(spec, info.friendly(i), info.bounces(i), v, require_target)
        })
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "reads an ability by its place on the face up of its permanent"
    )]
    fn activate<const RESTRICTED: bool>(&self, slot: L::Slot, i: u8) -> i32 {
        let Some(card) = self.obs.card(slot) else {
            return 0;
        };
        let info = self.values.get(card);
        let o = self.obs.object(slot);
        if info.never(i)
            || (o.face() == FaceIx::FRONT
                && ((info.draws(i) && !self.may_draw())
                    || (info.one_shot_mana(i) && self.wastes_activate_mana(slot, card, i))))
        {
            return 0;
        }
        if o.face() == FaceIx::FRONT && info.empties(i) {
            return i32::from(self.obs.library(self.me).len() <= 7) * 1000;
        }
        if o.face() == FaceIx::FRONT
            && info.scored_apart(i)
            && let Some(worth) = self.apart_worth(slot, info, i)
        {
            return worth;
        }
        let a = &self.t.def(card).face(o.face()).abilities[usize::from(i)];
        if RESTRICTED && let Some(worth) = self.limited_worth(slot, a) {
            return worth;
        }
        if a.taps_for_keyword()
            && let Some(worth) = self.mount_worth(slot, a)
        {
            return worth;
        }
        // An Equipment that is already attached stays where it is: with two creatures to
        // move it between, as Lightning Greaves (whose shroud makes its host an illegal target)
        // does, equipping again and again passes priority to nobody and never ends the turn.
        if matches!(
            a.body(),
            Behavior::Data(
                Effect::Attach {
                    objects: Objects::This,
                    ..
                } | Effect::EquipPlaneswalker(_)
            )
        ) && o.attached_to().is_some()
        {
            return 0;
        }
        let cost = a.cost();
        // Untapping an untapped source does nothing, and where the source's own {T} mana can pay
        // for it, as Basalt Monolith's {3} can, it could be activated again and again: a loop of
        // optional actions, which no rule ends (see CR 104.4b). The engine still offers it.
        if cost.parts().is_empty()
            && !o.is_tapped()
            && matches!(a.body(), Behavior::Data(Effect::Untap(Objects::This)))
        {
            return 0;
        }
        if let Some(worth) = Self::milling_cost_worth(a) {
            return worth;
        }
        // `Cost::does` answers only for a cost that sacrifices the source itself.
        if cost.parts().iter().any(|part| {
            matches!(
                part,
                CostPart::Chosen(vellum_engine::card::CostAction::Sacrifice, _)
            )
        }) && let Some(worth) = self.land_sacrifice_worth(a)
        {
            return worth;
        }
        if cost.parts().contains(&CostPart::SACRIFICE)
            && let Some(worth) = self.exile_play_worth(slot, a)
        {
            return worth;
        }
        if RESTRICTED && super::targets::return_cost_untap(a) {
            return self.untap_worth(slot, i, a);
        }
        if a.is_cycling()
            && let Some(worth) = self.x_cycling_worth(self.t.def(card).face(o.face()), a)
        {
            return worth;
        }
        if self.lacks_mana_for_x(a) || cost.life_for().is_some() && self.life_too_dear(slot, a) {
            return 0;
        }
        // The same of a cost that removes X, any number or all of its permanent's counters, while
        // it has none: "Remove all +1/+1 counters from [this]" could be paid without end.
        if let Some((kind, _)) = a.cost().removes_counted()
            && self.obs.shown().counters_of(slot, kind).quantity() == 0
        {
            return 0;
        }
        let v = match a.cost().loyalty_change() {
            Some(l) if l >= 0 => 20,
            Some(l) if l <= -8 => 200,
            Some(l) => 20 + 5 * i32::from(-l),
            // Plotting or foretelling a card trades a card in hand for a later cast, as
            // cycling trades it for another card: scored as low, below casting anything.
            // Throwing a card away for nothing is no better than passing.
            None if a.is_discard_as_special_action() => 0,
            None if a.is_special_action() => 3,
            // "−X" takes what its X says, up to every loyalty counter.
            None if a.is_loyalty() => 25,
            None if cost.does(vellum_engine::card::CostAction::Discard) => {
                if cost.parts().len() > 1 && a.is_cycling() && !self.can_spare_cycling_cost(a) {
                    return 0;
                }
                3
            }
            None => 15,
        };
        let spec = a.targets().first();
        self.worth_targeting(spec, info.friendly(i), info.bounces(i), v, false)
    }

    /// Value the public card a self-sacrificing ability would let us play, less the
    /// battlefield value we give up. An empty selection makes the activation worthless.
    fn exile_play_worth(&self, source: L::Slot, ability: &Ability) -> Option<i32> {
        let Behavior::Data(Effect::Sequence(
            [
                Effect::Choose {
                    player: Players::You,
                    among:
                        Objects::All {
                            zone: Zone::Exile,
                            filter:
                                Filter::All(
                                    [
                                        Filter::Owned(Players::EachOpponent),
                                        Filter::WithCounter(Some(kind)),
                                    ],
                                ),
                        },
                    ..
                },
                Effect::PermitCast {
                    player: Players::You,
                    cards: Objects::Those,
                    ..
                },
            ],
        )) = ability.body()
        else {
            return None;
        };
        let best = self
            .obs
            .zone_owners(Zone::Exile)
            .in_seat_order()
            .filter(|&seat| seat != self.me)
            .filter_map(|seat| {
                self.obs
                    .zone(ZoneKey::Of(seat, Zone::Exile))
                    .filter(|slot| {
                        self.obs.card(slot).is_some()
                            && !vellum_engine::Number::is_zero(
                                self.obs.shown().counters_of(slot, *kind),
                            )
                    })
                    .max(|slot| self.value(slot))
            })
            .max()
            .unwrap_or(0);
        Some((best - self.value(source)).max(0))
    }

    /// How many untapped permanents of ours have a mana ability on their face up: about the
    /// most mana we could pay now.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads an ability by its place on the face up of its permanent"
    )]
    pub(super) fn untapped_mana_sources(&self, who: Seat) -> usize {
        self.obs
            .battlefield()
            .iter()
            .filter(|&&slot| {
                let o = self.obs.object(slot);
                self.obs.controller(slot) == who
                    && !o.is_tapped()
                    && !o.face().is_face_down()
                    && self.obs.card(slot).is_some_and(|card| {
                        self.t
                            .def(card)
                            .face(o.face())
                            .abilities
                            .iter()
                            .any(|a| a.kind() == AbilityKind::Mana)
                    })
            })
            .map(|&slot| usize::try_from(self.obs.shown().multiplicity(slot)).unwrap_or(usize::MAX))
            .fold(0usize, usize::saturating_add)
    }

    /// Whether drawing by choice is safe: our library holds more than [`LIBRARY_LOW`] cards
    /// (twice that in the shared-deck format, where the opponent's draws take from it too and
    /// it runs out twice as fast), we hold a wheel to refill it, or a permanent of ours wins us the game instead of the
    /// draw from an empty library that would lose it
    /// ([CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b)): "If a player
    /// attempted to draw a card from a library with no cards in it since the last time
    /// state-based actions were checked, that player loses the game."
    pub(crate) fn may_draw(&self) -> bool {
        if let Some(may) = self.may_draw.get() {
            return may;
        }
        let may = self.find_may_draw();
        self.may_draw.set(Some(may));
        may
    }

    fn find_may_draw(&self) -> bool {
        let low = if self.obs.shares_zones() {
            2 * LIBRARY_LOW
        } else {
            LIBRARY_LOW
        };
        self.obs.library(self.me).len() > low
            || self
                .obs
                .zone(ZoneKey::Of(self.me, Zone::Hand))
                .any(|s| self.info(s).is_some_and(|info| info.wheel))
            || self.wins_from_empty(self.me)
    }

    /// Whether `who` controls a permanent that wins them the game instead of the draw from an
    /// empty library, as Jace, Wielder of Mysteries: "If you would draw a card while your
    /// library has no cards in it, you win the game instead."
    #[allow(
        clippy::disallowed_methods,
        reason = "reads an ability by its place on the face up of its permanent"
    )]
    pub(crate) fn wins_from_empty(&self, who: Seat) -> bool {
        self.obs.battlefield().iter().any(|&slot| {
            self.obs.controller(slot) == who
                && self.obs.card(slot).is_some_and(|card| {
                    self.values.get(card).wins_instead
                        && self
                            .t
                            .def(card)
                            .face(self.obs.object(slot).face())
                            .abilities
                            .iter()
                            .any(vellum_engine::wins_instead_of_drawing)
                })
        })
    }

    pub(crate) fn creature(&self, slot: L::Slot) -> bool {
        self.obs.derived(slot).types.intersects(Types::CREATURE)
    }

    pub(crate) fn best_block(&self, blocker: L::Slot) -> Option<i32> {
        self.obs
            .battlefield()
            .iter()
            .filter_map(|&a| self.block(blocker, a))
            .max()
    }

    /// The score of assigning `amount` combat damage to `recipient` in an exact division:
    /// when `me` controls `recipient` (dividing opposing damage because of banding), absorb
    /// as much non-lethal damage as possible and avoid killing valuable creatures; when the
    /// opponent controls `recipient`, prefer exact lethal over overkill or partial damage.
    pub(super) fn damage_share(&self, recipient: Option<L::Slot>, amount: u8) -> i32 {
        let Some(slot) = recipient else {
            return i32::from(amount);
        };
        let lethal = self.left_to_kill(slot).max(0);
        let dealt = i64::from(amount);
        if self.obs.controller(slot) == self.me {
            if dealt < lethal {
                100 + i32::from(amount)
            } else {
                -self.value(slot) + i32::from(amount)
            }
        } else if lethal > 0 && dealt == lethal {
            200 + self.value(slot)
        } else if lethal > 0 && dealt > lethal {
            100 + self.value(slot) - bounded::quantity(dealt - lethal)
        } else if amount == 0 {
            50
        } else {
            i32::from(amount)
        }
    }
}

fn targeted_enters(face: &Face) -> impl Iterator<Item = &'static Ability> {
    face.abilities.iter().filter(|a| {
        a.kind() == AbilityKind::Triggered
            && a.trigger().is_some_and(|t| t.is_this(TriggerEvent::Enters))
            && !a.targets().is_empty()
    })
}

/// Whose objects a filter requires, if it says.
pub(crate) fn whose(f: &Filter) -> Option<&'static Players> {
    match f {
        Filter::Whose(players) => Some(players),
        Filter::All(fs) => fs.iter().find_map(whose),
        _ => None,
    }
}

/// The index of one of a face's abilities.
pub(crate) fn index_of(face: &Face, a: &Ability) -> u8 {
    face.abilities
        .iter()
        .position(|b| std::ptr::eq(a, b))
        .map_or(u8::MAX, |i| i as u8)
}
