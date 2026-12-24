//! When a player may cast a spell or activate an ability: sorcery and instant speed
//! (CR 307.1, see CR 117.1a), and which ability of a permanent is activated.
//!
//! Implements: CR 307.1

use crate::card::{Face, FaceAbility, Keywords, ObjectAbility, Types};
use crate::continuous::rule_change;
use crate::definition::Definition;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State, TurnStep, Zone};
use crate::table::{Capability, GameTable};

/// The card, face and ability a stack entry records for activating ability `ability` of the
/// permanent in `slot`: one of its own, one granted to it, which is printed on the
/// granting face (§9), or one of a card under it, if it is a merged permanent,
/// printed on that card's face (see [CR 702.140e]): "A mutated permanent has all abilities of
/// each card and token that represents it."
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
pub(super) fn activated<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Option<(Definition<L>, FaceAbility)> {
    match ability {
        ObjectAbility::Own(i) => Some((s.definition(slot), FaceAbility::Own(i))),
        ObjectAbility::Granted(k) => {
            if s.object(slot).zone() != Zone::Battlefield {
                return None;
            }
            let grant = s.granted_ability(slot, k)?;
            let (face, index) = grant.printed(t);
            let granter = Definition::of_face(grant.card, face);
            Some((granter, FaceAbility::Grant(index)))
        }
        ObjectAbility::Merged(..) => merged(s, t, slot, ability),
        ObjectAbility::Lent(..) => lent(s, t, slot, ability),
    }
}

/// [`activated`] for an ability of a card under a merged permanent. Out of line: only a game
/// with a card that merges offers one.
#[cold]
#[inline(never)]
fn merged<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Option<(Definition<L>, FaceAbility)> {
    let (card, face, index, ability) = s.merged_ability(t, slot, ability)?;
    crate::objects::designation::available(s, t, slot, ability)
        .then_some((Definition::of_face(card, face), FaceAbility::Own(index)))
}

/// [`activated`] for an ability lent from another card ([`ObjectAbility::Lent`]). Out of line:
/// only a game with a lending card offers one.
#[cold]
#[inline(never)]
fn lent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Option<(Definition<L>, FaceAbility)> {
    let (card, face, index, ability) = s.lent_ability(t, slot, ability)?;
    crate::objects::designation::available(s, t, slot, ability)
        .then_some((Definition::of_face(card, face), FaceAbility::Own(index)))
}

/// Whether `player` may cast a sorcery now
/// ([CR 307.1](https://yawgatog.com/resources/magic-rules/#R3071)): "A player who has
/// priority may cast a sorcery card from their hand during a main phase of their turn when the
/// stack is empty."
pub(crate) fn sorcery_timing<L: Layout>(s: &State<L>, player: Seat) -> bool {
    player == s.turn().active()
        && matches!(
            s.turn().step(),
            TurnStep::PrecombatMain | TurnStep::PostcombatMain
        )
        && s.stack().is_empty()
}

/// Whether `player` may cast this face at instant speed: an instant
/// (see [CR 117.1a](https://yawgatog.com/resources/magic-rules/#R1171a)), a face with flash
/// (see [CR 702.8a](https://yawgatog.com/resources/magic-rules/#R7028a)), or a sorcery while a
/// rule change lets them cast sorceries as though they had flash. The card in `slot` itself may
/// say when it can be cast so ([`flash_of_its_own`]).
pub(crate) fn instant_speed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    face.types.intersects(Types::INSTANT)
        || face.keywords.contains(Keywords::FLASH)
        || rule_change::cast_as_instant(s, t, player, face)
        || (t.can_either(Capability::FlashConditions, Capability::CastsExiled)
            && flash_of_its_own(s, t, slot, face, player))
}

/// Whether anything but an instant's type or a printed flash may let `player` cast a card at
/// instant speed now: what [`instant_speed`] reads beyond the face, which is the same for every
/// card, so a caller with many cards asks it once.
pub(crate) fn others_give_instant_speed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    let rules = t.rules_of(RuleKind::CastAsInstant);
    !s.rules_for(player).common(rules).is_empty()
        || t.can_either(Capability::FlashConditions, Capability::CastsExiled)
}

/// Whether the card in `slot` may be cast as `face` as though it had flash, for what the face
/// says of itself while its condition holds ("If there are three or more Lesson cards in your
/// graveyard, you may cast this spell as though it had flash."), read in whatever zone it is
/// cast from, or for the permanent that exiled the card and says so of it
/// ([`super::exiled::permission`]). Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
fn flash_of_its_own<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    face.flash_if
        .is_some_and(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
        || super::exiled::permission(s, t, player, slot).is_some_and(|p| p.flash)
}
