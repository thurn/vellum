//! When a player may cast a spell or activate an ability: sorcery and instant speed
//! (CR 307.1, see CR 117.1a), and which ability of a permanent is activated.
//!
//! Implements: CR 307.1

use vellum_card::{Amount, Comparison, Condition};

use crate::card::{
    CastingOption, Castings, Face, FaceAbility, Keywords, Modification, ObjectAbility, Objects,
    Types,
};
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
pub(crate) fn activated<L: Layout>(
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
        ObjectAbility::CardGrant(k) => {
            let grant = s.card_grant(t, slot, k)?;
            let (face, index) = grant.printed(t);
            let granter = Definition::of_face(grant.card, face);
            Some((granter, FaceAbility::Grant(index)))
        }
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
        .then_some((Definition::of_face(card, face), index))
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
/// say when it can be cast so ([`flash_of_its_own`]), or for what cost ([`pays_for_flash`]).
pub(crate) fn instant_speed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    instant_speed_unpaid(s, t, slot, face, player)
        || (t.can(Capability::FlashConditions) && pays_for_flash(s, t, slot, face, player))
}

/// [`instant_speed`] without a cost that buys it ([`CastingOption::AdditionalForFlash`]).
#[inline]
fn instant_speed_unpaid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    face.types.intersects(Types::INSTANT)
        || face.keywords.contains(Keywords::FLASH)
        || (t.can(Capability::ReachesElsewhere)
            && s.reaches_elsewhere()
            && elsewhere_flash(s, t, slot))
        || rule_change::cast_as_instant(s, t, player, face)
        || (t.can_either(Capability::FlashConditions, Capability::CastsExiled)
            && flash_of_its_own(s, t, slot, face, player))
}

/// Whether a continuous effect reaching other zones grants flash to the card in `slot`
/// ([CR 601.3b], see CR 613.1f). Checks only keywords added beyond the card's copiable face so
/// printed flash on a front face does not leak onto another face being cast.
///
/// [CR 601.3b]: https://yawgatog.com/resources/magic-rules/#R6013b
#[cold]
#[inline(never)]
fn elsewhere_flash<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.keywords(t, slot).contains(Keywords::FLASH)
        && !s.copiable(slot).keywords(t).contains(Keywords::FLASH)
}

/// Whether `player` has what it takes to pay a cost that lets them cast the card in `slot` as
/// `face` as though it had flash ([CR 601.3c]): "If an effect allows a player to cast a spell as
/// though it had flash only if an alternative or additional cost is paid, that player may begin
/// to cast that spell as though it had flash." Out of line: only a game with a condition or a
/// cost for flash comes here.
///
/// [CR 601.3c]: https://yawgatog.com/resources/magic-rules/#R6013c
#[cold]
#[inline(never)]
fn pays_for_flash<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    (0u8..).zip(face.casting).any(|(index, option)| {
        // This permission costs nothing, so whatever way pays for the spell may use it.
        if matches!(option, CastingOption::FlashUntilCleanup) {
            return true;
        }
        let applies = if matches!(
            option,
            CastingOption::AdditionalForFlash { .. } | CastingOption::TeamworkFlash(_)
        ) {
            true
        } else if let CastingOption::AlternativeAsInstant { condition, .. } = option {
            condition.is_none_or(|c| crate::interpret::holds_for(s, t, slot, player, c))
        } else if let CastingOption::Reduced { keyword, .. } = option {
            keyword.as_instant() && super::reduced::has_candidate(s, t, player, slot, *option)
        } else {
            false
        };
        // A check that ran out of room is not a refusal: the cast is checked again in full.
        applies
            && super::parts::spell_payable(s, t, player, slot, face, Castings::only(index))
                .unwrap_or(true)
    })
}

