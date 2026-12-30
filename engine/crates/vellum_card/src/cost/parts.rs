//! The constructors of cost parts, and the tables a `const fn` points a cost at.

mod enchanted;
mod granter;
mod reveal;
mod sacrificed_power;

use super::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::characteristics::{Colors, Subtype, Types};
use crate::counter::CounterKind;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;

/// Whether the objects a [`CostPart::Choose`] names may be permanents.
const fn may_be_a_permanent(objects: &Objects) -> bool {
    if let Objects::And(one, other) = objects {
        may_be_a_permanent(one) || may_be_a_permanent(other)
    } else {
        matches!(
            objects,
            Objects::All {
                zone: Zone::Battlefield,
                ..
            }
        )
    }
}

impl Cost {
    /// The two ways of "you may discard a card or pay {2}", where this cost is that choice and
    /// nothing more: what the card to discard must be, and the mana. The mana is not zero and
    /// has no {X} and no Phyrexian symbol. An effect offers such a cost as it resolves.
    #[must_use]
    pub const fn discard_or_mana(&self) -> Option<(Filter, ManaCost)> {
        let [CostPart::OneOf([first, second])] = self.parts() else {
            return None;
        };
        let (discard, pay) = if first.parts().is_empty() {
            (second, first)
        } else {
            (first, second)
        };
        let [
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter,
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ] = discard.parts()
        else {
            return None;
        };
        if !self.mana.is_empty()
            || !discard.mana.is_empty()
            || !pay.parts().is_empty()
            || pay.mana.is_empty()
            || pay.mana.x > 0
            || pay.mana.hybrid.phyrexian() > 0
        {
            return None;
        }
        Some((*filter, pay.mana))
    }

    /// The first half of forage
    /// ([CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a)): "To forage means
    /// “Exile three cards from your graveyard or sacrifice a Food.”"
    pub const FORAGE_EXILE: Cost =
        Cost::of_parts(&[CostPart::exile(3, Zone::Graveyard, Filter::Any)]);
    /// The second half of forage (see CR 701.61a).
    pub const FORAGE_SACRIFICE: Cost =
        Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Food))]);
}

