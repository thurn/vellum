//! The parts of a cost paid with several objects whose names, colors or creature types are compared.

use super::{Chosen, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Sacrifice `n` [filter]s with different names" ([`Measure::DifferentNames`]), for `n` of 2
    /// or more, sacrificed together as the cost is paid. Transmutation Font.
    pub const fn sacrifice_different_names(filter: Filter, n: u8) -> CostPart {
        assert!(n >= 2, "one permanent differs in name from no other");
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::DifferentNames(n),
            },
        )
    }

    /// "Discard `n` cards with different names" ([`Measure::DifferentNames`]), for `n` of 2 or
    /// more, discarded together as the cost is paid. Ormos, Archive Keeper.
    pub const fn discard_different_names(filter: Filter, n: u8) -> CostPart {
        assert!(n >= 2, "one card differs in name from no other");
        CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter,
                other: false,
                measure: Measure::DifferentNames(n),
            },
        )
    }

    /// "Discard two [filter]s with the same name" ([`Measure::SameName`]), both discarded
    /// together as the cost is paid. Sphinx of the Chimes.
    pub const fn discard_same_name(filter: Filter, n: u8) -> CostPart {
        assert!(n == 2, "the rules pair a card with one other");
        CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter,
                other: false,
                measure: Measure::SameName(n),
            },
        )
    }

    /// "Reveal `n` [filter]s from your hand that share a color" ([`Measure::SharedColor`]), for `n`
    /// of 2 or more: one color that all of them have. They stay in the hand, shown to every player.
    /// Illuminated Folio.
    pub const fn reveal_sharing_color(filter: Filter, n: u8) -> CostPart {
        assert!(n >= 2, "one card shares a color with no other");
        CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                filter,
                other: false,
                measure: Measure::SharedColor(n),
            },
        )
    }

    /// "Tap two untapped [filter]s that share a creature type" ([`Measure::SharedCreatureType`]),
    /// both tapped together as the cost is paid. It is no {T}, so a creature that came under its
    /// player's control this turn may pay it (see CR 302.6). Weight of Conscience.
    pub const fn tap_sharing_creature_type(filter: Filter, n: u8) -> CostPart {
        assert!(n == 2, "the rules pair a creature with one other");
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::SharedCreatureType(n),
            },
        )
    }
}
