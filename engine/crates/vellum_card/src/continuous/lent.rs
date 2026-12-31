//! What a lending effect gives and takes: which abilities, and from which cards
//! ([`super::Modification::Lend`]).

use crate::Types;
use crate::characteristics::Keywords;
use crate::filter::Filter;

impl super::Modification {
    /// "Has all loyalty abilities of all other planeswalkers on the battlefield".
    /// The layer order of [`LentFrom::Battlefield`] breaks dependency loops
    /// (see [CR 613.1f], [CR 606.2]).
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    /// [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
    pub const ALL_OTHER_PLANESWALKER_LOYALTY_ABILITIES: Self = Self::Lend(&Lent {
        from: LentFrom::Battlefield(Filter::All(&[Filter::Types(Types::PLANESWALKER)])),
        which: Lends::Loyalty,
    });
}

/// Which abilities a lending effect ([`super::Modification::Lend`]) gives to the affected
/// permanents and which cards they come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Lent {
    /// Which cards lend their abilities.
    pub from: LentFrom,
    /// Which abilities of each lending card are lent.
    pub which: Lends,
}

/// Which cards a lending effect ([`Lent`]) takes abilities from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LentFrom {
    /// The cards exiled with the permanent the lending static ability is on (see [CR 607.2a])
    /// that the filter accepts.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExiledWithThis(Filter),
    /// The cards in all graveyards that the filter accepts.
    Graveyards(Filter),
    /// The cards in exile that the filter accepts (Rex, Cyber-Hound).
    Exile(Filter),
    /// The permanents on the battlefield that the filter accepts, read for the controller of the
    /// lender: "creatures you control that don't have the same name as this creature", as Marvin,
    /// Murderous Mimic says. The filter may compare names with the lender
    /// ([`Filter::SameNameAs`] of [`crate::Objects::This`]). Each lends the abilities it has, its
    /// own and those other effects gave it, those it was itself lent among them: an effect that
    /// lends what another one lends depends on it and applies after it (see CR 613.8a). Two that
    /// lend to each other form a loop and apply in timestamp order ([CR 613.8b]), so only the
    /// later has what the earlier was lent: "If several dependent effects form a dependency
    /// loop, then this rule is ignored and the effects in the dependency loop are applied in
    /// timestamp order."
    ///
    /// [CR 613.8b]: https://yawgatog.com/resources/magic-rules/#R6138b
    Battlefield(Filter),
    /// The card last chosen for the permanent the lending static ability is on
    /// ([`crate::Effect::ChooseFor`]), while it is in exile: "the last chosen card", as Koh,
    /// the Face Stealer says.
    LastChosen,
    /// The top card of the lender's controller's library if it matches the filter, as Conspicuous
    /// Snoop's "As long as the top card of your library is a Goblin card, this creature has all
    /// activated abilities of that card." The card lends only while every player knows it, and
    /// nothing while a spell is being cast from that library ([CR 401.5]): "If the top card of the
    /// player's library changes while a spell is being cast, the new top card won’t be revealed
    /// and can’t be looked at until the spell becomes cast (see rule 601.2i)."
    ///
    /// [CR 401.5]: https://yawgatog.com/resources/magic-rules/#R4015
    LibraryTop(Filter),
    /// The permanent chosen as this entered, while it remains on the battlefield
    /// (see CR 607.2d). As with [`Self::Battlefield`], it lends on what it was itself lent.
    ChosenPermanent,
    /// Creature keywords recorded when this spell paid by delving: "If a creature card with
    /// flying was exiled with this creature's delve ability, this creature has flying", as
    /// Soulflayer says. The permanent keeps what the cards printed as they were exiled, so a card
    /// that leaves exile later changes nothing ([CR 400.7d]): "An ability of a permanent can
    /// reference information about the spell that became that permanent as it resolved,
    /// including what costs were paid to cast that spell". Only
    /// [`super::Modification::BorrowKeywords`] takes from it, and only
    /// [`Self::DELVE_KEYWORDS`].
    ///
    /// [CR 400.7d]: https://yawgatog.com/resources/magic-rules/#R4007d
    DelvePayment,
    /// The creature cards that the lender's controller removed from the draft before the game, as
    /// the game's setup says: "If you removed a creature card with flying from the draft with cards
    /// named Animus of Predation, this creature has flying." They are in no zone of the game, so
    /// each keyword is the one its card prints, and none in a game with no draft. Only
    /// [`super::Modification::BorrowKeywords`] takes from it.
    RemovedFromDraft(&'static str),
    /// The card that the resolving delayed ability triggered on the casting of: "When you cast it
    /// this turn, this creature gains all activated abilities of that card until end of turn", as
    /// Havengul Lich says. The effect keeps which card it was as it begins and lends what the
    /// card's front face prints, as the card had it before it was cast, so the abilities stay
    /// though the spell or the permanent it becomes leaves ([CR 611.2a]): "A continuous effect
    /// generated by the resolution of a spell or ability lasts as long as stated by the spell or
    /// ability creating it". Only a resolving [`crate::Effect::Modify`] takes from it.
    ///
    /// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
    Carried,
    /// The permanent this ability targeted: "This creature gains all activated abilities of target
    /// creature until end of turn." The effect settles, as it begins, on the activated abilities
    /// that permanent has then, those other effects gave it among them and those it lost not
    /// ([CR 608.2h]), so they stay when it leaves or changes ([CR 611.2a]). Each such effect gives
    /// abilities of its own, with their own activation limits. Only a resolving
    /// [`crate::Effect::Modify`] takes from it, for its own permanent (Quicksilver Elemental) or for
    /// each permanent on the battlefield that a filter accepts then (Grell Philosopher).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    /// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
    Target(crate::SpecIx),
}

