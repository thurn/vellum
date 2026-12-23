//! The parts of casting options' costs that are not mana, and the abilities a paid option
//! supplies, apart from `option.rs` so that a new option fits beside them.

use crate::Ability;
use crate::characteristics::Types;
use crate::cost::{Chosen, CostAction, CostPart, Measure};
use crate::effect::Comparison;
use crate::filter::StatValue;
use crate::filter::{Filter, Stat};
use crate::ids::Zone;
use crate::mana::ManaCost;

/// The part of a granted escape cost that is not mana ([`super::CastingOption::Escape`]): "exile
/// three other cards from your graveyard". The one card that grants escape says three, so the
/// number is fixed here rather than carried by every cast.
pub static ESCAPE_EXILES: [CostPart; 1] = [CostPart::exile_other(3, Zone::Graveyard, Filter::Any)];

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

/// Casualty N's additional cost ([`super::CastingOption::Casualty`]): "sacrifice a creature with
/// power N or greater", for N from 1 to 4, the values printed on cards (Make Disappear's
/// "Casualty 1", Ob Nixilis, the Adversary's "Casualty X" aside).
pub static CASUALTY_PARTS: [[CostPart; 1]; 4] =
    [[casualty(1)], [casualty(2)], [casualty(3)], [casualty(4)]];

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

impl super::CastingOption {
    /// "Warp [cost]" for a cost of mana alone, as a card file writes it.
    pub const fn warp(cost: ManaCost) -> super::CastingOption {
        super::CastingOption::Warp { cost, parts: &[] }
    }
}
