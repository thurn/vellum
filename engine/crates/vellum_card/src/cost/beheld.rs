//! What a cost beholds: one object, several, or several that share a creature type its payer names.

use super::CostPart;
use crate::continuous::ChosenKind;
use crate::filter::Filter;

/// The objects that a part of a cost beholds ([`CostPart::beheld`]), each a card in the payer's
/// hand or a permanent they control ([CR 701.4a]): "Reveal a [quality] card from your hand or
/// choose a [quality] permanent you control on the battlefield."
///
/// [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beheld {
    /// What each of them must be.
    pub quality: &'static Filter,
    /// How many different ones: 0 only of a part that names a creature type and no object
    /// ([`CostPart::choose_kind`]).
    pub count: u8,
    /// Whether the payer first names a creature type that all of them have.
    pub choose_type: bool,
}

impl CostPart {
    /// "Behold N [quality]s" ([`CostPart::BeholdMany`]), as Kindle the Inner Flame's "behold
    /// three Elementals".
    pub const fn behold_n(quality: &'static Filter, n: u8) -> CostPart {
        assert!(n > 1, "one object is beheld by `CostPart::behold`");
        CostPart::BeholdMany {
            filter: quality,
            count: n,
            choose_type: false,
        }
    }

    /// "Choose a creature type and behold N [quality]s of that type" ([`CostPart::BeholdMany`]),
    /// as Celestial Reunion's "behold two creatures of that type".
    pub const fn behold_n_of_a_type(quality: &'static Filter, n: u8) -> CostPart {
        assert!(n > 0, "a cost that beholds nothing is no part");
        CostPart::BeholdMany {
            filter: quality,
            count: n,
            choose_type: true,
        }
    }

    /// "As an additional cost to cast this spell, choose a creature type": nothing is beheld. Every
    /// player sees the choice, a copy of the spell copies it, and it stays with the permanent that
    /// the spell becomes, as one made as the permanent entered does ([`Filter::Chosen`]). A permanent
    /// that was never cast has none. Only a spell's additional cost has it, and only for a creature
    /// type. Caller of the Hunt.
    pub const fn choose_kind(kind: ChosenKind) -> CostPart {
        assert!(
            matches!(kind, ChosenKind::CreatureType),
            "a cost has its payer choose a creature type alone"
        );
        CostPart::BeholdMany {
            filter: &Filter::Any,
            count: 0,
            choose_type: true,
        }
    }

    /// What the part beholds, whether or not it exiles that too, or `None` for any other part.
    pub const fn beheld(&self) -> Option<Beheld> {
        if let CostPart::BeholdMany {
            filter,
            count,
            choose_type,
        } = *self
        {
            return Some(Beheld {
                quality: filter,
                count,
                choose_type,
            });
        }
        if let CostPart::Behold(quality) | CostPart::BeholdAndExile(quality) = *self {
            return Some(Beheld {
                quality,
                count: 1,
                choose_type: false,
            });
        }
        None
    }
}
