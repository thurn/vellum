//! The permanents that make a rule change, and the permissions to play cards in force while one of
//! them meets a condition.
//!
//! Implements: none. Reads rule changes after continuous effects have applied.

use super::{maker_of, object_rules, own_condition_holds};
use crate::definition::Definition;
use crate::filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, Rules, State};
use crate::table::GameTable;
use vellum_card::OneAtATime;
use vellum_kernel::memos::AbilityKey;

/// The rule changes of `kind`, which let players play cards from another zone, in force for
/// `player` now. One whose condition the layers don't read ([`GameTable::rule_condition`]), such
/// as "as long as [this] attacked this turn", is in force only while a permanent that makes it
/// for the player meets the condition.
pub(crate) fn permissions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kind: RuleKind,
) -> Rules {
    let in_force = s.rules_for(player).common(t.rules_of(kind));
    // A rule change whose makers have different conditions is read of each maker.
    let unconditional = |id| t.rule_condition(id).is_none() && !t.rule_conditions_differ(id);
    if in_force.iter().all(unconditional) {
        return in_force;
    }
    (in_force.iter())
        .filter(|&id| {
            unconditional(id)
                || makers(s, t, kind).any(|(_, made, controller)| {
                    made == id && filter::is_for(&t.rule(id).players, player, controller)
                })
        })
        .fold(Rules::NONE, Rules::with)
}

/// The permanents whose static ability makes a rule change of `kind`, one asked of the
/// permanents that say it, with the rule and the permanent's controller, whose condition holds
/// now. Out of line: a reader comes here only in a game with a card that says one.
#[cold]
#[inline(never)]
pub(crate) fn makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
) -> impl Iterator<Item = (L::Slot, RuleId, Seat)> {
    let of_kind = t.rules_of(kind);
    let lost = s.any_abilities_lost();
    OneAtATime(s.permanents_with_derived().flat_map(move |(maker, d)| {
        let made = object_rules(s, t, maker).common(of_kind);
        made.iter()
            .filter(move |&id| {
                (!lost || maker_of(s, t, maker, id).is_some())
                    && own_condition_holds(s, t, maker, id)
            })
            .map(move |id| (maker, id, d.controller))
    }))
}

/// Calls `visit` for each static ability in force that makes a rule change of `kind`, one asked of
/// what says it: those of the permanents ([`makers`]), each with its permanent, and then those of
/// the players' emblems, with no permanent (see [CR 114.4]): "Abilities of emblems function in the
/// command zone." The player is the permanent's controller or the emblem's holder. An emblem says
/// such a rule without a condition (`vellum_kernel::static_ability::check_emblem`).
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[cold]
#[inline(never)]
pub(crate) fn each_maker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
    visit: &mut dyn FnMut(Option<L::Slot>, RuleId, Seat),
) {
    for (maker, id, controller) in makers(s, t, kind) {
        visit(Some(maker), id, controller);
    }
    let of_kind = t.rules_of(kind);
    for holder in s.players().in_seat_order() {
        for &card in s.player(holder).emblems() {
            let made = Definition::<L>::of_card(card).rules(t).common(of_kind);
            for id in made.iter() {
                visit(None, id, holder);
            }
        }
    }
}

/// The first permanent of `player` that makes the rule change `id`, of `kind`, by an ability it has
/// not used this turn, and that ability's key: what a rule change that is offered once each turn
/// asks, since each permanent that says it offers it for itself.
#[cold]
#[inline(never)]
pub(crate) fn unused_this_turn<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
    id: RuleId,
    player: Seat,
) -> Option<(L::Slot, AbilityKey<L>)> {
    makers(s, t, kind)
        .filter(|&(_, made, controller)| made == id && controller == player)
        .find_map(|(maker, ..)| unused_ability(s, t, maker, id).map(|ability| (maker, ability)))
}

/// The key of the ability by which the permanent in `maker` makes the rule change `id`, if it has not
/// been used this turn ([`State::mark_ability_used`]).
pub(crate) fn unused_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    id: RuleId,
) -> Option<AbilityKey<L>> {
    let (ability, _) = maker_of(s, t, maker, id)?;
    // A static ability, which no effect lends.
    let key = AbilityKey::of(ability);
    (!s.ability_used_this_turn(maker, key)).then_some(key)
}

/// [`unused_ability`] for a limit that holds for each player who controls the permanent, not for
/// the permanent: the key of the use by `player`, if they have not used it this turn
/// ([`AbilityKey::used_by`]).
pub(crate) fn unused_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    id: RuleId,
    player: Seat,
) -> Option<AbilityKey<L>> {
    let (ability, _) = maker_of(s, t, maker, id)?;
    let key = AbilityKey::of(ability).used_by(player);
    (!s.ability_used_this_turn(maker, key)).then_some(key)
}

/// The first permanent that makes the rule change `id`, a permission for one cast each turn from
/// the top of a library, for `player` and whose permission is unused this turn, with the key its
/// use is kept under ([`State::mark_ability_used`]). The use ends with the turn or the object.
#[cold]
#[inline(never)]
pub(crate) fn unused_library_maker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
) -> Option<(L::Slot, AbilityKey<L>)> {
    unused_library_makers(s, t, player, id).next()
}

/// Each permanent [`unused_library_maker`] may give: what a permission asks that reads something
/// of the permanent itself, as the cards exiled with it, which may differ between two of them.
pub(crate) fn unused_library_makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
) -> impl Iterator<Item = (L::Slot, AbilityKey<L>)> {
    OneAtATime(
        library_makers(s, t, player, id)
            .filter_map(move |maker| unused_ability(s, t, maker, id).map(|key| (maker, key))),
    )
}

/// The permanents that make the rule change `id`, a permission to cast spells from the top of a
/// library, for `player`, used this turn or not.
pub(crate) fn library_makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
) -> impl Iterator<Item = L::Slot> {
    OneAtATime(
        makers(s, t, RuleKind::CastFromLibraryTop)
            .filter(move |&(_, made, controller)| {
                made == id && filter::is_for(&t.rule(id).players, player, controller)
            })
            .map(|(maker, ..)| maker),
    )
}
