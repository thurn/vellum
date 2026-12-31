//! The parts of casting options' costs that are not mana, and the abilities a paid option
//! supplies, apart from `option.rs` so that a new option fits beside them.

use super::CastingOption;
use crate::Ability;
use crate::characteristics::Types;
use crate::cost::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::effect::Comparison;
use crate::filter::StatValue;
use crate::filter::{Filter, Stat};
use crate::ids::Zone;
use crate::index::ExceptIx;
use crate::mana::ManaCost;

/// The part of a granted escape cost that is not mana ([`super::CastingOption::Escape`]): "exile
/// three other cards from your graveyard". The one card that grants escape says three, so the
/// number is fixed here rather than carried by every cast.
pub static ESCAPE_EXILES: [CostPart; 1] = [CostPart::exile_other(3, Zone::Graveyard, Filter::Any)];

/// The part of a granted escape cost that exiles `n` other cards
/// ([`crate::Modification::GrantEscapeFor`], [`crate::Modification::GrantEscapeAt`]).
///
/// # Panics
///
/// For a number no card says yet.
pub const fn escape_exiles(n: u8) -> &'static [CostPart] {
    const TWO: [CostPart; 1] = [CostPart::exile_other(2, Zone::Graveyard, Filter::Any)];
    const FOUR: [CostPart; 1] = [CostPart::exile_other(4, Zone::Graveyard, Filter::Any)];
    match n {
        2 => &TWO,
        3 => &ESCAPE_EXILES,
        4 => &FOUR,
        _ => panic!("add the number of cards this escape exiles"),
    }
}

/// The part of a cost an effect gives to cast a card by discarding a card rather than paying
/// its mana cost ([`crate::cost::Castings::DISCARD_INSTEAD`]).
pub static DISCARD_INSTEAD_PARTS: [CostPart; 1] = [CostPart::discard(Filter::Any)];

/// Retrace's additional cost ([`super::CastingOption::Retrace`]): "discarding a land card".
pub static RETRACE_PARTS: [CostPart; 1] = [CostPart::Chosen(
    CostAction::Discard,
    Chosen {
        zone: Zone::Hand,
        filter: Filter::Types(Types::LAND),
        other: false,
        measure: Measure::Count(1),
    },
)];

/// Bargain's additional cost ([`super::CastingOption::Bargain`]): "sacrifice an artifact,
/// enchantment, or token".
pub static BARGAIN_PARTS: [CostPart; 1] = [CostPart::sacrifice(Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::ENCHANTMENT),
    Filter::Token,
]))];

/// Sticker kicker's additional cost beside its mana ([`super::CastingOption::StickerKicker`]): "you
/// get a ticket counter and you may put a sticker on this spell".
pub static STICKER_KICKER_PARTS: [CostPart; 1] = [CostPart::StickerKicker];

/// Casualty N's additional cost ([`super::CastingOption::Casualty`]): "sacrifice a creature with
/// power N or greater", for N from 1 to 4, the values printed on cards (Make Disappear's
/// "Casualty 1", Ob Nixilis, the Adversary's "Casualty X" aside).
pub static CASUALTY_PARTS: [[CostPart; 1]; 4] =
    [[casualty(1)], [casualty(2)], [casualty(3)], [casualty(4)]];

/// Casualty X's additional cost ([`super::CastingOption::CasualtyX`]): "sacrifice a creature with
/// power X", which is any creature whose power can be X. X is a number a player chooses, and never
/// less than 0 ([CR 107.1b]): "Most of the time, the Magic game uses only positive numbers and
/// zero."
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
pub static CASUALTY_X_PARTS: [CostPart; 1] = [CostPart::sacrifice(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Stat {
        stat: Stat::Power,
        cmp: Comparison::AtLeast,
        value: StatValue::Number(0),
    },
]))];

