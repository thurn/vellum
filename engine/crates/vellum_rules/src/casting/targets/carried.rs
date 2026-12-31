//! Targets limited to what the player a triggered ability carries controls or owns, or by the card
//! types of the object it triggered on.
//!
//! Implements: none. Narrows the candidates; the parent module owns the rules.

use crate::bitboard::Bitboard;
use crate::card::{TargetSpec, Types};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, ObjectRef, StackEntry, State, Zone};
use crate::table::GameTable;
use vellum_card::{CarriedChoice, TypesOfThat};

use super::restricted::types_now_or_last;

/// The members of `within` that `carried`, the player a triggered ability carries, controls,
/// or that are cards in their graveyard.
#[cold]
#[inline(never)]
pub(super) fn controlled_by_carried<L: Layout>(
    s: &State<L>,
    within: Bitboard<L::Slot>,
    carried: Option<Seat>,
) -> Bitboard<L::Slot> {
    match carried {
        // "From that player's graveyard" (see CR 404.1): the graveyard their cards go to,
        // which in the shared-deck format is the one both players share.
        Some(player) => {
            let graveyard = s.zone(vellum_kernel::state::ZoneKey::Of(player, Zone::Graveyard));
            (within & graveyard)
                | within
                    .filter(|slot| s.object(slot).on_battlefield() && s.controller(slot) == player)
        }
        None => Bitboard::EMPTY,
    }
}

/// The members of `within` attacking `carried`, the player a triggered ability carries, and not a
/// planeswalker or battle of theirs, for [`vellum_card::TargetSpec::attacking_that_player`]
/// (see CR 508.1b).
#[cold]
#[inline(never)]
pub(super) fn attacking_carried<L: Layout>(
    s: &State<L>,
    within: Bitboard<L::Slot>,
    carried: Option<Seat>,
) -> Bitboard<L::Slot> {
    let Some(player) = carried else {
        return Bitboard::EMPTY;
    };
    within.filter(|slot| {
        matches!(s.object(slot).attack_target(),
            Some(AttackTarget::Player(attacked)) if attacked == player)
    })
}

/// The members of `within` that an opponent of `carried`, the player a triggered ability carries,
/// controls: "target creature one of their opponents controls".
#[cold]
#[inline(never)]
pub(super) fn controlled_by_opponents<L: Layout>(
    s: &State<L>,
    within: Bitboard<L::Slot>,
    carried: Option<Seat>,
) -> Bitboard<L::Slot> {
    let Some(player) = carried else {
        return Bitboard::EMPTY;
    };
    let opponents = s.opponents_of(player);
    within.filter(|slot| s.object(slot).on_battlefield() && opponents.contains(s.controller(slot)))
}

/// Who chooses the targets of the triggered ability `entry`: its controller, unless its text has
/// the player it carries choose, or the controller of what it triggered on, as that object last was
/// if it has left ([`vellum_card::TargetSpec::chosen_by_carried`], see CR 608.2h). For one who has
/// left the game another player chooses (see CR 800.4g).
#[inline]
pub(super) fn target_chooser<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    specs: &[TargetSpec],
) -> Seat {
    let controller = entry.controller();
    let Some(choice) = specs.iter().find_map(|spec| spec.chosen_by_carried) else {
        return controller;
    };
    let chooser = match choice {
        CarriedChoice::OpponentsControl
        | CarriedChoice::TheyControl
        | CarriedChoice::CarriedPlayer
        | CarriedChoice::OpponentsControllingMore(_)
        | CarriedChoice::OpponentsWithMore(_)
        | CarriedChoice::OpponentsWithFewer(_) => entry.info().map(|info| info.player()),
        CarriedChoice::AttackingPlayer => Some(s.turn().active()),
        CarriedChoice::ItsController => {
            (entry.info().and_then(|info| info.object)).and_then(|object| {
                if s.permanent(object).is_some() {
                    Some(s.controller(object.slot))
                } else {
                    s.last_known(object).map(|row| row.derived.controller)
                }
            })
        }
    };
    match chooser {
        Some(player) if s.players().contains(player) => player,
        Some(player) => crate::game::leave::chooser(s, controller, player),
        None => controller,
    }
}

/// The members of `within` whose card types `spec` admits beside those of `that`, what the ability
/// triggered on ([`TargetSpec::types_of_that`]), none where nothing says what it was.
#[cold]
#[inline(never)]
pub(super) fn by_types_of_that<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    within: Bitboard<L::Slot>,
    that: Option<ObjectRef<L>>,
    spec: &TargetSpec,
) -> Bitboard<L::Slot> {
    let types = that.and_then(|that| {
        types_now_or_last(s, t, that).or_else(|| s.departed_spell(that).map(|row| row.types))
    });
    let types = match (types, spec.types_of_that) {
        (Some(types), TypesOfThat::OtherOf(pair)) => pair.minus(types),
        (types, _) => types.unwrap_or(Types::NONE),
    };
    within.filter(|slot| s.types(t, slot).intersects(types))
}
