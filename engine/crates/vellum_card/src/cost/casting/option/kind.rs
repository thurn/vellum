//! [`OptionKind`]: which casting option an option is, without its costs.

use super::CastingOption;
use crate::cost::casting::{CostKeyword, ReducingKeyword, RewritingKeyword};

/// Which [`CastingOption`] an option is, without its costs: one variant for each, in the same
/// order, as a protocol message or an ability that names an option says it. Disguise is one kind
/// whether or not something reduces its cost, casualty is whether its number is printed or X, and
/// so is a way to cast a card from a graveyard that no keyword names, whether it is paid beside the
/// mana cost or instead of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OptionKind {
    Kicker,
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
    FromGraveyard,
    FromExile,
    ReducingSacrifice,
    OptionalSacrificeMany,
    ReducingExileFromHand,
    ReducingExileFromGraveyard,
    ReducingTap,
}

impl CastingOption {
    /// Which option this is, without its costs.
    pub const fn option_kind(self) -> OptionKind {
        match self {
            CastingOption::Kicker { .. } => OptionKind::Kicker,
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
            CastingOption::Madness(_) => OptionKind::Madness,
            CastingOption::Foretell(_) => OptionKind::Foretell,
            CastingOption::Blitz { .. } => OptionKind::Blitz,
            CastingOption::Reduced { keyword, .. } => OptionKind::Reduced(keyword),
            CastingOption::Bestow { .. } => OptionKind::Bestow,
            CastingOption::Disturb(_) => OptionKind::Disturb,
            CastingOption::FromExile => OptionKind::FromExile,
            CastingOption::Retrace => OptionKind::Retrace,
            CastingOption::Bargain => OptionKind::Bargain,
            CastingOption::Gift => OptionKind::Gift,
            CastingOption::Casualty(_) | CastingOption::CasualtyX { .. } => OptionKind::Casualty,
            CastingOption::Buyback(_) | CastingOption::BuybackParts { .. } => OptionKind::Buyback,
            CastingOption::Entwine { .. } => OptionKind::Entwine,
            CastingOption::Multikicker(_) => OptionKind::Multikicker,
            CastingOption::Aftermath => OptionKind::Aftermath,
            CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } => {
                OptionKind::Keyed(keyword)
            }
            CastingOption::Squad(_) => OptionKind::Squad,
            CastingOption::Conspire => OptionKind::Conspire,
            CastingOption::Evidence(_) => OptionKind::Evidence,
            CastingOption::Teamwork(_) => OptionKind::Teamwork,
            CastingOption::Additional { .. } => OptionKind::Additional,
            CastingOption::AdditionalForFlash { .. } => OptionKind::AdditionalForFlash,
            CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. } => OptionKind::FromGraveyard,
            CastingOption::ReducingSacrifice { .. } => OptionKind::ReducingSacrifice,
            CastingOption::OptionalSacrificeMany { .. } => OptionKind::OptionalSacrificeMany,
            CastingOption::ReducingExileFromHand { .. } => OptionKind::ReducingExileFromHand,
            CastingOption::ReducingExileFromGraveyard { .. } => {
                OptionKind::ReducingExileFromGraveyard
            }
            CastingOption::ReducingTap { .. } => OptionKind::ReducingTap,
        }
    }
}