impl CostPart {
    /// Whether losing a permanent to a mana ability can make this part impossible to pay.
    /// A creature sacrificed for mana can no longer be blighted or beheld. A permanent can
    /// also grant a card in hand the subtype needed to reveal it. A choice of costs depends
    /// on a permanent where any of its alternatives does.
    pub const fn requires_permanent(&self) -> bool {
        match self {
            Self::Chosen(CostAction::Tap, _) => self.required_tap().is_some(),
            // A Dragon may be sacrificed for mana, and then no longer be there to behold.
            // Naming a creature type alone (`CostPart::choose_kind`) is asked by the same step, which
            // only a game with such a part has.
            Self::Behold(_)
            | Self::BeholdAndExile(_)
            | Self::BeholdMany { .. }
            | Self::Chosen(
                CostAction::Reveal,
                Chosen {
                    zone: Zone::Hand,
                    measure: Measure::Count(1),
                    ..
                },
            )
            | Self::Chosen(
                CostAction::Sacrifice | CostAction::ReturnToHand | CostAction::BeamUp { .. },
                _,
            )
            | Self::Chosen(
                _,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1..),
                    ..
                },
            )
            | Self::UnattachFromSource(_) => true,
            Self::Choose(objects) => may_be_a_permanent(objects),
            Self::OneOf(alternatives) => {
                let mut i = 0;
                while i < alternatives.len() {
                    let parts = alternatives[i].parts();
                    let mut j = 0;
                    while j < parts.len() {
                        if parts[j].requires_permanent() {
                            return true;
                        }
                        j += 1;
                    }
                    i += 1;
                }
                false
            }
            Self::This(_)
            | Self::Chosen(..)
            | Self::Loyalty(_)
            | Self::LoyaltyX
            | Self::Life(_)
            | Self::LifeFor(_)
            | Self::LifeX
            | Self::GenericFor(_)
            | Self::ManaForOthersInGraveyard(_)
            | Self::DiscardHand
            | Self::GetPoison(_)
            | Self::RevealHand
            | Self::PayCounters(..)
            | Self::PayCountersFor(..)
            | Self::PayCountersX(_)
            | Self::Mill(_)
            | Self::ExileTop(_)
            | Self::ExileTopOfGraveyard { .. }
            | Self::Materials(_)
            | Self::DiscardAtRandom(_)
            | Self::DiscardAtRandomX
            | Self::RollDie(_)
            | Self::SpendOnlyOnX(_)
            | Self::ItsManaCost
            | Self::OpponentGainsLife(_)
            | Self::EachOtherPlayerGainsLife(_)
            | Self::TargetOpponentDraws(_)
            | Self::PaidCardManaCost
            | Self::GenericMana(_)
            | Self::Granter(_) => false,
        }
    }

    /// Can any payment choose objects in `zone`? Craft can take materials from the battlefield
    /// or a graveyard (see CR 702.167a). A single eligible alternative suffices.
    pub fn takes_from(&self, zone: Zone) -> bool {
        match self {
            Self::Chosen(_, chosen) => chosen.zone == zone,
            Self::Materials(_) => matches!(zone, Zone::Battlefield | Zone::Graveyard),
            Self::ExileTopOfGraveyard { .. } => matches!(zone, Zone::Graveyard),
            Self::BeholdAndExile(_) => matches!(zone, Zone::Battlefield | Zone::Hand),
            Self::OneOf(costs) => {
                (costs.iter()).any(|cost| cost.parts().iter().any(|part| part.takes_from(zone)))
            }
            Self::This(_)
            | Self::Loyalty(_)
            | Self::LoyaltyX
            | Self::Life(_)
            | Self::LifeFor(_)
            | Self::LifeX
            | Self::GenericFor(_)
            | Self::ManaForOthersInGraveyard(_)
            | Self::DiscardHand
            | Self::GetPoison(_)
            | Self::RevealHand
            | Self::PayCounters(..)
            | Self::PayCountersFor(..)
            | Self::PayCountersX(_)
            | Self::Mill(_)
            | Self::ExileTop(_)
            | Self::Choose(_)
            | Self::Behold(_)
            | Self::BeholdMany { .. }
            | Self::DiscardAtRandom(_)
            | Self::DiscardAtRandomX
            | Self::RollDie(_)
            | Self::SpendOnlyOnX(_)
            | Self::ItsManaCost
            | Self::OpponentGainsLife(_)
            | Self::EachOtherPlayerGainsLife(_)
            | Self::TargetOpponentDraws(_)
            | Self::PaidCardManaCost
            | Self::GenericMana(_)
            | Self::Granter(_)
            | Self::UnattachFromSource(_) => false,
        }
    }

    /// A tap in place of mana is optional. Conspire requires two untapped creatures
    /// once chosen ([CR 702.78a](https://yawgatog.com/resources/magic-rules/#R70278a):
    /// "tap two untapped creatures you control that each share a color with it").
    pub const fn required_tap(&self) -> Option<&Chosen> {
        if let Self::Chosen(CostAction::Tap, chosen) = self
            && matches!(
                chosen.measure,
                Measure::Count(1..)
                    | Measure::AtLeast(1..)
                    | Measure::TotalPower(1..)
                    | Measure::SharedCreatureType(_)
            )
        {
            Some(chosen)
        } else {
            None
        }
    }

    /// The cards to discard or permanents to sacrifice as a permanent enters under
    /// [`crate::Rewrite::EntersUnless`]. Other parts return `None`.
    pub const fn paid_to_enter(&self) -> Option<(CostAction, &Chosen)> {
        match self {
            Self::Chosen(
                action @ CostAction::Discard,
                chosen @ Chosen {
                    zone: Zone::Hand,
                    measure: Measure::Count(1..),
                    ..
                },
            )
            | Self::Chosen(
                action @ CostAction::Sacrifice,
                chosen @ Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1..),
                    ..
                },
            ) => Some((*action, chosen)),
            Self::This(_)
            | Self::Chosen(..)
            | Self::Loyalty(_)
            | Self::LoyaltyX
            | Self::Life(_)
            | Self::LifeFor(_)
            | Self::LifeX
            | Self::GenericFor(_)
            | Self::ManaForOthersInGraveyard(_)
            | Self::OneOf(_)
            | Self::DiscardHand
            | Self::GetPoison(_)
            | Self::RevealHand
            | Self::PayCounters(..)
            | Self::PayCountersFor(..)
            | Self::PayCountersX(_)
            | Self::Mill(_)
            | Self::ExileTop(_)
            | Self::ExileTopOfGraveyard { .. }
            | Self::Choose(_)
            | Self::Materials(_)
            | Self::DiscardAtRandom(_)
            | Self::DiscardAtRandomX
            | Self::RollDie(_)
            | Self::SpendOnlyOnX(_)
            | Self::ItsManaCost
            | Self::OpponentGainsLife(_)
            | Self::EachOtherPlayerGainsLife(_)
            | Self::TargetOpponentDraws(_)
            | Self::PaidCardManaCost
            | Self::GenericMana(_)
            | Self::Granter(_)
            | Self::UnattachFromSource(_)
            | Self::Behold(_)
            | Self::BeholdAndExile(_)
            | Self::BeholdMany { .. } => None,
        }
    }

    /// "{T}" (CR 107.5).
    pub const TAP: CostPart = CostPart::This(CostAction::Tap);
    /// "{Q}" (CR 107.6).
    pub const UNTAP: CostPart = CostPart::This(CostAction::Untap);
    /// "Sacrifice this permanent".
    pub const SACRIFICE: CostPart = CostPart::This(CostAction::Sacrifice);
    /// "Exile this permanent", or "Exile this card from your [zone]" for an ability that works
    /// in that zone.
    pub const EXILE: CostPart = CostPart::This(CostAction::Exile);
    /// "Return this permanent to its owner's hand".
    pub const RETURN_THIS: CostPart = CostPart::This(CostAction::ReturnToHand);
    /// "Discard this card".
    pub const DISCARD: CostPart = CostPart::This(CostAction::Discard);
    /// "Exert [this permanent]" (CR 701.43a), as a cost of its own activated ability.
    pub const EXERT: CostPart = CostPart::This(CostAction::Exert);
    /// "Reveal the creature type you chose".
    pub const REVEAL_CHOICE: CostPart = CostPart::This(CostAction::RevealChoice);
    /// "Reveal the player you chose".
    pub const REVEAL_CHOSEN_OPPONENT: CostPart = CostPart::This(CostAction::RevealChosenOpponent);
    /// Forage ([CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a)): "To forage
    /// means “Exile three cards from your graveyard or sacrifice a Food.”" The exile comes
    /// first, so a policy that takes the first way keeps its Food. A cost that also offers
    /// another way ("forage or pay {B}") lists both halves and the other way in one
    /// [`CostPart::OneOf`], since choices do not nest.
    pub const FORAGE: CostPart = CostPart::OneOf(&[Cost::FORAGE_EXILE, Cost::FORAGE_SACRIFICE]);

    /// Whether this is a choice of costs that offers forage: its first two ways are forage's
    /// halves.
    #[must_use]
    pub const fn is_forage(&self) -> bool {
        let [first, second, ..] = self.alternatives() else {
            return false;
        };
        let exiles = matches!(
            first.parts(),
            [CostPart::Chosen(
                CostAction::Exile,
                Chosen {
                    zone: Zone::Graveyard,
                    filter: Filter::Any,
                    measure: Measure::Count(3),
                    ..
                },
            )]
        );
        let sacrifices = match second.parts() {
            [
                CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        filter: Filter::SubtypeWord(word),
                        measure: Measure::Count(1),
                        ..
                    },
                ),
            ] => matches!(word.printed(), Subtype::Food),
            _ => false,
        };
        exiles && sacrifices
    }

    /// Station's cost ([CR 702.184a]): "Tap another untapped creature you control", as Warmaker
    /// Gunship and Adagia, Windswept Bastion have.
    ///
    /// [CR 702.184a]: https://yawgatog.com/resources/magic-rules/#R702184a
    pub const fn station() -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
                other: true,
                measure: Measure::Count(1),
            },
        )
    }

    /// Harmonize's tap of up to one untapped object that `filter` accepts, which its caster
    /// controls (see [CR 702.180a]). Harmonize's own cards tap a creature.
    ///
    /// [CR 702.180a]: https://yawgatog.com/resources/magic-rules/#R702180a
    pub const fn tap_up_to_one(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::UpTo(1),
            },
        )
    }

    /// "Tap N untapped [filter]s you control", all at once: "you may tap two untapped creatures
    /// and/or Treasures you control" (Rent Is Due), which an effect offers as it resolves
    /// ([`crate::Effect::MayPay`]). A creature with summoning sickness may be tapped, since this
    /// is no cost of its own ability with {T} (see CR 302.6).
    pub const fn tap_n(filter: Filter, n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(n),
            },
        )
    }

    /// "Tap X untapped [objects] you control", X announced as the ability is activated
    /// ([`Measure::ExactlyX`]).
    pub const fn tap_x(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "Behold a [quality]" ([`CostPart::Behold`]), as Osseous Exhale's "you may behold a
    /// Dragon".
    pub const fn behold(quality: &'static Filter) -> CostPart {
        CostPart::Behold(quality)
    }

    /// "Behold a [quality] and exile it" ([`CostPart::BeholdAndExile`]), as Champions of the
    /// Perfect's "behold an Elf and exile it".
    pub const fn behold_and_exile(quality: &'static Filter) -> CostPart {
        CostPart::BeholdAndExile(quality)
    }

    /// "Discard N cards at random" ([`CostPart::DiscardAtRandom`]).
    pub const fn discard_at_random(n: u8) -> CostPart {
        assert!(n > 0, "a cost of no cards is no part");
        CostPart::DiscardAtRandom(n)
    }

    /// "Discard X cards at random" ([`CostPart::DiscardAtRandomX`]).
    pub const fn discard_at_random_x() -> CostPart {
        CostPart::DiscardAtRandomX
    }

    /// Crew's cost (CR 702.122a): "Tap any number of other untapped creatures you control
    /// with total power N or greater".
    pub const fn crew(n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
                other: true,
                measure: Measure::TotalPower(n),
            },
        )
    }

    /// The part of "Waterbend [cost]" paid by tapping (CR 701.67a), for a cost with `n`
    /// generic mana: "For each generic mana in that cost, you may tap an untapped artifact
    /// or creature you control rather than pay that mana."
    pub const fn waterbend(n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                other: false,
                measure: Measure::ForGeneric(n),
            },
        )
    }

    /// "For each mana in this ability's activation cost, you may tap an untapped creature you
    /// control rather than pay that mana." The creatures are chosen as the mana is paid
    /// ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h): "The player pays the
    /// total cost."): any number up to the mana, including none. The words are the card's own.
    /// It works as convoke does ([CR 702.51a]) but is not convoke.
    ///
    /// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
    pub const fn creatures_pay_mana() -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
                other: false,
                measure: Measure::ForMana,
            },
        )
    }

    /// Whether it is the part of a waterbend cost paid by tapping ([`CostPart::waterbend`],
    /// [`CostPart::waterbend_x`]), so the cost it is in is a waterbend cost.
    pub const fn is_waterbend(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    measure: Measure::ForGeneric(_) | Measure::ForGenericX,
                    ..
                },
            )
        )
    }

    /// The part of "Waterbend {X}" paid by tapping (CR 701.67a): [`CostPart::waterbend`]'s, for
    /// as much generic mana as the X announced for the spell or ability. It stands beside a
    /// mana cost with {X}.
    pub const fn waterbend_x() -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                other: false,
                measure: Measure::ForGenericX,
            },
        )
    }

    /// The most generic mana this part lets its payer tap permanents for, each rather than one
    /// mana, where it says a number ([`CostPart::waterbend`]).
    pub const fn taps_for_generic(&self) -> Option<u8> {
        if let CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::ForGeneric(n),
                ..
            },
        ) = self
        {
            Some(*n)
        } else {
            None
        }
    }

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

    /// The waterbend cost of a spell's additional cost: a choice of costs
    /// ([`CostPart::OneOf`]) with one alternative, whose mana is generic mana alone or {X} and
    /// whose one part taps for that much ([`CostPart::is_waterbend`]). That is how an additional
    /// cost adds mana to the total cost, as Benevolent River Spirit's "As an additional cost to
    /// cast this spell, waterbend {5}" and Crashing Wave's "waterbend {X}" do (see
    /// [CR 701.67b]): "If a waterbend cost is part of the total cost to cast a spell ...
    /// (usually because the waterbend cost itself is an additional cost)".
    ///
    /// [CR 701.67b]: https://yawgatog.com/resources/magic-rules/#R70167b
    pub fn spell_waterbend(&self) -> Option<&'static Cost> {
        let [cost] = self.alternatives() else {
            return None;
        };
        let mana = cost.mana;
        let colorless = mana.symbols.iter().all(|&n| n == 0) && mana.hybrid.is_empty();
        let amount = match cost.parts() {
            [
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        measure: Measure::ForGeneric(n),
                        ..
                    },
                ),
            ] => mana.x == 0 && mana.generic == *n,
            [
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        measure: Measure::ForGenericX,
                        ..
                    },
                ),
            ] => mana.x == 1 && mana.generic == 0,
            _ => false,
        };
        (colorless && amount && cost.parts()[0].is_waterbend()).then_some(cost)
    }

    /// "Choose a creature you control or a warped creature card you own in exile"
    /// ([`CostPart::Choose`]).
    pub const fn choose(objects: &'static Objects) -> CostPart {
        CostPart::Choose(objects)
    }
}

