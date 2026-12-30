//! How many objects pay a cost part, and the parts measured by the X announced for an ability.

#[cfg(doc)]
use super::GrantedKeyword;
use super::{Chosen, CostAction, CostPart, Filter, Zone};
use crate::characteristics::Colors;
#[cfg(doc)]
use crate::effect::Objects;

/// How many objects pay a cost part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Measure {
    /// This many.
    Count(u8),
    /// Any number with at least this much total power, as crew's
    /// ([CR 702.122a](https://yawgatog.com/resources/magic-rules/#R702122a)): "'Crew N' means
    /// 'Tap any number of other untapped creatures you control with total power N or
    /// greater: This permanent becomes an artifact creature until end of turn.'"
    TotalPower(u8),
    /// Any number up to this, each rather than one generic mana of the cost, as a
    /// waterbend cost's
    /// ([CR 701.67a](https://yawgatog.com/resources/magic-rules/#R70167a)): "'Waterbend
    /// [cost]' means 'Pay [cost]. For each generic mana in that cost, you may tap an untapped
    /// artifact or creature you control rather than pay that mana.'" Only that much may be
    /// paid by tapping ([CR 701.67b](https://yawgatog.com/resources/magic-rules/#R70167b)):
    /// "the alternate method to pay for mana described in rule 701.67a may be used only to
    /// pay for the amount of generic mana in the waterbend cost".
    ForGeneric(u8),
    /// [`Measure::ForGeneric`] of the X announced for the spell or ability, as "Waterbend {X}"
    /// has it ([`CostPart::waterbend_x`]).
    ForGenericX,
    /// Any number, each rather than one mana of the total cost: one generic mana, or one
    /// colored mana of a color the object has, as convoke's
    /// ([CR 702.51a](https://yawgatog.com/resources/magic-rules/#R70251a)): "For each colored
    /// mana in this spell's total cost, you may tap an untapped creature of that color you
    /// control rather than pay that mana. For each generic mana in this spell's total cost,
    /// you may tap an untapped creature you control rather than pay that mana." An object
    /// never pays a colorless symbol ({C}) this way. The part an ability's cost lists
    /// ([`CostPart::creatures_pay_mana`]) says "for each mana", so there an object of any color
    /// pays a colored mana.
    ForMana,
    /// Any number with at least this many card types among them, as Nethergoyf's escape
    /// cost: "Exile any number of other cards from your graveyard with four or more card
    /// types among them." A card of two types counts for both
    /// (see [CR 205.2b](https://yawgatog.com/resources/magic-rules/#R2052b)).
    CardTypes(u8),
    /// Any number with at least this many mana symbols of these colors among their mana costs,
    /// as Baron Helmut Zemo's boast cost: "Exile any number of black cards from your graveyard
    /// with fifteen or more black mana symbols among their mana costs". A symbol counts as it
    /// does for devotion ([`crate::mana::devotion_symbols`]), so a hybrid {B/G} is one black
    /// symbol ([CR 107.4e](https://yawgatog.com/resources/magic-rules/#R1074e)): "A hybrid mana
    /// symbol is also a colored mana symbol".
    ManaSymbols(u8, Colors),
    /// This many or more, as Altar of the Wretched's craft materials "one or more creatures",
    /// Radiant Lotus's "Sacrifice one or more artifacts" and Corpseweft's "Exile one or more
    /// creature cards from your graveyard". An effect of an activated ability
    /// reads how many its player took as the count of [`Objects::Paid`]. As "any number", none
    /// included, it is 0 ([`CostPart::sacrifice_any_number`],
    /// [`CostPart::sacrifice_any_number_of_others`], [`CostPart::tap_any_number`]).
    AtLeast(u8),
    /// One object for each of these filters, each object standing for one of them, as the craft
    /// materials "a Dinosaur, a Merfolk, a Pirate, and a Vampire" ([CR 702.167a]): "[materials] is
    /// a description of one or more objects." An object two of the filters accept, such as a
    /// creature with changeling, still stands for one. Only [`Chosen::materials_of_each`] and
    /// [`CostPart::sacrifice_one_of_each`] have it, with two to [`Measure::MOST_OF_EACH`] filters.
    /// Throne of the Grim Captain.
    ///
    /// [CR 702.167a]: https://yawgatog.com/resources/magic-rules/#R702167a
    EachOf(&'static [Filter]),
    /// Any number up to this, none included, as harmonize's "tapping up to one untapped
    /// creature you control" (Mammoth Bellow, Channeled Dragonfire).
    UpTo(u8),
    /// Exactly the X announced for the ability, or for the spell whose additional cost it is, none
    /// included: "Tap X untapped artifacts you control", "Exile X artifact cards from your
    /// graveyard" and "sacrifice X creatures" ([CR 107.3a]): "If a spell or
    /// activated ability has a mana cost, alternative
    /// cost, additional cost, and/or activation cost with an {X}, [-X], or X in it, and the
    /// value of X isn't defined by the text of that spell or ability, the controller of that
    /// spell or ability chooses and announces the value of X". X is at most the number of
    /// objects that could pay ([`CostPart::tap_x`], [`CostPart::exile_x_from_graveyard`]).
    /// Secluded Starforge and Winter, Cursed Rider.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    ExactlyX,
    /// Any number with at least this much total mana value, as collecting evidence
    /// ([CR 701.59a]): "To “collect evidence N” means to exile any number of cards from your
    /// graveyard with total mana value N or greater." Forensic Researcher's "{T}, Collect
    /// evidence 3" and Sample Collector's "you may collect evidence 3" ([`CostPart::collect_evidence`]).
    ///
    /// [CR 701.59a]: https://yawgatog.com/resources/magic-rules/#R70159a
    TotalManaValue(u8),
    /// [`Measure::TotalManaValue`] of the total mana value of the permanents the spell targets, as
    /// Urgent Necropsy's "collect evidence X, where X is the total mana value of the permanents
    /// this spell targets" ([`CostPart::collect_evidence_of_targets`]). The targets are chosen
    /// before the total cost is determined ([CR 601.2f]): "Then the resulting total cost becomes
    /// “locked in.” If effects would change the total cost after this time, they have no effect."
    /// So X is found once, as the last target is chosen, and a target that changes afterwards
    /// changes nothing. With no targets it is 0. Only a spell's cost has it.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    TargetsManaValue,
    /// One or more whose total mana value is exactly the X announced for the ability: "Exile one
    /// or more other artifacts you control with total mana value X". X is announced before the
    /// targets and the objects are chosen ([CR 601.2b]): "If the spell has a variable cost that
    /// will be paid as it's being cast (such as an {X} in its mana cost; see rule 107.3), the
    /// player announces the value of that variable." It may be 0 and still takes an object, one
    /// with mana value 0. Fabrication Foundry.
    ///
    /// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
    TotalManaValueX,
    /// Exactly this many, no two with the same name, as Transmutation Font's "Sacrifice three
    /// artifact tokens with different names" ([CR 201.2b]): "Those objects have different names
    /// only if each of them has at least one name and no two objects in that group have a name
    /// in common." Only a sacrifice in an activated ability's cost has it
    /// ([`CostPart::sacrifice_different_names`]).
    ///
    /// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
    DifferentNames(u8),
    /// Exactly this many, all with the same name, as Sphinx of the Chimes' "Discard two nonland
    /// cards with the same name" ([CR 201.2a]): "Two or more objects have the same name if they
    /// have at least one name in common". Only a discard of two cards in an activated ability's
    /// cost has it ([`CostPart::discard_same_name`]).
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    SameName(u8),
    /// Exactly this many, with one color that all of them have, as Illuminated Folio's "Reveal two
    /// cards from your hand that share a color" ([CR 105.2]): "An object can be one or more of the
    /// five colors, or it can be no color at all." A multicolored card shares any of its colors, and
    /// a colorless one shares none. Only a reveal of cards from the hand in an activated ability's
    /// cost has it ([`CostPart::reveal_sharing_color`]).
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    SharedColor(u8),
    /// Exactly this many, all with one creature type in common, as Weight of Conscience's "Tap two
    /// untapped creatures you control that share a creature type". One with changeling has every
    /// creature type (see CR 702.73a), and one with no creature type shares none. Only a tap of two
    /// permanents in an activated ability's cost has it
    /// ([`CostPart::tap_sharing_creature_type`]).
    SharedCreatureType(u8),
    /// Exactly this many, all with one card type in common, as the craft materials "two that share a
    /// card type" ([CR 205.2b]): "Some objects have more than one card type (for example, an
    /// artifact creature). Such objects satisfy the criteria for any effect that applies to any of
    /// their card types." So an artifact creature shares a type with an artifact and with a
    /// creature. Only [`Chosen::sharing_card_type`] has it, for two or more. Eye of Ojer Taq.
    ///
    /// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
    SharedCardType(u8),
    /// Every one there is, none included, as Soulblast's "As an additional cost to cast this
    /// spell, sacrifice all creatures you control." There is nothing to choose, and with none
    /// the cost is paid ([CR 601.2h]). Only a spell's sacrifice has it
    /// ([`CostPart::sacrifice_all`]).
    ///
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    All,
    /// Half of the matching permanents the payer controls, rounded up, as Tectonic Split's
    /// "sacrifice half the lands you control, rounded up" ([CR 107.1a]): "If a spell or ability
    /// could generate a fractional number, the spell or ability will tell you whether to round up
    /// or down." They are counted once, as the total cost is determined ([CR 601.2f]): "Then the
    /// resulting total cost becomes “locked in.”" So a land that a mana ability sacrifices
    /// afterwards counts toward the half and can't pay it, and with no land none is sacrificed. A
    /// permanent that can't be sacrificed counts too. The spell keeps the number as its X. Only a
    /// spell's sacrifice has it ([`CostPart::sacrifice_half_up`]).
    ///
    /// [CR 107.1a]: https://yawgatog.com/resources/magic-rules/#R1071a
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    HalfUp,
    /// As many as this amount: "Exile cards from your graveyard equal to the number of
    /// opponents you have" (Araumi of the Dead Tide). It is read as the cost is paid
    /// ([CR 601.2f]). A card the ability targets may be one of them, and the target is then
    /// illegal as the ability resolves. Only an exile from a graveyard in an activated
    /// ability's cost has it
    /// ([`CostPart::exile_counted_from_graveyard`]).
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    CountOf(&'static crate::Amount),
}

impl Measure {
    /// The most filters a [`Measure::EachOf`] has. The rules look at every set of them, which is
    /// fifteen for four.
    pub const MOST_OF_EACH: usize = 4;
}

impl Chosen {
    /// Craft's materials ([`Chosen::materials`]) that are one object for each of `filters`
    /// ([`Measure::EachOf`]): "a Dinosaur, a Merfolk, a Pirate, and a Vampire".
    pub const fn materials_of_each(filters: &'static [Filter]) -> Chosen {
        Chosen::materials(Filter::AnyOf(filters), Measure::EachOf(filters))
    }

    /// Craft's materials ([`Chosen::materials`]) that are any `count` objects with one card type in
    /// common ([`Measure::SharedCardType`]): "Choose exactly this many materials sharing a card
    /// type". Each is read where it is as it is chosen, so a permanent that an effect has made a
    /// creature shares that type with a creature card in the graveyard.
    pub const fn sharing_card_type(count: u8) -> Chosen {
        assert!(count >= 2, "one object shares its card type with nothing");
        Chosen::materials(Filter::Any, Measure::SharedCardType(count))
    }
}

impl CostPart {
    /// "Sacrifice a Swamp and a Forest": one permanent for each of `filters`
    /// ([`Measure::EachOf`]), sacrificed together. A permanent that two of them accept stands for
    /// one, so two lands that are each a Swamp and a Forest pay it and one does not. Only an
    /// activated ability's cost has it. Jarad, Golgari Lich Lord.
    pub const fn sacrifice_one_of_each(filters: &'static [Filter]) -> CostPart {
        assert!(
            2 <= filters.len() && filters.len() <= Measure::MOST_OF_EACH,
            "the rules match permanents to two to four kinds"
        );
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::AnyOf(filters),
                other: false,
                measure: Measure::EachOf(filters),
            },
        )
    }

    /// "Sacrifice any number of [filter]s", none if the player likes, sacrificed together: Corpse
    /// Cobble's "As an additional cost to cast this spell, sacrifice any number of creatures." The
    /// spell's effect reads their powers as [`crate::PaidAmount::TotalPowerPaid`], or how many there were
    /// as [`crate::Amount::Count`] of [`Objects::Paid`]: Devouring Greed's "for each Spirit
    /// sacrificed this way".
    pub const fn sacrifice_any_number(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::AtLeast(0),
            },
        )
    }

    /// "Sacrifice all [filter]s you control" ([`Measure::All`]), as an additional cost to cast a
    /// spell or in an activated ability's cost: every one of them, sacrificed together, the
    /// ability's own permanent among them. A spell's effect reads their powers as
    /// [`crate::PaidAmount::TotalPowerPaid`]. Soulblast, Tomb of Urami.
    pub const fn sacrifice_all(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::All,
            },
        )
    }

    /// "Sacrifice half the [filter]s you control, rounded up" ([`Measure::HalfUp`]), as an
    /// additional cost to cast a spell. The caster chooses which, and they are sacrificed together.
    /// Tectonic Split.
    pub const fn sacrifice_half_up(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::HalfUp,
            },
        )
    }

    /// The objects that "half, rounded up" counts, if it is a part measured so
    /// ([`Measure::HalfUp`]).
    #[inline]
    pub const fn halved(&self) -> Option<&Chosen> {
        if let CostPart::Chosen(_, chosen) = self
            && matches!(chosen.measure, Measure::HalfUp)
        {
            Some(chosen)
        } else {
            None
        }
    }

    /// Whether it takes as many objects as the X that its spell keeps on the stack: an X its caster
    /// announced ([`CostPart::moves_x_objects`]) or a half counted for them ([`Measure::HalfUp`]).
    #[inline]
    pub const fn moves_kept_x(&self) -> bool {
        self.moves_x_objects() || self.halved().is_some()
    }

    /// "Tap any number of untapped [filter]s you control", none if the player likes, tapped
    /// together: Burn at the Stake's "As an additional cost to cast this spell, tap any number of
    /// untapped creatures you control." The spell's effect counts them as
    /// [`crate::Amount::Count`] of [`Objects::Paid`]. Only a spell's cost has it. One that came
    /// under its controller's control this turn may be tapped, since the cost has no tap symbol
    /// of that creature's (see [CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)).
    pub const fn tap_any_number(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::AtLeast(0),
            },
        )
    }

    /// "Sacrifice up to N [filter]s", none if the player likes, sacrificed together: Baba
    /// Lysaga's "Sacrifice up to three permanents". The effect counts the card types among them,
    /// [`crate::Amount::CardTypesAmong`] of [`Objects::Paid`].
    pub const fn sacrifice_up_to(filter: Filter, n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::UpTo(n),
            },
        )
    }

    /// "... and any number of other [filter]s", none if the player likes, beside
    /// [`CostPart::SACRIFICE`] in an activated ability's cost: Emrakul's Evangel's "Sacrifice this
    /// creature and any number of other non-Eldrazi creatures". All of them are sacrificed
    /// together, and the effect counts them, the source among them, as [`crate::Amount::Count`]
    /// of [`Objects::Paid`].
    pub const fn sacrifice_any_number_of_others(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: true,
                measure: Measure::AtLeast(0),
            },
        )
    }

    /// "Exile N or more [filter]s from your graveyard", as many as the player likes, exiled
    /// together: Corpseweft's "Exile one or more creature cards from your graveyard". The effect
    /// counts them as [`crate::Amount::Count`] of [`Objects::Paid`]. Only an activated ability's
    /// cost has it.
    pub const fn exile_at_least_from_graveyard(filter: Filter, n: u8) -> CostPart {
        assert!(n > 0, "a cost of one or more takes at least one");
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter,
                other: false,
                measure: Measure::AtLeast(n),
            },
        )
    }

    /// "Exile cards from your graveyard equal to [amount]" ([`Measure::CountOf`]).
    pub const fn exile_counted_from_graveyard(
        filter: Filter,
        amount: &'static crate::Amount,
    ) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter,
                other: false,
                measure: Measure::CountOf(amount),
            },
        )
    }

    /// "Exile one or more other [filter] with total mana value X"
    /// ([`Measure::TotalManaValueX`]), permanents of the player paying, never the one the cost
    /// is on.
    pub const fn exile_other_with_total_mana_value_x(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: true,
                measure: Measure::TotalManaValueX,
            },
        )
    }
}
