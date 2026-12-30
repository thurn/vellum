//! Which sets of a face's casting options a cast may use (see CR 601.2b): where the card is
//! cast from, and which alternative and additional costs each set pays.
//!
//! Implements: none. Lists the option sets the costs of its parent module are computed for.

use crate::card::{CastTerms, CastingOption, Castings, Face, OptionKind};
use crate::state::Zone;

/// Where a card is cast from, and what that changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::casting) enum From {
    /// At priority, from a hand or under a permission.
    Priority,
    /// At priority, under a permission to cast the card without paying its mana cost, an
    /// alternative cost (see CR 118.9).
    PriorityFree,
    /// During a resolution that offers it (see CR 608.2g), for free or not. With `only`, the
    /// resolution offers the cast only for one alternative cost. With `any_mana`, mana of any
    /// type can be spent to cast the spell (see CR 609.4b). `instead` is the generic mana paid
    /// rather than the mana cost, of a cast that is then free of its mana cost
    /// ([`CastTerms::instead`]).
    Resolution {
        free: bool,
        pay_life: bool,
        instead: u8,
        any_mana: bool,
        only: Option<Only>,
    },
}

/// The one alternative cost a resolution offers a cast for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::casting) enum Only {
    /// The card's own, for miracle's or madness's triggered ability ([`only_sets`]).
    Option(OptionKind),
    /// The card's mana cost, for the triggered ability of a madness that a rule change gave it
    /// ([`vellum_card::Governed::GrantMadness`]).
    GivenMadness,
    /// The miracle cost with this number among the game's grants, for the triggered ability of a
    /// miracle that an effect gave the card ([`vellum_card::Modification::GrantMiracle`]).
    GivenMiracle(u8),
    /// The suspend cost of the card, which the effect gives, by its number among the game's grants
    /// ([`vellum_card::CastSubstitute::SuspendCost`]).
    GivenSuspend(u8),
    /// A discard rather than the mana cost, which the effect gives
    /// ([`Castings::DISCARD_INSTEAD`]); the cast is then free of its mana cost.
    Discard,
}

impl From {
    /// During a resolution that offers the cast on `terms`, or only for the cost `only`.
    #[inline]
    pub(in crate::casting) const fn resolution(terms: CastTerms, only: Option<Only>) -> From {
        From::Resolution {
            free: terms.free || terms.pay_life_mana_value,
            pay_life: terms.pay_life_mana_value,
            // The definition check holds it to generic mana.
            instead: match terms.instead {
                Some(cost) => cost.generic,
                None => 0,
            },
            any_mana: terms.any_mana,
            only,
        }
    }

    /// The same place, cast without paying the mana cost: how a cast that takes the free way
    /// a rule change gives ([`Castings::FREE`]) is priced.
    #[inline]
    pub(in crate::casting) fn without_paying(self) -> From {
        match self {
            From::Priority | From::PriorityFree => From::PriorityFree,
            From::Resolution {
                pay_life,
                only,
                any_mana,
                instead,
                ..
            } => From::Resolution {
                free: true,
                pay_life,
                instead,
                any_mana,
                only,
            },
        }
    }

    /// Whether the spell is cast without paying its mana cost.
    #[inline]
    pub(in crate::casting) fn free(self) -> bool {
        matches!(
            self,
            From::PriorityFree | From::Resolution { free: true, .. }
        )
    }

    /// Whether an immediate offer asks for life equal to the spell's mana value instead of its
    /// mana cost ([`CastTerms::pay_life_mana_value`]).
    #[inline]
    pub(in crate::casting) fn pays_life(self) -> bool {
        matches!(self, From::Resolution { pay_life: true, .. })
    }
}