impl LentFrom {
    /// "Target creature", of an ability's first target ([`Self::Target`]).
    pub const TARGET: Self = LentFrom::Target(crate::SpecIx::new(0));

    /// The keywords a spell can record of the creature cards its delve exiles
    /// ([`Self::DelvePayment`]): the eleven Soulflayer names, with every "hexproof from
    /// [quality]" (see CR 702.11e).
    pub const DELVE_KEYWORDS: Keywords = Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::DOUBLE_STRIKE)
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::HASTE)
        .union(Keywords::HEXPROOF_FAMILY)
        .union(Keywords::INDESTRUCTIBLE)
        .union(Keywords::LIFELINK)
        .union(Keywords::REACH)
        .union(Keywords::TRAMPLE)
        .union(Keywords::VIGILANCE);

    /// Whether the effect takes the abilities that permanents have now, and so also those that
    /// other effects lent them (see CR 613.8a). Every other one takes those that cards print.
    pub const fn takes_from_permanents(self) -> bool {
        matches!(self, LentFrom::Battlefield(_) | LentFrom::ChosenPermanent)
    }
}

/// Which kinds of abilities of each lending card a lending effect ([`Lent`]) gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lends {
    /// Every activated ability, including activated mana abilities and level up, and no
    /// static or triggered ability.
    Activated,
    /// Every activated ability that is no mana ability: "all activated abilities of lands your
    /// opponents control except mana abilities." The mana ability a basic land type gives a land
    /// ([CR 305.6]) is not lent either. An ability that costs mana is still one unless it makes
    /// mana ([CR 605.1a]). Sharkey, Tyrant of the Shire.
    ///
    /// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    ActivatedNonMana,
    /// Every activated ability, as [`Lends::Activated`] says, and every triggered ability. An
    /// ability that names the card it is printed on means the permanent that has it
    /// ([CR 201.5]): "Text that refers to the object it’s on by name means just that particular
    /// object".
    ///
    /// [CR 201.5]: https://yawgatog.com/resources/magic-rules/#R2015
    ActivatedAndTriggered,
    /// Every triggered ability, and no activated or static ability: Vecna's "all triggered
    /// abilities of the exiled cards" (The Book of Vile Darkness). An ability that names the
    /// card it is printed on means the permanent that has it (see CR 201.5).
    Triggered,
    /// Every activated ability, as [`Lends::Activated`] says, each of which can be activated only
    /// once each turn: Locus of Enlightenment's "has each activated ability of the exiled cards
    /// used to craft it. You may activate each of those abilities only once each turn." Each
    /// ability of each card is limited apart, two copies of one card too. The limit holds beside
    /// one the ability has itself, so the stricter of the two counts ([CR 602.5b]): "If an activated ability has a restriction on its
    /// use (for example, “Activate only once each turn”), the restriction continues to apply to
    /// that object even if its controller changes."
    ///
    /// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
    ActivatedOnceEachTurn,
    /// Every activated ability, as [`Lends::Activated`] says, and mana may be spent as though it
    /// were mana of any color to activate those abilities (see [CR 613.1f], [CR 609.4b]): "this
    /// affects only how the player may pay a cost. It doesn't change that cost, and it doesn't
    /// change what mana was actually spent to pay that cost." Drana and Linvala.
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    ActivatedAnyColor,
    /// Every activated ability, as [`Lends::Activated`] says, and mana of this color may be spent
    /// as though it were mana of any color to activate those abilities, as
    /// [`crate::Governed::SpendColorAsAnyColor`] says of a permanent's own ([CR 609.4b]): "this
    /// affects only how the player may pay a cost." The permission is about the abilities this
    /// effect gave, so it pays for no other ability of the same permanent. Grell Philosopher.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    ActivatedColorAsAny(crate::ManaColor),
    /// As [`Self::ActivatedAnyColor`], except for loyalty abilities (see CR 606.2).
    NonloyaltyAnyColor,
    /// Every loyalty ability (see CR 606.2) of each *other* card that lends: the lender is
    /// never one of its own donors, even if the filter accepts it. It still gets back, from a
    /// donor that borrowed them, the abilities it lent.
    Loyalty,
}