/// [`CostPart::Loyalty`] for every loyalty cost, by its value as a byte, and
/// [`CostPart::crew`] for every N. A cost holds its parts by reference, and a `const fn`
/// cannot make a reference to a value it builds from an argument, so [`Cost::loyalty`] and
/// [`Cost::crew`] point here instead.
pub(super) static LOYALTY: [[CostPart; 1]; 256] = {
    let mut table = [[CostPart::Loyalty(0)]; 256];
    let mut n = 0u8;
    loop {
        table[n as usize] = [CostPart::Loyalty(i8::from_ne_bytes([n]))];
        if n == u8::MAX {
            break;
        }
        n += 1;
    }
    table
};
pub(super) static STATION: [CostPart; 1] = [CostPart::station()];
pub(super) static CREW: [[CostPart; 1]; 256] = {
    let mut table = [[CostPart::crew(0)]; 256];
    let mut n = 0u8;
    loop {
        table[n as usize] = [CostPart::crew(n)];
        if n == u8::MAX {
            break;
        }
        n += 1;
    }
    table
};
pub(super) static EVIDENCE: [[CostPart; 1]; 256] = {
    let mut table = [[CostPart::collect_evidence(0)]; 256];
    let mut n = 0u8;
    loop {
        table[n as usize] = [CostPart::collect_evidence(n)];
        if n == u8::MAX {
            break;
        }
        n += 1;
    }
    table
};
pub(super) static BLIGHT: [[CostPart; 1]; 256] = {
    let mut table = [[CostPart::blight(0)]; 256];
    let mut n = 0u8;
    loop {
        table[n as usize] = [CostPart::blight(n)];
        if n == u8::MAX {
            break;
        }
        n += 1;
    }
    table
};