/// The sets of a face's casting options that may be chosen together: any of the additional
/// costs, and at most one alternative cost
/// ([CR 118.9a](https://yawgatog.com/resources/magic-rules/#R1189a)): "Only one alternative
/// cost can be applied to any one spell as it's being cast." Casting without paying the mana
/// cost is itself an alternative cost, and so is a flashback cost, so `alternative` (one of
/// them is paid) excludes the face's own. A printed escape, flashback, retrace or disturb
/// cost is a way to cast the card from a graveyard (see CR 702.138a, see CR 702.81a), so only the
/// graveyard path (`GRAVEYARD`) requires and accepts one. Only a back face that lists its
/// front's disturb ([`Face::casts_disturbed`]) is cast for it (see [CR 702.146a]): "You may
/// cast this card transformed from your graveyard by paying [cost] rather than its mana
/// cost." The graveyard path accepts flashback only for a face that is an instant or sorcery
/// (see [CR 702.34a]): "You may cast this card from your graveyard if
/// the resulting spell is an instant or sorcery spell". The half of a split card with
/// aftermath is cast only from a graveyard, with its aftermath, and buyback is one of the
/// additional costs (see CR 702.127a, and see CR 702.27a).
///
/// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
/// [CR 702.146a]: https://yawgatog.com/resources/magic-rules/#R702146a
///
/// A prototype card's printed face and its prototyped face list the same options. A cast of
/// the prototyped face chooses [`CastingOption::Prototype`] and a cast of the printed face
/// does not (see [CR 719.3]): "As a player casts a prototype card, the player chooses whether
/// they cast the card normally or cast it as a prototyped spell using the prototype keyword
/// ability".
///
/// [CR 719.3]: https://yawgatog.com/resources/magic-rules/#R7193
///
/// A card with bestow lists it on its printed face and on its bestowed face
/// ([`Face::bestowed`]) in the same way. A cast of the bestowed face chooses
/// [`CastingOption::Bestow`] and a cast of the printed face does not ([CR 702.103a]): "As you
/// cast this spell, you may choose to cast it bestowed. If you do, you pay [cost] rather than
/// its mana cost." Only the bestowed face's characteristics are asked whether it can be cast
/// that way ([CR 702.103d]): "When casting a spell bestowed, only its characteristics as
/// modified by the bestow ability are evaluated to determine if it can be cast."
///
/// [CR 702.103a]: https://yawgatog.com/resources/magic-rules/#R702103a
/// [CR 702.103d]: https://yawgatog.com/resources/magic-rules/#R702103d
///
/// A card with More Than Meets the Eye lists it on both faces too ([`Face::casts_converted`]), from
/// whatever zone the card is cast ([CR 702.162a]): "You may cast this card converted by paying
/// [cost] rather than its mana cost." A cast of the back face always chooses it, so an effect that
/// casts the card without paying its mana cost, another alternative cost, casts the front face.
///
/// [CR 702.162a]: https://yawgatog.com/resources/magic-rules/#R702162a
///
/// Warp is an option from a hand ([CR 702.185a]): "You may cast this card from your hand by
/// paying [cost] rather than its mana cost". A face that says so may use it from its owner's
/// graveyard too ([`Face::casts_self_using`]), and from there only it: "You may cast this card
/// from your graveyard using its warp ability."
///
/// [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
///
/// A face with no mana cost is cast only for an alternative cost ([CR 118.6]): "Some objects
/// have no mana cost. This represents an unpayable cost. ... attempting to pay an unpayable
/// cost is an illegal action." An alternative cost may still be paid for it ([CR 118.6a]):
/// "If an alternative cost is applied to an unpayable cost, including an effect that allows a
/// player to cast a spell without paying its mana cost, the alternative cost may be paid." So
/// such a face is never cast for {0}: a set that pays none of the face's alternative costs,
/// with no other alternative paid (`alternative`), is refused.
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
/// [CR 118.6a]: https://yawgatog.com/resources/magic-rules/#R1186a
#[inline]
pub(in crate::casting) fn option_sets<'a, const GRAVEYARD: bool>(
    face: &'a Face,
    alternative: bool,
    in_own_hand: impl Fn() -> bool + 'a,
    meets_condition: impl Fn(&crate::card::Condition) -> bool + 'a,
) -> impl Iterator<Item = Castings> + 'a {
    option_sets_for::<GRAVEYARD, false, false>(face, alternative, in_own_hand, meets_condition)
}