impl Lends {
    /// Whether triggered abilities are lent too.
    pub const fn triggered(self) -> bool {
        matches!(self, Lends::ActivatedAndTriggered | Lends::Triggered)
    }

    /// Whether activated abilities are lent.
    pub const fn activated(self) -> bool {
        !matches!(self, Lends::Triggered)
    }

    /// Whether activated mana abilities are lent too.
    pub const fn mana(self) -> bool {
        // A loyalty ability is never a mana ability (see CR 605.1a).
        !matches!(
            self,
            Lends::ActivatedNonMana | Lends::Triggered | Lends::Loyalty
        )
    }

    /// Whether each ability lent can be activated only once each turn.
    pub const fn once_each_turn(self) -> bool {
        matches!(self, Lends::ActivatedOnceEachTurn)
    }

    /// Which mana may be spent as though it were mana of any color to activate each ability lent,
    /// if any may.
    pub const fn spending(self) -> Option<LentSpending> {
        match self {
            Lends::ActivatedAnyColor | Lends::NonloyaltyAnyColor => Some(LentSpending::AnyMana),
            Lends::ActivatedColorAsAny(color) => Some(LentSpending::Mana(color)),
            Lends::Activated
            | Lends::ActivatedNonMana
            | Lends::ActivatedAndTriggered
            | Lends::Triggered
            | Lends::ActivatedOnceEachTurn
            | Lends::Loyalty => None,
        }
    }
}

/// Which mana a player may spend as though it were mana of any color to activate the abilities
/// that an effect lent ([`Lends::spending`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LentSpending {
    /// "You may spend mana as though it were mana of any color."
    AnyMana,
    /// "You may spend blue mana as though it were mana of any color."
    Mana(crate::ManaColor),
}