/// "Sacrifice a creature with power `n` or greater".
const fn casualty(n: i8) -> CostPart {
    CostPart::sacrifice(Filter::All(match n {
        1 => &[
            Filter::Types(Types::CREATURE),
            Filter::Stat {
                stat: Stat::Power,
                cmp: Comparison::AtLeast,
                value: StatValue::Number(1),
            },
        ],
        2 => &[
            Filter::Types(Types::CREATURE),
            Filter::Stat {
                stat: Stat::Power,
                cmp: Comparison::AtLeast,
                value: StatValue::Number(2),
            },
        ],
        3 => &[
            Filter::Types(Types::CREATURE),
            Filter::Stat {
                stat: Stat::Power,
                cmp: Comparison::AtLeast,
                value: StatValue::Number(3),
            },
        ],
        _ => &[
            Filter::Types(Types::CREATURE),
            Filter::Stat {
                stat: Stat::Power,
                cmp: Comparison::AtLeast,
                value: StatValue::Number(4),
            },
        ],
    }))
}

/// The copy that a paid casting option makes as its spell is cast: casualty's second ability
/// ([CR 702.153a]): "When you cast this spell, if a casualty cost was paid for it, copy it. If
/// the spell has any targets, you may choose new targets for the copy." and conspire's
/// ([CR 702.78a]): "When you cast this spell, if its conspire cost was paid, copy it. If the
/// spell has any targets, you may choose new targets for the copy." It works on the stack.
/// Only a spell cast with the option's cost paid has it triggered
/// ([`super::OptionTrigger::Cast`]), so it needs no condition, and the copy, which is not
/// cast, never triggers it again. Each instance of conspire paid triggers its own
/// ([CR 702.78b]): "If a spell has multiple instances of conspire, each is paid separately and
/// triggers based on its own payment, not any other instance of conspire."
///
/// [CR 702.153a]: https://yawgatog.com/resources/magic-rules/#R702153a
/// [CR 702.78a]: https://yawgatog.com/resources/magic-rules/#R70278a
/// [CR 702.78b]: https://yawgatog.com/resources/magic-rules/#R70278b
pub static COPY_ON_CAST: Ability = Ability::triggered(&crate::Trigger::CAST)
    .on_the_stack()
    .effect(&crate::effect::build::copy_spell(crate::Objects::This));

/// The copy that casualty X makes as its spell is cast ([`COPY_ON_CAST`]), with the first or the
/// second exception that the face lists ([`super::CastingOption::CasualtyX`]).
pub static CASUALTY_X_COPIES: [Ability; 2] = [
    Ability::triggered(&crate::Trigger::CAST)
        .on_the_stack()
        .effect(&crate::effect::build::copy_spell_except(
            crate::Objects::This,
            ExceptIx::new(0),
        )),
    Ability::triggered(&crate::Trigger::CAST)
        .on_the_stack()
        .effect(&crate::effect::build::copy_spell_except(
            crate::Objects::This,
            ExceptIx::new(1),
        )),
];

/// Conspire's additional cost ([`super::CastingOption::Conspire`]): "tap two untapped creatures
/// you control that each share a color with it" ([CR 702.78a]). Its candidates are the
/// caster's permanents, as every cost's on the battlefield are.
///
/// [CR 702.78a]: https://yawgatog.com/resources/magic-rules/#R70278a
pub static CONSPIRE_PARTS: [CostPart; 1] = [CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Tapped),
            Filter::SharesColorWithThis,
        ]),
        other: false,
        measure: Measure::Count(2),
    },
)];

/// Teamwork N's additional cost ([`super::CastingOption::Teamwork`]) for each N up to 10, by N
/// ([CR 702.194a]): "“Teamwork N” means “As an additional cost to cast this spell, you may tap any
/// number of creatures you control with total power N or more.”" The card check refuses a larger N.
///
/// [CR 702.194a]: https://yawgatog.com/resources/magic-rules/#R702194a
pub static TEAMWORK_PARTS: [[CostPart; 1]; 11] = {
    let mut parts = [[teamwork(0)]; 11];
    let mut n: u8 = 1;
    while (n as usize) < parts.len() {
        parts[n as usize] = [teamwork(n)];
        n += 1;
    }
    parts
};

/// "Tap any number of creatures you control with total power `n` or more".
const fn teamwork(n: u8) -> CostPart {
    CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
            other: false,
            measure: Measure::TotalPower(n),
        },
    )
}

impl super::CastingOption {
    /// "Warp [cost]" for a cost of mana alone, as a card file writes it.
    pub const fn warp(cost: ManaCost) -> super::CastingOption {
        super::CastingOption::Warp { cost, parts: &[] }
    }