/// Whether a cast with `costs` pays a cost for flash ([`CastingOption::AdditionalForFlash`],
/// [`CastingOption::FlashUntilCleanup`],
/// [`CastingOption::AlternativeAsInstant`] or offering) as required: an additional cost for flash
/// is paid exactly when needed, and an alternative cost that grants flash is required outside
/// sorcery timing when nothing else lets the spell be cast now, as a teamwork cost that grants it
/// is ([`CastingOption::TeamworkFlash`]). Offering may be paid at any time
/// and is required then too (see [CR 702.48a]): "If you chose to pay the additional cost, this
/// spell’s total cost is reduced by the sacrificed permanent’s mana cost, and you may cast this
/// spell any time you could cast an instant."
///
/// [CR 702.48a]: https://yawgatog.com/resources/magic-rules/#R70248a
///
/// Out of line: only a game with a
/// condition or a cost for flash comes here.
#[cold]
#[inline(never)]
pub(super) fn flash_cost_fits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    otherwise: impl FnOnce() -> bool,
) -> bool {
    let buys = |option: &CastingOption| {
        matches!(
            option,
            CastingOption::AdditionalForFlash { .. } | CastingOption::FlashUntilCleanup
        )
    };
    let alt_flash = |option: &CastingOption| {
        matches!(
            option,
            CastingOption::AlternativeAsInstant { .. } | CastingOption::TeamworkFlash(_)
        ) || matches!(option, CastingOption::Reduced { keyword, .. } if keyword.as_instant())
    };
    let has_buys = face.casting.iter().any(buys);
    let has_alt_flash = face.casting.iter().any(alt_flash);
    if !has_buys && !has_alt_flash {
        return true;
    }
    let needed = !sorcery_timing(s, player)
        && !instant_speed_unpaid(s, t, slot, face, player)
        && !otherwise();
    let paid_alt_flash = has_alt_flash && costs.listed(face).any(|option| alt_flash(&option));
    if has_buys {
        costs.listed(face).any(|option| buys(&option)) == (needed && !paid_alt_flash)
    } else {
        !needed || paid_alt_flash
    }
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
        || (t.can(Capability::ReachesElsewhere) && s.reaches_elsewhere())
}

/// Whether the card in `slot` may be cast as `face` as though it had flash, for what the face
/// says of itself while its condition holds ("If there are three or more Lesson cards in your
/// graveyard, you may cast this spell as though it had flash." or "Colossal Rattlewurm has
/// flash as long as you control a Desert.", see CR 113.6b), read in whatever zone it is cast
/// from, or for the permanent that exiled the card and says so of it
/// ([`super::exiled::permission`]), or for a permission to cast it from the top of a library that
/// says so ([`super::legal::library_as_instant`]). Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
fn flash_of_its_own<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    flash_if_holds(s, t, player, slot, face)
        || flash_of_its_abilities(s, t, slot, face, player)
        || (t.can(Capability::LibraryTop)
            && super::legal::library_as_instant(s, t, player, slot, face))
}

/// [`flash_of_its_own`] but for [`Face::flash_if`].
fn flash_of_its_abilities<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    adds_flash_to_itself(s, t, slot, face, player)
        || super::exiled::permission(s, t, player, slot).is_some_and(|p| p.flash)
}

/// Whether a static ability of `face` gives it flash now ("Colossal Rattlewurm has flash as long as
/// you control a Desert.").
fn adds_flash_to_itself<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    player: Seat,
) -> bool {
    face.abilities.iter().any(|ability| {
        let Some(layer) = ability.layer() else {
            return false;
        };
        layer.affected == Objects::This
            && layer.modifications.iter().any(|modification| {
                matches!(
                    modification,
                    Modification::AddKeywords(keywords) if keywords.contains(Keywords::FLASH)
                )
            })
            && layer
                .condition
                .as_ref()
                .is_none_or(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
    })
}

/// Whether nothing but a permission to cast it from the top of the library as though it had flash
/// ([`super::legal::library_as_instant`]) lets `player` cast the card in `slot` as `face` now, so that
/// no other permission to cast it from there does.
#[cold]
#[inline(never)]
pub(super) fn only_library_gives_flash<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    !in_time_without_a_permission(s, t, player, slot, face, 0)
        && !flash_if_holds(s, t, player, slot, face)
        && !pays_for_flash(s, t, slot, face, player)
        && super::legal::library_as_instant(s, t, player, slot, face)
}

