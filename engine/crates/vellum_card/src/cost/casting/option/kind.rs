//! [`OptionKind`]: which casting option an option is, without its costs.

use super::CastingOption;
use crate::Zone;
use crate::cost::casting::{CostKeyword, ReducingKeyword, RewritingKeyword};

/// Which [`CastingOption`] an option is, without its costs: one variant for each, in the same
/// order, as a protocol message or an ability that names an option says it. Disguise is one kind
/// whether or not something reduces its cost, casualty is whether its number is printed or X, and
/// so is a way to cast a card from a graveyard that no keyword names, whether it is paid beside the
/// mana cost or instead of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OptionKind {
    Kicker,
    StickerKicker,
    Offspring,
    Impending,
    Awaken,
    /// Overload or cleave, by its keyword.
    Rewritten(RewritingKeyword),
    Evoke,
    Alternative,
    Escape,
    Mutate,
    Morph,
    Fuse,
    Prototype,
    Dash,
    Warp,
    Miracle,
    Flashback,
    Replicate,
    Madness,
    Foretell,
    Blitz,
    Reduced(ReducingKeyword),
    Bestow,
    Disturb,
    Retrace,
    Bargain,
    Casualty,
    Buyback,
    Entwine,
    Multikicker,
    Repeated,
    Aftermath,
    Gift,
    Megamorph,
    Disguise,
    Keyed(CostKeyword),
    Squad,
    Conspire,
    Evidence,
    Teamwork,
    Additional,
    AdditionalForFlash,
    FlashUntilCleanup,
    FromGraveyard,
    FromExile,
    ReducingSacrifice,
    OptionalSacrificeMany,
    ReducingExileFromHand,
    ReducingExileFromGraveyard,
    ReducingTap,
    RemoveCountersForReduction,
    MoreThanMeetsTheEye,
    Assist,
}

impl CastingOption {
    /// Which option this is, without its costs.
    pub const fn option_kind(self) -> OptionKind {
        match self {
            CastingOption::Kicker { .. } => OptionKind::Kicker,
            CastingOption::StickerKicker(_) => OptionKind::StickerKicker,
            CastingOption::Offspring(_) => OptionKind::Offspring,
            CastingOption::Impending { .. } => OptionKind::Impending,
            CastingOption::Awaken { .. } => OptionKind::Awaken,
            CastingOption::Rewritten { keyword, .. } => OptionKind::Rewritten(keyword),
            CastingOption::Evoke { .. } => OptionKind::Evoke,
            CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. } => OptionKind::Alternative,
            CastingOption::Escape { .. } => OptionKind::Escape,
            CastingOption::Mutate { .. } => OptionKind::Mutate,
            CastingOption::Morph(_) => OptionKind::Morph,
            CastingOption::Megamorph(_) => OptionKind::Megamorph,
            CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. } => {
                OptionKind::Disguise
            }
            CastingOption::Fuse => OptionKind::Fuse,
            CastingOption::Prototype { .. } => OptionKind::Prototype,
            CastingOption::Dash(_) => OptionKind::Dash,
            CastingOption::Warp { .. } => OptionKind::Warp,
            CastingOption::Miracle(_) => OptionKind::Miracle,
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. } => {
                OptionKind::Flashback
            }
            CastingOption::Replicate { .. } => OptionKind::Replicate,
            CastingOption::Madness(_) | CastingOption::MadnessPaying { .. } => OptionKind::Madness,
            CastingOption::Foretell(_) => OptionKind::Foretell,
            CastingOption::Blitz { .. } => OptionKind::Blitz,
            CastingOption::Reduced { keyword, .. } => OptionKind::Reduced(keyword),
            CastingOption::Bestow { .. } => OptionKind::Bestow,
            CastingOption::Disturb(_) => OptionKind::Disturb,
            CastingOption::MoreThanMeetsTheEye(_) => OptionKind::MoreThanMeetsTheEye,
            CastingOption::FromExile => OptionKind::FromExile,
            CastingOption::Retrace => OptionKind::Retrace,
            CastingOption::Bargain => OptionKind::Bargain,
            CastingOption::Gift => OptionKind::Gift,
            CastingOption::Casualty(_) | CastingOption::CasualtyX { .. } => OptionKind::Casualty,
            CastingOption::Buyback(_) | CastingOption::BuybackParts { .. } => OptionKind::Buyback,
            CastingOption::Entwine { .. } => OptionKind::Entwine,
            CastingOption::Multikicker(_) => OptionKind::Multikicker,
            CastingOption::Repeated(_) => OptionKind::Repeated,
            CastingOption::Aftermath => OptionKind::Aftermath,
            CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } => {
                OptionKind::Keyed(keyword)
            }
            CastingOption::Squad(_) | CastingOption::SquadCost(_) => OptionKind::Squad,
            CastingOption::Conspire => OptionKind::Conspire,
            CastingOption::Evidence(_) => OptionKind::Evidence,
            CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_) => OptionKind::Teamwork,
            CastingOption::Additional { .. } => OptionKind::Additional,
            CastingOption::AdditionalForFlash { .. } => OptionKind::AdditionalForFlash,
            CastingOption::FlashUntilCleanup => OptionKind::FlashUntilCleanup,
            CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardExiled { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. } => OptionKind::FromGraveyard,
            CastingOption::ReducingSacrifice { .. } => OptionKind::ReducingSacrifice,
            CastingOption::OptionalSacrificeMany { .. } => OptionKind::OptionalSacrificeMany,
            CastingOption::ReducingExileFromHand { .. } => OptionKind::ReducingExileFromHand,
            CastingOption::ReducingExileFromGraveyard { .. } => {
                OptionKind::ReducingExileFromGraveyard
            }
            CastingOption::ReducingTap { .. } => OptionKind::ReducingTap,
            CastingOption::Assist => OptionKind::Assist,
            CastingOption::RemoveCountersForReduction { .. } => {
                OptionKind::RemoveCountersForReduction
            }
        }
    }

    /// Whether it is a way printed on a face to cast the card from a graveyard: escape (see
    /// CR 702.138a), flashback (see CR 702.34a), disturb (see CR 702.146a), retrace (see
    /// CR 702.81a), aftermath (see CR 702.127a) or a keyed way whose zone is the graveyard,
    /// jump-start (see CR 702.133a) or mayhem (see CR 702.187b), beam me up (see CR 702.196a), harmonize (see CR 702.180a),
    /// or a way no keyword names ([`CastingOption::FromGraveyard`],
    /// [`CastingOption::FromGraveyardAlt`], [`CastingOption::FromGraveyardAltExiled`]). Only a
    /// card in its caster's graveyard may be cast for one, and only for one.
    pub const fn from_graveyard(self) -> bool {
        matches!(
            self,
            CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Disturb(_)
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::Aftermath
        ) || matches!(self, CastingOption::Keyed { keyword, .. }
            | CastingOption::KeyedParts { keyword, .. }
            if matches!(keyword.zone(), Zone::Graveyard))
            || matches!(self, CastingOption::Reduced { keyword, .. }
            if matches!(keyword.zone(), Zone::Graveyard))
    }
}
