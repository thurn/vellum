//! The casting options a triggered ability offers when it lets its card be cast only for one
//! alternative cost: miracle's, and madness's, which the card prints or a rule change gives it.
//!
//! Implements: none. Lists the options a cast for one alternative cost offers.

use crate::card::{CastingOption, Castings, Face};
use crate::table::GameTable;

use super::options::Only;

/// The sets of a face's casting options that a triggered ability offering only the
/// alternative cost `only` lets its card be cast with. Miracle's (see [CR 702.94a]): "you may
/// cast it by paying [cost] rather than its mana cost." Madness's (see [CR 702.35a]): "its
/// owner may cast it by paying [cost] rather than paying its mana cost." That cost is an
/// alternative cost, so no other alternative cost joins it (see CR 118.9a), and the optional
/// additional costs may. A madness that a rule change gives ([`Only::GivenMadness`]) is no option
/// of the face, so each set names its cost by its number ([`Castings::with_keyed`]). A face with no
/// mana cost gives it a cost that can't be paid (see CR 118.6), so it has no set. The
/// suspend cost that an effect lets a player pay ([`Only::GivenSuspend`]) is one only of a face that
/// has suspend, with a mana cost or without one. The cost of a
/// miracle that an effect gives ([`Only::GivenMiracle`]) is named the same way: a fixed cost can
/// be paid for a face with no mana cost, while a reduced mana cost cannot (see CR 118.6).
///
/// [CR 702.94a]: https://yawgatog.com/resources/magic-rules/#R70294a
/// [CR 702.35a]: https://yawgatog.com/resources/magic-rules/#R70235a
pub(in crate::casting) fn only_sets<'a>(
    t: &GameTable,
    face: &'a Face,
    only: Only,
) -> impl Iterator<Item = Castings> + 'a {
    let given = match only {
        Only::GivenMadness => t.keyed_grants().madness().filter(|_| face.has_mana_cost),
        Only::GivenMiracle(number) => {
            let needs_mana_cost = t.keyed_grants().get(number).is_some_and(|grant| {
                matches!(
                    grant.keyword,
                    vellum_card::GrantedKeyword::MiracleReduced(_)
                )
            });
            (!needs_mana_cost || face.has_mana_cost).then_some(number)
        }
        Only::GivenSuspend(number) => face.suspend_cost().is_some().then_some(number),
        Only::Option(_) | Only::Discard => None,
    };
    Castings::subsets(face).filter_map(move |costs| {
        let mut found = given.is_some();
        for option in costs.listed(face) {
            if !found && Only::Option(option.option_kind()) == only {
                found = true;
                continue;
            }
            match option {
                CastingOption::Kicker { .. }
                | CastingOption::Offspring(_)
                | CastingOption::StickerKicker(_)
                | CastingOption::Bargain
                | CastingOption::Gift
                | CastingOption::Casualty(_)
                | CastingOption::CasualtyX { .. }
                | CastingOption::Conspire
                | CastingOption::Evidence(_)
                | CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_)
                | CastingOption::Additional { .. }
                | CastingOption::Entwine { .. }
                | CastingOption::Buyback(_)
                | CastingOption::BuybackParts { .. } => {}
                // Offering is an additional cost too (see CR 702.48a).
                CastingOption::Reduced { keyword, .. } if !keyword.alternative() => {}
                CastingOption::Miracle(_)
                | CastingOption::Impending { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Evoke { .. }
                | CastingOption::Dash(_)
                | CastingOption::Warp { .. }
                | CastingOption::Alternative { .. }
                | CastingOption::AlternativeAsInstant { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Mutate { .. }
                | CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
                | CastingOption::Fuse
                | CastingOption::Prototype { .. }
                | CastingOption::Replicate { .. }
                | CastingOption::ReducingSacrifice { .. } | CastingOption::OptionalSacrificeMany { .. } | CastingOption::ReducingExileFromHand { .. } | CastingOption::ReducingExileFromGraveyard { .. } | CastingOption::ReducingTap { .. } | CastingOption::Assist | CastingOption::RemoveCountersForReduction { .. }
                | CastingOption::Madness(_)
                | CastingOption::MadnessPaying { .. }
                | CastingOption::Foretell(_)
                | CastingOption::Blitz { .. }
                | CastingOption::Reduced { .. }
                | CastingOption::Bestow { .. }
                | CastingOption::Disturb(_)
                | CastingOption::MoreThanMeetsTheEye(_)
                | CastingOption::FromExile
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::Multikicker(_)
                | CastingOption::Repeated(_)
                | CastingOption::Squad(_)
                | CastingOption::SquadCost(_)
                | CastingOption::Keyed { .. }
                | CastingOption::KeyedParts { .. }
                // A resolution's cast needs no flash (see CR 608.2g).
                | CastingOption::AdditionalForFlash { .. }
                | CastingOption::FlashUntilCleanup
                | CastingOption::Aftermath => return None,
            }
        }
        // A back face is cast converted for its own alternative cost alone (see CR 118.9a).
        (found && !face.is_prototyped() && !face.is_bestowed() && !face.casts_converted())
            .then(|| given.map_or(costs, |number| costs.with_keyed(number)))
    })
}