/// The sets of [`option_sets`] that pay a keyword's cost that may be paid only in its own
/// window, as sneak's in its caster's declare blockers step ([`super::super::keyed::window_open`]),
/// and only those: the ordinary sets never include it.
pub(in crate::casting) fn window_sets<'a>(
    face: &'a Face,
    in_own_hand: impl Fn() -> bool + 'a,
    meets_condition: impl Fn(&crate::card::Condition) -> bool + 'a,
) -> impl Iterator<Item = Castings> + 'a {
    option_sets_for::<false, false, true>(face, false, in_own_hand, meets_condition)
}

/// [`option_sets`], with `FORETOLD` saying whether the card is cast under a foretold
/// permission ([`foretold_sets`]) and `WINDOW` whether in a keyword's window
/// ([`window_sets`]): consts, so that the sets of other casts compile without them.
pub(super) fn option_sets_for<
    'a,
    const GRAVEYARD: bool,
    const FORETOLD: bool,
    const WINDOW: bool,
>(
    face: &'a Face,
    alternative: bool,
    in_own_hand: impl Fn() -> bool + 'a,
    meets_condition: impl Fn(&crate::card::Condition) -> bool + 'a,
) -> impl Iterator<Item = Castings> + 'a {
    Castings::subsets(face).filter(move |&costs| {
        if costs.is_empty() {
            return !GRAVEYARD
                && !FORETOLD
                && !WINDOW
                && !face.is_prototyped()
                && !face.is_bestowed()
                && (face.has_mana_cost || alternative)
                && !face.is_aftermath_half()
                && !face.casts_converted();
        }
        pays_together::<GRAVEYARD, FORETOLD, WINDOW>(
            face,
            alternative,
            costs,
            &in_own_hand,
            &meets_condition,
        )
    })
}

