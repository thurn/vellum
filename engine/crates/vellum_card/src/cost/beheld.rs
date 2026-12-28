//! What a cost beholds: one object, several, or several that share a creature type its payer names.

use super::CostPart;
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
    /// How many different ones, at least 1.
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
