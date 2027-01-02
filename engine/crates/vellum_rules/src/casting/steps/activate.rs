//! Activating an ability (CR 602.2a): it is put on the stack and the casting machine starts.
//!
//! Implements: none. Starts the casting machine for an activated ability.

use crate::card::ObjectAbility;
use crate::continuous::rule_change;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::Sink;
use crate::state::{
    AbilityController, AbilityRef, AttackTarget, CastKind, CastStep, Casting, ObjectRef,
    StackEntry, StackItem, State, Tracker, Zone,
};
use crate::table::{Capability, GameTable};
use vellum_kernel::memos::ObjectMarks;

use super::super::added_part::Owed;
use super::super::chosen_opponent;
use super::super::cost_choice;
use super::super::costs::lock_activation_changes;
use super::super::legal;
use super::super::own_mana_cost;
use super::super::parts;
use super::super::phyrexian;
use super::super::targets::random;
use super::super::timing::activated;
use super::{advance, top};

/// Records that `player` activated a loyalty ability of the permanent in `slot` and refreshes
/// derived characteristics if the tally update dirtied them.
fn note_loyalty_activation<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    if let Some(permanent) = s.permanent_at(slot) {
        // Only an effect or the permanent's own ability lets another be activated.
        if s.tracked(Tracker::LoyaltyActivated, slot) {
            rule_change::loyalty_begun_again(s, t, slot, player)?;
        }
        s.track(t, Tracker::LoyaltyActivated, permanent);
        rule_change::count_loyalty(s, t, slot, player)?;
        crate::continuous::layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Begins activating an ability: puts it on the stack and starts the machine.
///
/// [CR 602.2a](https://yawgatog.com/resources/magic-rules/#R6022a): "If an activated ability
/// is being activated from a hidden zone, the card that has that ability is revealed".
/// "That ability is created
/// on the stack as an object that's not a card. It becomes the topmost object on the stack.
/// ... Its controller is the player who activated the ability."
#[allow(
    clippy::disallowed_methods,
    reason = "reads an activated ability by its place on the face `activated` names"
)]
pub(crate) fn begin_activate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    mut slot: L::Slot,
    ability: ObjectAbility,
) -> Result<(), Full> {
    random::keep_before(s, t, Opt::Activate { slot, ability })?;
    if t.can(Capability::ActivatesOnStack) {
        // Of several identical copies of a spell, the ability is of one.
        slot = crate::objects::copy::peel_spell_copy(s, t, sink, slot)?;
    }
    let (source, index) = activated(s, t, slot, ability).expect("an ability offered");
    let a = source.face(t).ability(index);
    let (card, face) = source.record(t);
    let limit = s.activation_limit(t, ability, a);
    if limit != crate::card::Limit::None && t.can(Capability::AbilityUsedThisTurn) {
        s.mark_limited_use(t, slot, limit, ability)?;
        if a.limit() == crate::card::Limit::Exhaust {
            rule_change::exhaust_begun(s, t, player)?;
        }
    }
    if t.can(Capability::CountsResolutions)
        && let Some(most) = a.counts_activations()
        && s.permanent_at(slot).is_some()
    {
        s.note_activation(slot, card, index.number(), most)?;
    }
    if a.is_loyalty() {
        note_loyalty_activation(s, t, sink, slot, player)?;
    }
    if t.can(Capability::ReadsActivated) && !a.is_special_action() && s.permanent_at(slot).is_some()
    {
        s.mark(slot, ObjectMarks::ACTIVATED_THIS_TURN)?;
    }
    if !a.is_special_action() {
        rule_change::graveyard_ability_begun(s, t, slot, player)?;
    }
    // A special action is no activated ability, and foretell exiles its card unseen.
    if s.object(slot).zone() == Zone::Hand && !a.is_special_action() {
        parts::reveal_activation_source(s, sink, player, slot);
    }
    // Of a cycling or power-up ability with {X} in its cost, or of one of those or an equip ability
    // with a cost a player may prefer to {0}, the player says later whether they pay {0}.
    let pays_nothing = rule_change::pays_nothing(s, t, player, slot, a)
        && !cost_choice::says_whether_free(s, t, player, a);
    let lent_spending = s.lent_spending(t, ability);
    rule_change::equip_begun(s, t, player, a)?;
    if !a.is_special_action() {
        crate::continuous::ability_cost::artifact_ability_begun(s, t, player, slot)?;
    }
    crate::continuous::layers::refresh(s, t, sink)?;
    let words = s.ability_words(t, slot, ability);
    let captured = s.capture_ability_words(words)?;
    s.put_on_stack_with_words(
        sink,
        StackEntry::new(StackItem::Activated {
            of: AbilityRef {
                source: Some(s.object_ref(slot)),
                card,
                face,
                ability: index,
                controller: controller(s, t, slot, a, player),
            },
            modes: vellum_card::ModePicks::default(),
            paid: granter(s, t, slot, ability, a).or_else(|| own_mana_cost::named(s, t, slot, a)),
        }),
        Some(captured),
    )?;
    if t.can(Capability::CountsResolutions) && a.counts_resolutions() {
        s.carry_resolutions();
    }
    let mana = own_mana_cost::of(s, t, player, Some(s.object_ref(slot)), a);
    let asks_opponent = !pays_nothing
        && chosen_opponent::is_named_by(t, a)
        && !chosen_opponent::settled_alone(s, t, player, slot, a);
    let step = if pays_nothing {
        crate::casting::modal::first(s, t, top(s))
    } else if asks_opponent
        || (t.can(Capability::XTargets) && a.takes_x_from_cost())
        || (t.can(Capability::GivesCardAbilities) && a.cost().is_paid_card_mana_cost())
        || a.cost().unattach_from_source().is_some()
    {
        // The opponent chosen says what the generic mana is, and the object chosen says what X is, that of an {X} in the mana cost too, or which
        // attached permanent is unattached before division reads its mana value.
        CastStep::Reduced
    } else if a.cost().announces_x() || mana.x > 0 {
        // A modal ability's modes are chosen before its X (see CR 602.2b).
        crate::casting::modal::before_x(t, top(s))
    } else if t.can(Capability::Phyrexian) && phyrexian::symbols(s, t, top(s), false) > 0 {
        CastStep::Phyrexian
    } else if a.modes().is_some() {
        // A modal ability's modes are chosen before its targets (see CR 700.2a).
        crate::casting::modal::first(s, t, top(s))
    } else {
        CastStep::TargetCount
    };
    let mut c = Casting::new(player, CastKind::Activation, step);
    if pays_nothing {
        c.pay_nothing();
    }
    // "Pay 1 life for each card in your hand": the cost is locked in as the ability is activated
    // (see CR 601.2f): "Then the resulting total cost becomes “locked in.” If effects
    // would change the total cost after this time, they have no effect.""
    if !pays_nothing && let Some(life) = legal::life_for(s, t, player, slot, a)? {
        s.announce_x(L::Count::try_from_u64(life.into()).ok_or(Full::here())?);
    }
    if let Some(owed) = Owed::of(s, t, player, slot, a) {
        c.set_added_parts(owed.count());
    }
    if let Some(spending) = lent_spending {
        c.lend_spending(spending);
    }
    if t.can(Capability::AbilityCostReduction) {
        lock_activation_changes(s, t, slot, a, &mut c)?;
    }
    if matches!(c.step, CastStep::Phyrexian) {
        phyrexian::settle(s, t, &mut c)?;
    }
    advance(s, t, sink, c)
}