/// Whether [`option_sets_for`] offers the set `costs`, which is not empty. Apart from it, with
/// `dyn` questions, so that it is compiled once and not for each caller's closures.
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each casting option, so that every option is decided in one place"
)]
fn pays_together<const GRAVEYARD: bool, const FORETOLD: bool, const WINDOW: bool>(
    face: &Face,
    alternative: bool,
    costs: Castings,
    in_own_hand: &dyn Fn() -> bool,
    meets_condition: &dyn Fn(&crate::card::Condition) -> bool,
) -> bool {
    let mut alternatives = 0;
    let mut prototyped = false;
    let mut bestowed = false;
    let mut converted = false;
    let mut from_graveyard = false;
    let mut foretelling = false;
    let mut windowed = false;
    for option in costs.listed(face) {
        // A face's permission to cast its card from a graveyard using one of its options,
        // as "You may cast this card from your graveyard using its blitz ability.", makes
        // that option a way to cast it from there.
        if GRAVEYARD && face.casts_self_using(Zone::Graveyard, option.option_kind()) {
            from_graveyard = true;
        }
        match option {
                // Only miracle's and madness's triggered abilities offer their costs
                // ([`only_sets`]), and
                // replicate, multikicker and squad are chosen during casting
                // ([`CastStep::Replicate`]) rather than expanding priority options.
                // A printed exile permission allows the ordinary cast (see CR 601.3).
                CastingOption::FromExile
                | CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
                | CastingOption::Fuse
                | CastingOption::Miracle(_)
                | CastingOption::Madness(_)
                | CastingOption::MadnessPaying { .. }
                | CastingOption::Replicate { .. }
                | CastingOption::ReducingSacrifice { .. } | CastingOption::OptionalSacrificeMany { .. } | CastingOption::ReducingExileFromHand { .. } | CastingOption::ReducingExileFromGraveyard { .. } | CastingOption::ReducingTap { .. } | CastingOption::Assist | CastingOption::RemoveCountersForReduction { .. }
                | CastingOption::Multikicker(_)
                | CastingOption::Repeated(_)
                | CastingOption::Squad(_)
                | CastingOption::SquadCost(_) => {
                    return false;
                }
                CastingOption::Warp { .. }
                    if !(in_own_hand()
                        || GRAVEYARD
                            && face.casts_self_using(Zone::Graveyard, OptionKind::Warp)) =>
                {
                    return false;
                }
                CastingOption::Alternative {
                    condition: Some(condition),
                    ..
                }
                | CastingOption::AlternativeAsInstant {
                    condition: Some(condition),
                    ..
                } if alternative || GRAVEYARD || !meets_condition(condition) => {
                    return false;
                }

                CastingOption::Keyed { keyword, .. }
                | CastingOption::KeyedParts { keyword, .. } => {
                    if !super::super::keyed::offered::<GRAVEYARD>(
                        keyword,
                        face,
                        alternative,
                        meets_condition,
                    ) {
                        return false;
                    }
                    from_graveyard |= GRAVEYARD;
                    windowed |= keyword.window().is_some();
                }
                // Harmonize casts its card from a graveyard (see CR 702.180a), of any type.
                CastingOption::Reduced { keyword, .. } if keyword.zone() == Zone::Graveyard => {
                    if !GRAVEYARD {
                        return false;
                    }
                    from_graveyard = true;
                }
                CastingOption::Prototype { .. } => prototyped = true,
                // Only the bestowed face is cast with bestow, and it only so (see CR 702.103a).
                CastingOption::Bestow { .. } => bestowed = true,
                // Only the back face is cast converted, and it only so (see CR 702.162a).
                CastingOption::MoreThanMeetsTheEye(_) => converted = true,
                // Only a foretold card is cast for its foretell cost (`foretold_sets`).
                CastingOption::Foretell(_) if !FORETOLD => return false,
                CastingOption::Foretell(_) => foretelling = true,
                CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::Disturb(_)
                | CastingOption::Aftermath
                    if !GRAVEYARD =>
                {
                    return false;
                }
                // "You may cast this card from your graveyard if [condition]."
                CastingOption::FromGraveyard {
                    only_if: Some(condition),
                    ..
                }
                | CastingOption::FromGraveyardAltExiled {
                    only_if: condition, ..
                }
                | CastingOption::FromGraveyardExiled { only_if: condition } if !meets_condition(condition) => return false,
                CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
                    if !face.is_instant_or_sorcery() =>
                {
                    return false;
                }
                // Only the back face is cast with disturb, which its front prints and it lists
                // too ([`Face::casts_disturbed`]).
                CastingOption::Disturb(_) if !face.casts_disturbed() => return false,
                CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::Disturb(_)
                | CastingOption::Aftermath => {
                    from_graveyard = true;
                }
                CastingOption::Kicker { .. }
                | CastingOption::Offspring(_)
                | CastingOption::Impending { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Evoke { .. }
                | CastingOption::Dash(_)
                | CastingOption::Warp { .. }
                | CastingOption::Alternative { .. }
                | CastingOption::AlternativeAsInstant { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Mutate { .. }
                | CastingOption::Bargain
                | CastingOption::Gift
                | CastingOption::Casualty(_)
                | CastingOption::CasualtyX { .. }
                | CastingOption::Conspire
                | CastingOption::Evidence(_)
                | CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_)
                | CastingOption::Additional { .. }
                // Paid only while the spell needs it ([`super::super::timing::flash_cost_fits`]).
                | CastingOption::AdditionalForFlash { .. } | CastingOption::FlashUntilCleanup
                | CastingOption::Entwine { .. }
                | CastingOption::Buyback(_)
                | CastingOption::BuybackParts { .. }
                | CastingOption::Blitz { .. }
                | CastingOption::Reduced { .. } => {}
            }
        alternatives += usize::from(option.is_alternative());
    }
    alternatives <= usize::from(!alternative)
        && foretelling == FORETOLD
        && windowed == WINDOW
        && prototyped == face.is_prototyped()
        && bestowed == face.is_bestowed()
        && converted == face.casts_converted()
        && from_graveyard == GRAVEYARD
        && (face.has_mana_cost || alternative || alternatives > 0)
        && (GRAVEYARD || !face.is_aftermath_half())
}
