//! The additional and alternative costs that the caster of a spell on the stack paid.

use vellum_engine::card::{CastingOption, CostKeyword, ReducingKeyword, RewritingKeyword};
use vellum_engine::state::{Pending, StackEntry};
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, Layout, Observation, UnsignedNumber as _};

use super::super::PaidCost;
use super::Announced;

/// Every cost that the caster of the spell `e`, in `slot`, paid beside or instead of its mana cost:
/// `flashback` says whether that was its flashback cost, and `announced` what the event of its cast
/// says. What another player paid for assist comes last.
pub(super) fn by_caster<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    slot: L::Slot,
    flashback: bool,
    announced: Option<Announced>,
) -> Vec<PaidCost> {
    let repeated = announced.map(|said| said.repeated);
    let mut paid = paid_costs(t, e, flashback, || squad_paid(obs, slot, repeated));
    paid.extend(repeated_paid(t, obs, e, slot));
    paid.extend(assisted(t, obs, e, slot, announced));
    paid
}

/// What another player pays or has paid for the assist of the spell in `slot`, once they have said
/// how much ([CR 702.132a](https://yawgatog.com/resources/magic-rules/#R702132a)).
fn assisted<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    slot: L::Slot,
    announced: Option<Announced>,
) -> Option<PaidCost> {
    if !t.can(Capability::Assist) {
        return None;
    }
    let shown = obs.shown();
    let paying = || match shown.pending() {
        Pending::Casting(c)
            if (shown.stack().last()).is_some_and(|top| top.spell() == e.spell()) =>
        {
            c.assisting()
        }
        _ => None,
    };
    let mana = match announced {
        Some(said) => said.assisted,
        None => paying().or_else(|| shown.assisted_by(slot).map(|(_, mana)| mana))?,
    };
    (mana > 0).then_some(PaidCost::Assist { mana: mana.into() })
}

/// Keep one marker for a spell kicked twice, but name each paid cost so a player can
/// tell which abilities will trigger ([CR 702.33d]).
///
/// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
fn kicker(face: &vellum_card::Face, costs: vellum_card::Castings) -> PaidCost {
    let is_kicker = |option: &CastingOption| matches!(option, CastingOption::Kicker { .. });
    if face
        .casting
        .iter()
        .copied()
        .filter(is_kicker)
        .nth(1)
        .is_none()
    {
        return PaidCost::Kicker;
    }
    let costs = costs
        .listed(face)
        .filter(is_kicker)
        .map(|option| super::super::costs::option_cost(option, face).mana)
        .collect::<Vec<_>>()
        .join(" ");
    PaidCost::KickerWith { costs }
}

/// The costs the spell `e` was cast with: a flashback cost, which is an alternative cost
/// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)), or else the options of
/// its face that were paid.
fn paid_costs<L: Layout>(
    t: &GameTable,
    e: &StackEntry<L>,
    flashback: bool,
    squad: impl Fn() -> Option<PaidCost>,
) -> Vec<PaidCost> {
    let face = t.def(e.card()).face(e.face());
    if flashback {
        return paid_with_flashback(t, e, squad);
    }
    let mut kicked = false;
    let mut paid: Vec<_> = e
        .costs()
        .paid(face, t.keyed_grants())
        .filter_map(|option| match option {
            CastingOption::Kicker { .. } => (!kicked).then(|| {
                kicked = true;
                kicker(face, e.costs())
            }),
            CastingOption::Offspring(_) => Some(PaidCost::Offspring),
            CastingOption::Impending { .. } => Some(PaidCost::Impending),
            CastingOption::Awaken { .. } => Some(PaidCost::Awaken),
            CastingOption::Rewritten { keyword, .. } => Some(match keyword {
                RewritingKeyword::Overload => PaidCost::Overload,
                RewritingKeyword::Cleave => PaidCost::Cleave,
            }),
            CastingOption::Evoke { .. } => Some(PaidCost::Evoke),
            CastingOption::Replicate { .. } => Some(PaidCost::Replicate),
            CastingOption::Squad(_) | CastingOption::SquadCost(_) => squad(),
            CastingOption::Gift => Some(PaidCost::Gift),
            // Without the article: "Dragon beheld".
            CastingOption::Additional { .. } | CastingOption::AdditionalForFlash { .. } => {
                super::super::rules_text::optionally_beheld(option).map(|what| PaidCost::Beheld {
                    what: (what.split_once(' ')).map_or(what.clone(), |(_, noun)| noun.to_owned()),
                })
            }
            CastingOption::Keyed { keyword, .. }
            | CastingOption::KeyedParts { keyword, .. } => Some(match keyword {
                CostKeyword::Spectacle => PaidCost::Spectacle,
                CostKeyword::Surge => PaidCost::Surge,
                CostKeyword::WebSlinging => PaidCost::WebSlinging,
                CostKeyword::Sneak => PaidCost::Sneak,
                CostKeyword::JumpStart => PaidCost::JumpStart,
                CostKeyword::Mayhem => PaidCost::Mayhem,
                CostKeyword::Freerunning => PaidCost::Freerunning,
                CostKeyword::Prowl => PaidCost::Prowl,
                CostKeyword::BeamMeUp { .. } => PaidCost::BeamMeUp,
            }),
            CastingOption::Reduced {
                keyword: ReducingKeyword::Harmonize,
                ..
            } => Some(PaidCost::Harmonize),
            // No keyword names it, so Arena tags nothing: Force of Will cast for its
            // alternative cost is a plain Force of Will on the stack. A mutating spell
            // shows its target instead.
            CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            // Tagged once below, however many instances were paid for ([`tagged_once`]).
            | CastingOption::Conspire
            | CastingOption::StickerKicker(_)
            | CastingOption::AlternativeFrom { .. }
            | CastingOption::Dash(_)
            | CastingOption::Warp { .. }
            | CastingOption::Escape { .. }
            // The flashback replacement on the spell tags it, printed or granted.
            | CastingOption::Flashback { .. }
            | CastingOption::FlashbackMinX { .. }
            | CastingOption::Mutate { .. }
            | CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Miracle(_)
            // No tag until each mechanism is built.
            | CastingOption::Madness(_) | CastingOption::MadnessPaying { .. }
            | CastingOption::Foretell(_)
            | CastingOption::Blitz { .. }
            | CastingOption::Reduced {
                keyword: ReducingKeyword::Emerge | ReducingKeyword::Offering,
                ..
            }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_) | CastingOption::MoreThanMeetsTheEye(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardExiled { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. }
            | CastingOption::Bargain
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::Evidence(_) | CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_) | CastingOption::FlashUntilCleanup
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Multikicker(_)
            | CastingOption::Repeated(_)
            | CastingOption::ReducingSacrifice { .. } | CastingOption::OptionalSacrificeMany { .. } | CastingOption::ReducingExileFromHand { .. } | CastingOption::ReducingExileFromGraveyard { .. } | CastingOption::ReducingTap { .. } | CastingOption::Assist | CastingOption::RemoveCountersForReduction { .. }
            | CastingOption::Aftermath => None,
        })
        .collect();
    if e.costs().pays_escape(face, t.keyed_grants()) {
        paid.push(PaidCost::Escape);
    }
    paid.extend(tagged_once(t, e));
    paid
}