/// Whether what the face itself says of flash ([`Face::flash_if`]) holds, or may by its target.
fn flash_if_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    // The target is chosen later, among those that give it flash ([`needs_flash_target`]).
    face.flash_if_targeting().is_some()
        || face
            .flash_if
            .is_some_and(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
}

/// The largest X that may be announced for the spell in `slot`, on the stack and cast as
/// `face`, where only "you may cast this spell as though it had flash if X is 3 or less" lets
/// it be cast now ([CR 601.3b](https://yawgatog.com/resources/magic-rules/#R6013b)): "that
/// player may consider any choices to be made during that spell’s proposal that may cause that
/// spell’s qualities to change." `itself` is how many objects of the stack are that spell's own: 1,
/// or 0 before it is cast. `None` where any X will do, as during the caster's own main
/// phase with nothing else on the stack.
#[cold]
#[inline(never)]
pub(super) fn flash_x_max<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    itself: usize,
) -> Option<u8> {
    let Some(&Condition::Compare(Amount::X, Comparison::AtMost, Amount::Fixed(max))) =
        face.flash_if
    else {
        return None;
    };
    (!in_time_without_its_condition(s, t, player, slot, face, itself)).then_some(max)
}

/// Whether only "you may cast this spell as though it had flash if it targets a permanent you
/// control" lets `player` cast the card in `slot` as `face` now, so that its target must be one that
/// gives it flash ([CR 601.3b]): "If an effect allows a player to cast a spell with certain qualities
/// as though it had flash, that player may consider any choices to be made during that spell’s
/// proposal that may cause that spell’s qualities to change." `itself` is 1 once the spell is on the
/// stack and 0 before.
///
/// Flash that comes with a cost or with a permission to cast it from exile is not read, before the
/// cast or during it, so such a cast is held to the same targets.
///
/// [CR 601.3b]: https://yawgatog.com/resources/magic-rules/#R6013b
#[inline]
pub(super) fn needs_flash_target<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    itself: usize,
) -> bool {
    t.can(Capability::FlashConditions)
        && face.flash_if_targeting().is_some()
        && !in_time_without_its_condition(s, t, player, slot, face, itself)
}

/// [`in_time_without_a_permission`], or for a permission to cast it from the top of the library as
/// though it had flash.
#[cold]
#[inline(never)]
fn in_time_without_its_condition<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    itself: usize,
) -> bool {
    in_time_without_a_permission(s, t, player, slot, face, itself)
        || (t.can(Capability::LibraryTop)
            && super::legal::library_as_instant(s, t, player, slot, face))
}

/// Whether `player` may cast the card in `slot` as `face` now without [`Face::flash_if`] or the
/// permission to cast it from where it is, with `itself` 1 once the spell is on the stack and 0 before.
#[cold]
#[inline(never)]
fn in_time_without_a_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    itself: usize,
) -> bool {
    let sorcery = player == s.turn().active()
        && matches!(
            s.turn().step(),
            TurnStep::PrecombatMain | TurnStep::PostcombatMain
        )
        && s.stack().len() <= itself;
    sorcery
        || face.types.intersects(Types::INSTANT)
        || face.keywords.contains(Keywords::FLASH)
        || (t.can(Capability::ReachesElsewhere)
            && s.reaches_elsewhere()
            && elsewhere_flash(s, t, slot))
        || rule_change::cast_as_instant(s, t, player, face)
        || adds_flash_to_itself(s, t, slot, face, player)
}
