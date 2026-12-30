//! The constructors of cost parts that exile, sacrifice, return, discard or blight what the player
//! paying chooses.

use crate::characteristics::{Colors, Types};
use crate::cost::{Chosen, CostAction, CostPart, Measure};
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Exile N [filter] cards from your [zone]".
    pub const fn exile(count: u8, zone: Zone, filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone,
                filter,
                other: false,
                measure: Measure::Count(count),
            },
        )
    }

    /// "Exile X [filter] cards from your graveyard", X announced as the ability is activated, or
    /// with the spell whose additional cost it is (see CR 107.3a;
    /// [`Measure::ExactlyX`]).
    pub const fn exile_x_from_graveyard(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "Exile N other [filter] cards from your [zone]".
    pub const fn exile_other(count: u8, zone: Zone, filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone,
                filter,
                other: true,
                measure: Measure::Count(count),
            },
        )
    }

    /// "Exile any number of [filter] cards from your graveyard with N or more [colors] mana
    /// symbols among their mana costs" ([`Measure::ManaSymbols`]). Only an activated ability's
    /// cost has it. Baron Helmut Zemo.
    pub const fn exile_with_mana_symbols(symbols: u8, colors: Colors, filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter,
                other: false,
                measure: Measure::ManaSymbols(symbols, colors),
            },
        )
    }

    /// "Exile any number of other [filter] cards from your [zone] with N or more card types
    /// among them".
    pub const fn exile_other_with_card_types(types: u8, zone: Zone, filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone,
                filter,
                other: true,
                measure: Measure::CardTypes(types),
            },
        )
    }

    /// "Sacrifice a [filter]".
    pub const fn sacrifice(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Sacrifice X [filter]s", exactly the X announced as the spell is cast or the ability is
    /// activated ([`Measure::ExactlyX`]). X may be 0.
    pub const fn sacrifice_x(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "Sacrifice X other [filter]s": [`CostPart::sacrifice_x`], but never the permanent the cost
    /// is on.
    pub const fn sacrifice_x_others(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: true,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "Sacrifice N [filter]s", sacrificed together as the cost is paid, as Dread Return's
    /// flashback cost "Sacrifice three creatures". [`CostPart::sacrifice`] is one.
    pub const fn sacrifice_n(filter: Filter, n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(n),
            },
        )
    }

    /// "Sacrifice N or more [filter]s", as many as the player likes, sacrificed together:
    /// Radiant Lotus's "Sacrifice one or more artifacts". The effect counts them as
    /// [`crate::Amount::Count`] of [`Objects::Paid`]. Any number, none included, is
    /// [`CostPart::sacrifice_any_number`].
    pub const fn sacrifice_at_least(filter: Filter, n: u8) -> CostPart {
        assert!(n > 0, "a cost of any number takes at least one");
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::AtLeast(n),
            },
        )
    }

    /// "Return a [filter] you control to its owner's hand".
    pub const fn return_to_hand(filter: Filter) -> CostPart {
        CostPart::return_n_to_hand(filter, 1)
    }

    /// "Return N [filter]s you control to their owner's hand", returned together.
    pub const fn return_n_to_hand(filter: Filter, n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(n),
            },
        )
    }

    /// Beam me up's "returning a creature you control to its owner's hand"
    /// ([`CostAction::BeamUp`]).
    pub const fn beam_up(not_granter: bool) -> CostPart {
        CostPart::Chosen(
            CostAction::BeamUp { not_granter },
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Sacrifice another [filter]". "Another creature or an artifact" says it of the creature
    /// alone: [`CostPart::sacrifice`] with [`Filter::ANOTHER`] in that alternative.
    pub const fn sacrifice_another(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: true,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Discard a [filter] card".
    pub const fn discard(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter,
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Discard X cards", X announced as the ability is activated ([`Measure::ExactlyX`];
    /// see CR 107.3a). X may be 0. A spell reads their total as [`crate::Amount::ManaValue`].
    pub const fn discard_x() -> CostPart {
        CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "Blight N" (CR 701.68a): N -1/-1 counters on one creature the payer controls, which
    /// need not survive them, as Wild Unraveling and Auntie Ool, Cursewretch have.
    pub const fn blight(n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::PutCounters(CounterKind::MinusOne, n),
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
                other: false,
                measure: Measure::Count(1),
            },
        )
    }
}