/// The costs of a spell cast with flashback, and the options paid for beside it.
fn paid_with_flashback<L: Layout>(
    t: &GameTable,
    e: &StackEntry<L>,
    squad: impl Fn() -> Option<PaidCost>,
) -> Vec<PaidCost> {
    let face = t.def(e.card()).face(e.face());
    let mut paid = vec![PaidCost::Flashback];
    paid.extend(e.costs().listed(face).filter_map(|option| match option {
        CastingOption::Replicate { .. } => Some(PaidCost::Replicate),
        CastingOption::Squad(_) | CastingOption::SquadCost(_) => squad(),
        _ => None,
    }));
    paid.extend(tagged_once(t, e));
    paid
}

/// The one tag of a spell cast with conspire, and of one cast with sticker kicker, printed or given
/// by a rule change, whatever the number of its instances that were paid for.
fn tagged_once<L: Layout>(t: &GameTable, e: &StackEntry<L>) -> impl Iterator<Item = PaidCost> {
    let face = t.def(e.card()).face(e.face());
    let grants = t.keyed_grants();
    let conspired = (e.costs().paid(face, grants))
        .any(|option| matches!(option, CastingOption::Conspire))
        .then_some(PaidCost::Conspire);
    let kicked = (e.costs().sticker_kicks(face, grants) > 0).then_some(PaidCost::StickerKicker);
    conspired.into_iter().chain(kicked)
}

/// The squad payment of the spell in `slot`: `repeated` when its cast announced the count, or else the
/// count the live spell holds
/// ([CR 702.157a](https://yawgatog.com/resources/magic-rules/#R702157a)).
fn squad_paid<L: Layout>(
    obs: Observation<'_, L>,
    slot: L::Slot,
    repeated: Option<u64>,
) -> Option<PaidCost> {
    let count = repeated.unwrap_or_else(|| obs.shown().times_kicked(slot).to_u64());
    (count > 0).then_some(PaidCost::SquadWith { count })
}

/// Each additional cost with no keyword that the caster of the spell in `slot` paid any number of
/// times, with the number.
fn repeated_paid<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    slot: L::Slot,
) -> Vec<PaidCost> {
    if !t.can(Capability::Replicate) {
        return Vec::new();
    }
    let costs = t.def(e.card()).face(e.face()).casting.iter();
    (0..)
        .zip(costs.filter_map(|option| match *option {
            CastingOption::Repeated(cost) => Some(cost),
            _ => None,
        }))
        .filter_map(|(index, cost)| {
            let count = obs.shown().times_paid(slot, index).to_u64();
            let cost = vellum_card_text::mana_text(cost);
            (count > 0).then_some(PaidCost::RepeatedWith { cost, count })
        })
        .collect()
}