    /// "Bestow [cost]" for a cost of mana alone, as a card file writes it.
    pub const fn bestow(cost: ManaCost) -> super::CastingOption {
        super::CastingOption::Bestow { cost, parts: &[] }
    }
}

impl CastingOption {
    /// An unconditional alternative to the spell's mana cost.
    pub const fn alternative(cost: ManaCost, parts: &'static [CostPart]) -> Self {
        Self::Alternative {
            condition: None,
            cost,
            parts,
        }
    }

    /// An alternative cost available when the condition holds for the caster.
    pub const fn alternative_if(
        condition: &'static crate::Condition,
        cost: ManaCost,
        parts: &'static [CostPart],
    ) -> Self {
        Self::Alternative {
            condition: Some(condition),
            cost,
            parts,
        }
    }

    /// An alternative cost available when the condition holds that also grants flash to a cast
    /// using it ([CR 601.3c]).
    ///
    /// [CR 601.3c]: https://yawgatog.com/resources/magic-rules/#R6013c
    pub const fn alternative_if_as_instant(
        condition: &'static crate::Condition,
        cost: ManaCost,
        parts: &'static [CostPart],
    ) -> Self {
        Self::AlternativeAsInstant {
            condition: Some(condition),
            cost,
            parts,
        }
    }

    /// The condition the card states for the option, which must hold as the cast begins: an
    /// alternative cost's, or that of a permission to cast the card from its owner's graveyard.
    /// A keyword's own condition is [`crate::CostKeyword::condition`].
    pub const fn stated_condition(&self) -> Option<&'static crate::Condition> {
        if let CastingOption::Alternative { condition, .. }
        | CastingOption::AlternativeAsInstant { condition, .. }
        | CastingOption::FromGraveyard {
            only_if: condition, ..
        } = *self
        {
            condition
        } else if let CastingOption::FromGraveyardAltExiled { only_if, .. }
        | CastingOption::FromGraveyardExiled { only_if } = *self
        {
            Some(only_if)
        } else {
            None
        }
    }

    /// Its mana cost: all of it, or the mana part of an evoke or alternative cost.
    pub fn cost(self) -> ManaCost {
        match self {
            CastingOption::Kicker { cost, .. }
            | CastingOption::Offspring(cost)
            | CastingOption::StickerKicker(cost)
            | CastingOption::Replicate { cost, .. }
            | CastingOption::Impending { cost, .. }
            | CastingOption::Awaken { cost, .. }
            | CastingOption::Rewritten { cost, .. }
            | CastingOption::Evoke { cost, .. }
            | CastingOption::Dash(cost)
            | CastingOption::Warp { cost, .. }
            | CastingOption::Alternative { cost, .. }
            | CastingOption::AlternativeAsInstant { cost, .. }
            | CastingOption::AlternativeFrom { cost, .. }
            | CastingOption::Escape { cost, .. }
            | CastingOption::Mutate { cost, .. }
            | CastingOption::Flashback { cost, .. }
            | CastingOption::FlashbackMinX { cost, .. }
            | CastingOption::Miracle(cost)
            | CastingOption::Madness(cost)
            | CastingOption::MadnessPaying { cost, .. }
            | CastingOption::Foretell(cost)
            | CastingOption::Blitz { cost, .. }
            | CastingOption::Reduced { cost, .. }
            | CastingOption::Bestow { cost, .. }
            | CastingOption::Disturb(cost)
            | CastingOption::MoreThanMeetsTheEye(cost)
            | CastingOption::FromGraveyardAlt { cost, .. }
            | CastingOption::FromGraveyardAltExiled { cost, .. }
            | CastingOption::Buyback(cost)
            | CastingOption::BuybackParts { cost, .. }
            | CastingOption::Entwine { cost, .. }
            | CastingOption::Additional { cost, .. }
            | CastingOption::AdditionalForFlash { cost, .. }
            | CastingOption::Multikicker(cost)
            | CastingOption::Repeated(cost)
            | CastingOption::Squad(cost)
            | CastingOption::Keyed { cost, .. } => cost,
            CastingOption::SquadCost(cost)
            | CastingOption::RemoveCountersForReduction { counter: cost, .. } => cost.mana,
            CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_)
            | CastingOption::DisguiseReduced { .. } => ManaCost::generic(3),
            // The prototyped face's own mana cost is the spell's: nothing is added to it.
            CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardExiled { .. }
            | CastingOption::Bargain
            | CastingOption::Gift
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::Conspire
            | CastingOption::Evidence(_)
            | CastingOption::Teamwork(_)
            | CastingOption::TeamworkFlash(_)
            | CastingOption::FlashUntilCleanup
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::KeyedParts { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Assist
            | CastingOption::Aftermath => ManaCost::NONE,
        }
    }

    /// The parts of its cost that are not mana.
    ///
    /// Replicate's are one payment of its cost, which its caster makes any number of times
    /// ([CR 702.56a]): "you may pay [cost] any number of times". They are listed here so that
    /// whatever asks what a card's costs can take sees them, but they are no part of a cost
    /// paid once: a cast records replicate among its paid options only after every other cost
    /// is paid, so [`crate::Face::cost_parts`] never has them while costs are checked or paid,
    /// and the replicate step pays them by the count announced.
    ///
    /// [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
    pub const fn parts(self) -> &'static [CostPart] {
        match self {
            CastingOption::Evoke { parts, .. }
            | CastingOption::MadnessPaying { parts, .. }
            | CastingOption::Alternative { parts, .. }
            | CastingOption::AlternativeAsInstant { parts, .. }
            | CastingOption::Escape { parts, .. }
            | CastingOption::Flashback { parts, .. }
            | CastingOption::FlashbackMinX { parts, .. }
            | CastingOption::Blitz { parts, .. }
            | CastingOption::Warp { parts, .. }
            | CastingOption::Reduced { parts, .. }
            | CastingOption::Entwine { parts, .. }
            | CastingOption::Additional { parts, .. }
            | CastingOption::AdditionalForFlash { parts, .. }
            | CastingOption::FromGraveyard { parts, .. }
            | CastingOption::FromGraveyardAlt { parts, .. }
            | CastingOption::Bestow { parts, .. }
            | CastingOption::Kicker { parts, .. }
            | CastingOption::KeyedParts { parts, .. }
            | CastingOption::Replicate { parts, .. }
            | CastingOption::BuybackParts { parts, .. } => parts,
            CastingOption::SquadCost(cost)
            | CastingOption::RemoveCountersForReduction { counter: cost, .. } => cost.parts(),
            CastingOption::Retrace => &RETRACE_PARTS,
            CastingOption::Keyed { keyword, .. } => keyword.parts(),
            CastingOption::Bargain => &BARGAIN_PARTS,
            CastingOption::Conspire => &CONSPIRE_PARTS,
            CastingOption::StickerKicker(_) => &STICKER_KICKER_PARTS,
            CastingOption::Evidence(n) => Cost::collect_evidence(n).parts(),
            CastingOption::Teamwork(n) | CastingOption::TeamworkFlash(n) => {
                assert!(
                    (n as usize) < TEAMWORK_PARTS.len(),
                    "the card check refuses a larger teamwork cost"
                );
                &TEAMWORK_PARTS[n as usize]
            }
            CastingOption::CasualtyX { .. } => &CASUALTY_X_PARTS,
            CastingOption::Casualty(n) if n > 0 && n as usize <= CASUALTY_PARTS.len() => {
                &CASUALTY_PARTS[n as usize - 1]
            }
            CastingOption::Casualty(_)
            | CastingOption::Offspring(_)
            | CastingOption::Impending { .. }
            | CastingOption::Awaken { .. }
            | CastingOption::AlternativeFrom { .. }
            | CastingOption::Rewritten { .. }
            | CastingOption::Dash(_)
            | CastingOption::Mutate { .. }
            | CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_)
            | CastingOption::DisguiseReduced { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Miracle(_)
            | CastingOption::Madness(_)
            | CastingOption::Foretell(_)
            | CastingOption::Disturb(_)
            | CastingOption::MoreThanMeetsTheEye(_)
            | CastingOption::Buyback(_)
            | CastingOption::Multikicker(_)
            | CastingOption::Repeated(_)
            | CastingOption::Squad(_)
            | CastingOption::Gift
            | CastingOption::FlashUntilCleanup
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Assist
            | CastingOption::FromGraveyardAltExiled { .. }
            | CastingOption::FromGraveyardExiled { .. }
            | CastingOption::FromExile
            | CastingOption::Aftermath => &[],
        }
    }
}