/// The permanent whose static ability granted `a`, the `ability` of the object in `slot`, where
/// its effect or its cost names that permanent ([`vellum_card::Objects::Granter`]). It is kept as the
/// ability is activated, since the ability is on the stack independently of what gave it
/// (see [CR 201.5a]): "the name refers only to the specific object which is that first
/// ability's source."
///
/// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
#[inline]
pub(in crate::casting) fn granter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &crate::card::Ability,
) -> Option<ObjectRef<L>> {
    if !t.can(Capability::ReadsGranter) || !a.names_granter() {
        return None;
    }
    s.granter_of(t, slot, ability)
}

/// The controller of the ability `a` that `player` activates, with the defending player of the
/// attacking permanent in `slot` where the targets of the ability are that player's: the ability
/// keeps it, as it still names that player once the permanent has left combat (see
/// [CR 508.5](https://yawgatog.com/resources/magic-rules/#R5085)).
#[inline]
fn controller<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &crate::card::Ability,
    player: Seat,
) -> AbilityController<L> {
    let controller = AbilityController::from(player);
    let asks = t.can(Capability::ReadsDefendingPlayer)
        && a.targets()
            .iter()
            .any(|spec| spec.filter.reads_defending_player());
    if !asks {
        return controller;
    }
    defender_of(s, slot).map_or(controller, |defender| controller.with_defender(defender))
}

/// The defending player of the attacking creature in `slot`, still the controller of the
/// planeswalker it attacked once that has left combat (see
/// [CR 508.5](https://yawgatog.com/resources/magic-rules/#R5085)).
pub(in crate::casting) fn defender_of<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<Seat> {
    s.defending_player(slot)
        .or_else(|| match s.object(slot).attack_target() {
            Some(AttackTarget::RemovedPlaneswalker(player)) => Some(player),
            _ => None,
        })
}
