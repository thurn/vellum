//! "You may cast a creature spell from that player's graveyard this turn, and you may spend mana
//! as though it were mana of any color to cast that spell."
//! ([`vellum_card::Governed::CastOnceFromGraveyardOf`]). Each effect that says it keeps the seat
//! of the player whose graveyard it is, so it covers whatever cards are there when a spell is
//! about to be cast, and each cast ends one effect about the graveyard its card came from.
//!
//! Implements: none. Finds which graveyard a permission for one spell is about.

use vellum_card::{Face, Governed};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, RuleId, RuleKind, Rules, State, Zone};
use crate::table::GameTable;

fn is_theirs(t: &GameTable, id: RuleId) -> bool {
    matches!(t.rule(id).what, Governed::CastOnceFromGraveyardOf { .. })
}

/// Whether the rule change `id`, which lets `player` cast from a graveyard, reaches the graveyard
/// the card in `slot` is in. Any other permission than this module's reaches it (see [CR 601.3]):
/// "A player can begin to cast a spell only if a rule or effect allows that player to cast it".
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
pub(super) fn reaches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
    slot: L::Slot,
) -> bool {
    !is_theirs(t, id)
        || s.object(slot).zone() == Zone::Graveyard
            && s.started_rules_each(player, Rules::NONE.with(id))
                .any(|(_, by)| {
                    s.players()
                        .in_seat_order()
                        .any(|seat| u32::from(seat.get()) + 1 == by && s.holds(seat, slot))
                })
}

/// Whether the permission `player` would cast the card in `slot` under, as `face`, is one of this
/// module's, so that mana of any color may be spent on that spell (see [CR 609.4b]): "this affects
/// only how the player may pay a cost." The spell notes it as it begins to be cast.
///
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
#[inline]
pub(in crate::casting) fn any_color<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &dyn Fn() -> &'a Face,
) -> bool {
    // Asked first, so a game without such a card looks up no permission.
    (s.started_rules_for(player))
        .common(t.rules_of(RuleKind::CastFromGraveyard))
        .iter()
        .any(|id| is_theirs(t, id))
        && s.object(slot).zone() == Zone::Graveyard
        && super::relied_on(s, t, player, slot, face(), 0).is_some_and(|(id, _)| is_theirs(t, id))
}

/// Ends one effect of the rule change `rule`, under which `player` has cast `object`, as the
/// spell becomes cast (see [CR 601.3]): "A player can begin to cast a spell only if a rule or
/// effect allows that player to cast it". For this module's, one about its owner's graveyard; a
/// card of a shared graveyard has no one owner, so any such effect is about it.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
pub(super) fn use_up<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    rule: RuleId,
    object: ObjectRef<L>,
) {
    let owner = (is_theirs(t, rule) && !s.shares_zones())
        .then(|| s.object(object.slot).owner())
        .flatten();
    match owner {
        Some(owner) => s.use_up_rule_by(player, rule, u32::from(owner.get()) + 1),
        None => s.use_up_rule(player, rule),
    };
}
