//! What the mana a mana ability makes may be spent on ([`ManaRestriction`]).

use crate::continuous::{Duration, Modification, RuleChange};
use crate::counter::CounterKind;
use crate::effect::Amount;
use crate::filter::Filter;
use crate::ids::ZoneSet;
use crate::index::AbilityIx;

/// What the mana a mana ability makes may be spent on, and what it does to the spell it pays
/// for ([CR 106.6]): "Some spells or abilities that produce mana restrict how that mana can be
/// spent, have an additional effect that affects the spell or ability that mana is spent on,
/// ... This doesn't affect the mana's type." "Spend this mana only to cast a creature spell
/// of the chosen type, and that spell can't be countered" is the creature spells, of the
/// chosen type, with "can't be countered" as the rider.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[derive(Clone, Copy, Debug)]
pub struct ManaRestriction {
    /// The spells it may be spent to cast, read of each spell's own characteristics. A value
    /// the mana's source chose as it entered ([`Filter::Chosen`]) is remembered with the mana
    /// as it is made, as the source may be gone by the time the mana is spent: Cavern of Souls'
    /// "creature spell of the chosen type". [`Filter::AnyOf`] of nothing accepts no spell:
    /// Steelswarm Operator's "Spend this mana only to activate abilities of artifact sources."
    pub cast: Filter,
    /// The zones those spells may be cast from ([`ZoneSet::ALL`] where the card names none):
    /// "Spend this mana only to cast spells from exile." A spell is cast from the zone its card
    /// was in before it moved to the stack ([CR 601.2a]): "To propose the casting of a spell, a
    /// player first moves that card ... from where it is to the stack." Interdimensional Web
    /// Watch.
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    pub from: ZoneSet,
    /// What else it may pay for, besides casting the spells `cast` accepts.
    pub also: AlsoPays,
    /// What it does to the spell it is spent on, or to nothing of an ability or another cost.
    pub rider: Option<Rider>,
}

/// "Spend this mana only to cast spells.", of the mana that a player gets from lands they don't
/// control ([`crate::Governed::TapOthersLandsForMana`]). One value for the program, so that a game
/// numbers it once.
pub static CASTS_SPELLS_ONLY: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

impl ManaRestriction {
    /// "This mana can't be spent to pay generic mana costs."
    /// ([`AlsoPays::EverythingButGeneric`]).
    pub const NO_GENERIC: ManaRestriction = ManaRestriction {
        cast: Filter::Any,
        from: ZoneSet::ALL,
        also: AlsoPays::EverythingButGeneric,
        rider: None,
    };

    /// "Spend this mana only to pay cumulative upkeep costs." ([`AlsoPays::CumulativeUpkeep`]).
    pub const CUMULATIVE_UPKEEP: ManaRestriction = ManaRestriction {
        cast: Filter::AnyOf(&[]),
        from: ZoneSet::ALL,
        also: AlsoPays::CumulativeUpkeep,
        rider: None,
    };

    /// "Spend this mana only to cast the last card exiled with this artifact."
    /// ([`AlsoPays::LastExiledWithThis`]).
    pub const LAST_EXILED: ManaRestriction = ManaRestriction {
        cast: Filter::AnyOf(&[]),
        from: ZoneSet::ALL,
        also: AlsoPays::LastExiledWithThis,
        rider: None,
    };

    /// "Spend this mana only to cast monocolored spells of that color", where the mana is of the
    /// color its source chose as it entered. "A monocolored object is exactly one of the five
    /// colors" ([CR 105.2a]), so a multicolored spell that has the color is refused.
    ///
    /// [CR 105.2a]: https://yawgatog.com/resources/magic-rules/#R1052a
    pub const fn chosen_monocolor() -> ManaRestriction {
        ManaRestriction {
            cast: Filter::All(&[
                Filter::ColorCount(1),
                Filter::Chosen(crate::ChosenKind::Color),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }
    }

    /// Whether the mana may be spent on anything and does nothing itself to what it is spent on:
    /// an ability of its source only asks which spells were cast with it
    /// ([`Rider::WheneverCast`]). The text of such a mana ability is "{T}: Add {U}" alone.
    pub fn only_asked_about(&self) -> bool {
        matches!(self.rider, Some(Rider::WheneverCast { .. }))
            && self.also == AlsoPays::Everything
            && self.cast == Filter::Any
            && self.from == ZoneSet::ALL
    }
}

/// What mana does to the spell it is spent on ([CR 106.6]): "Some spells or abilities that
/// produce mana restrict how that mana can be spent, have an additional effect that affects the
/// spell or ability that mana is spent on, or create a delayed triggered ability (see rule
/// 603.7a) that triggers when that mana is spent." Each mana spent does it once ([CR 106.6a]):
/// "If the spell or ability creates a continuous effect or replacement effect if the mana is
/// spent, a separate effect is created once for each mana produced."
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
/// [CR 106.6a]: https://yawgatog.com/resources/magic-rules/#R1066a
#[derive(Clone, Copy, Debug)]
pub enum Rider {
    /// A rule change on that spell, for as long as it is on the stack: "and that spell can't be
    /// countered" (Cavern of Souls).
    Rule(&'static RuleChange),
    /// [`Rider::Rule`] for the spells `spells` accepts as the mana is spent, of mana that pays for
    /// other things too: "If that mana is spent on an instant or sorcery spell, that spell can't be
    /// countered." (Boseiju, Who Shelters All).
    RuleFor {
        spells: Filter,
        rule: &'static RuleChange,
    },
    /// A continuous effect on that spell and on the permanent it becomes, if `spells` accepts the
    /// spell as the mana is spent: "If that mana is spent on a Dragon creature spell, it gains
    /// haste until end of turn." (Carnelian Orb of Dragonkind).
    Gains {
        spells: Filter,
        modifications: &'static [Modification],
        duration: Duration,
    },
    /// The face's own ability `ability`, written with [`crate::Trigger::REFLEXIVE`], triggers on
    /// that spell if `spells` accepts it: "When that mana is spent to cast a red instant or
    /// sorcery spell, copy that spell and you may choose new targets for the copy."
    /// (Pyromancer's Goggles). The ability finds the spell as [`crate::Objects::TriggeredOn`].
    Triggers { spells: Filter, ability: AbilityIx },
    /// [`Rider::Triggers`] for the turn the mana is made in: "When you spend this mana to cast an
    /// Aura spell this turn, ..." (The Unluckiest Planeswalker). Mana that some effect keeps into
    /// the next turn, as Upwelling does, no longer triggers anything. The mana pays for anything
    /// ([`AlsoPays::Everything`], every spell from every zone), so then it is mana like any other.
    TriggersThisTurn { spells: Filter, ability: AbilityIx },
    /// "Whenever you cast [spells] using mana produced by [this permanent], ...": the face's own
    /// ability `ability`, written with [`crate::Trigger::REFLEXIVE`], triggers once for each such
    /// spell, however much of the mana was spent on it ([CR 603.2c]): "An ability triggers only
    /// once each time its trigger event occurs." It is no delayed ability that the mana makes, as
    /// [`Rider::Triggers`] is, but one the permanent has, so it triggers only while its
    /// controller, who cast the spell, still controls that permanent and it still has the ability.
    /// Mana that the permanent made with another mana ability, as one that Chromatic Lantern gives
    /// it, is mana it produced too, so the ability triggers for that mana as well.
    /// The ability finds the spell as [`crate::Objects::TriggeredOn`]. The Myriad Pools, Barracks
    /// of the Thousand.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    WheneverCast { spells: Filter, ability: AbilityIx },
    /// "When spent to cast or activate, copy that spell or nonmana ability": the face's own ability
    /// `ability`, written with [`crate::Trigger::REFLEXIVE`], triggers on any spell or activated
    /// ability that the mana is spent on, which the ability finds as
    /// [`crate::Objects::TriggeredOn`]. "When you spend this mana to cast a spell or activate an
    /// ability, copy that spell or ability." It is a delayed triggered ability that the mana makes,
    /// as [`Rider::Triggers`] is. A mana ability can't be copied ([CR 605.3b]): "An activated mana
    /// ability doesn't go on the stack". So the ability doesn't trigger for one. Sunken Palace.
    ///
    /// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
    CopyPaidAction { ability: AbilityIx },
    /// "You may exile the qualifying resolving spell linked to this mana source": the face's own
    /// ability `ability`, written with [`crate::Trigger::REFLEXIVE`], triggers on a spell that
    /// `spells` accepts, as with [`Rider::Triggers`], and carries out
    /// [`crate::StackEffect::MayExileLinkedAsResolves`]. The mana remembers the very permanent that
    /// made it, which the exiled card is then linked to ([CR 607.2a]): another permanent of the
    /// same card, or this one after it has left and returned, doesn't find the card. Forger's
    /// Foundry.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    OfferExileOnResolution { spells: Filter, ability: AbilityIx },
    /// "If that mana is spent on a multicolored creature spell, that creature enters with an
    /// additional +1/+1 counter on it." (Guildmages' Forum): the permanent the spell becomes
    /// enters with `amount` additional `counter` counters on it if `spells` accepts the spell as
    /// the mana is spent. Each mana spent gives its own counters ([CR 106.6a], [CR 614.1c]).
    ///
    /// [CR 106.6a]: https://yawgatog.com/resources/magic-rules/#R1066a
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    EntersWithCounters {
        spells: Filter,
        counter: CounterKind,
        amount: u8,
    },
    /// [`Rider::EntersWithCounters`] with a number that is read as the permanent enters: "If you
    /// spend this mana to cast your commander, it enters with a number of additional +1/+1
    /// counters on it equal to the number of times it's been cast from the command zone this
    /// game." (Opal Palace). The spell is [`crate::Objects::This`] in `amount`, so the cast that
    /// the mana paid for is counted too.
    EntersWithCountersBy {
        spells: Filter,
        counter: CounterKind,
        amount: &'static Amount,
    },
}

impl Rider {
    /// The rule change it starts on the spell, for a rider that changes a rule.
    pub const fn rule(self) -> Option<&'static RuleChange> {
        match self {
            Rider::Rule(rule) | Rider::RuleFor { rule, .. } => Some(rule),
            Rider::Gains { .. }
            | Rider::Triggers { .. }
            | Rider::TriggersThisTurn { .. }
            | Rider::WheneverCast { .. }
            | Rider::CopyPaidAction { .. }
            | Rider::OfferExileOnResolution { .. }
            | Rider::EntersWithCounters { .. }
            | Rider::EntersWithCountersBy { .. } => None,
        }
    }

    /// The face's own ability that triggers as the mana is spent, or as a spell is cast with it.
    pub const fn triggers(self) -> Option<AbilityIx> {
        match self {
            Rider::Triggers { ability, .. }
            | Rider::TriggersThisTurn { ability, .. }
            | Rider::WheneverCast { ability, .. }
            | Rider::CopyPaidAction { ability }
            | Rider::OfferExileOnResolution { ability, .. } => Some(ability),
            Rider::Rule(_)
            | Rider::RuleFor { .. }
            | Rider::Gains { .. }
            | Rider::EntersWithCounters { .. }
            | Rider::EntersWithCountersBy { .. } => None,
        }
    }

    /// The spells it does something to, for a rider that names them.
    pub const fn spells(self) -> Option<Filter> {
        match self {
            Rider::Rule(_) | Rider::CopyPaidAction { .. } => None,
            Rider::RuleFor { spells, .. }
            | Rider::Gains { spells, .. }
            | Rider::Triggers { spells, .. }
            | Rider::TriggersThisTurn { spells, .. }
            | Rider::WheneverCast { spells, .. }
            | Rider::OfferExileOnResolution { spells, .. }
            | Rider::EntersWithCounters { spells, .. }
            | Rider::EntersWithCountersBy { spells, .. } => Some(spells),
        }
    }
}

/// What mana under a [`ManaRestriction`] may pay for besides casting the spells its `cast`
/// accepts ([CR 106.6]): "Some spells or abilities that produce mana restrict how that mana can
/// be spent".
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlsoPays {
    /// Nothing else: "Spend this mana only to cast a creature spell." (Abundant Countryside,
    /// Cavern of Souls).
    Nothing,
    /// The activated abilities of the permanents the filter accepts, read of each permanent's
    /// characteristics as it is: "or activate abilities of colorless Eldrazi" (Eldrazi
    /// Temple). A card that is not on the battlefield is no permanent, so the mana pays for none
    /// of its abilities.
    AbilitiesOf(&'static Filter),
    /// The activated abilities of the sources the filter accepts, in any zone: "or activate an
    /// ability of an Ally source" (Jasmine Dragon Tea Shop). A source need not be a permanent
    /// ([CR 113.7]): "The source of an ability is the object that generated it." So the mana pays
    /// for the ability of a card in a hand or a graveyard too, such as cycling, where
    /// [`AlsoPays::AbilitiesOf`] pays only for a permanent's.
    ///
    /// [CR 113.7]: https://yawgatog.com/resources/magic-rules/#R1137
    AbilitiesOfSources(&'static Filter),
    /// Everything but casting a spell `cast` rejects: "This mana can't be spent to cast a
    /// nonartifact spell." (the Powerstone token, The Mightstone and Weakstone). The mana pays
    /// for an activated ability of an object in any zone, such as cycling, and for a cost an
    /// effect or rule asks for, such as ward's or "unless that player pays".
    Everything,
    /// The equip abilities of any permanent (see CR 702.6a), as Freya Crescent's "Spend this
    /// mana only to cast an Equipment spell or activate an equip ability." says.
    EquipAbilities,
    /// The power-up abilities of any permanent (see CR 702.193a), whatever each costs: Quinjet
    /// Technician's "Spend this mana only to activate power-up abilities.", whose `cast` accepts
    /// no spell.
    PowerUp,
    /// The level abilities of any Class ([CR 717.2c]): "The phrase “to gain a Class level” means
    /// “to activate an ability indicated by a class level bar.”" Sorcerer Class's "Spend this mana
    /// only to cast an instant or sorcery spell or to gain a Class level."
    ///
    /// [CR 717.2c]: https://yawgatog.com/resources/magic-rules/#R7172c
    ClassLevel,
    /// Paying a disturb cost to cast a spell (see CR 702.146a): Unblinking Observer's "Spend this
    /// mana only to pay a disturb cost or cast an instant or sorcery spell."
    Disturb,
    /// The cumulative upkeep costs of any permanent (see CR 702.24a), as Adarkar Unicorn's "Spend
    /// this mana only to pay cumulative upkeep costs.", whose `cast` accepts no spell. The mana pays
    /// any part of such a cost, generic or colored, whether the permanent prints the ability or was
    /// given it.
    CumulativeUpkeep,
    /// Casting one card: "Spend this mana only to cast the last card exiled with this artifact.",
    /// whose `cast` accepts no spell. Which card that is, is fixed as the mana is made, for as long as
    /// the card stays in exile ([CR 400.7]): "An object that moves from one zone to another becomes
    /// a new object with no memory of, or relation to, its previous existence." The mana pays any
    /// part of that spell's cost, additional costs too. Ice Cauldron.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    LastExiledWithThis,
    /// The costs of some special actions (see CR 116.2): unlocking a door of a Room, turning a
    /// face-down permanent or creature face up, whichever cost does so or only for a morph cost or a
    /// manifested creature's mana cost, foretelling a card, or several of these. Smoky Lounge's "Spend this
    /// mana only to cast Room spells and unlock doors.", Tin Street Gossip's "Spend this mana
    /// only to cast face-down spells or to turn creatures face up." and Overgrown Zealot's "Spend
    /// this mana only to turn permanents face up.", whose `cast` accepts no spell.
    SpecialActions(ActionSet),
    /// Any cost with an {X} symbol in it: "Spend this mana only on costs that contain {X}."
    /// (Rosheen, Roaring Prophet). That is the cost of a spell whose mana cost, additional cost
    /// or alternative cost being paid has {X}, of an activated ability whose cost has it, and a
    /// cost with it that an effect asks for. The mana pays for any part of such a cost, and X
    /// may be 0. A spell cast without paying its mana cost has none of its mana cost's {X} in
    /// what is paid ([CR 107.3b]): "the only legal choice for X is 0".
    ///
    /// [CR 107.3b]: https://yawgatog.com/resources/magic-rules/#R1073b
    CostsWithX,
    /// Also pays for activating an ability of a permanent matching this filter, or for any cost
    /// containing a colorless mana symbol ([CR 106.6], [CR 107.4c]).
    ///
    /// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
    /// [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
    AbilitiesOrColorlessCost(&'static Filter),
    /// Everything, but only the colored part of a cost: "This mana can't be spent to pay generic
    /// mana costs." (Jegantha, the Wellspring). It pays colored and hybrid symbols, and a
    /// monocolored hybrid symbol such as {2/W} by its color, not by its two generic mana. A cost of
    /// {X} is generic mana (see CR 107.3a). The mana solver reads it of a mana ability that adds
    /// several terms of mana ([`crate::Ability::product`]).
    EverythingButGeneric,
}

/// Special actions that cost mana (see CR 116.2), a bit for each: those that
/// [`AlsoPays::SpecialActions`] lets some restricted mana pay for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionSet(u8);

impl ActionSet {
    /// Paying the unlock cost of a door (see CR 116.2m).
    pub const UNLOCK_DOOR: ActionSet = ActionSet(1);
    /// Paying to turn a face-down permanent face up (see CR 116.2b).
    pub const TURN_FACE_UP: ActionSet = ActionSet(1 << 1);
    /// Paying to turn a face-down creature face up (see CR 116.2b), and no other permanent: a
    /// face-down permanent may be a land and no creature, as one that Imprisoned in the Moon
    /// enchants is.
    pub const TURN_CREATURE_FACE_UP: ActionSet = ActionSet(1 << 2);
    /// Paying {2} to foretell a card from a hand (see CR 116.2h), and not the foretell cost, which
    /// casting the spell pays: "Spend this mana only to foretell cards or cast spells that have
    /// foretell." Karfell Harbinger and Niko Defies Destiny.
    pub const FORETELL: ActionSet = ActionSet(1 << 3);
    /// Paying a morph cost to turn a face-down permanent face up: "or pay a morph cost" (Qarsi
    /// Deceiver). A megamorph cost is one ([CR 702.37b]): "A megamorph cost is a morph cost." A
    /// disguise cost is none, and neither is a mana cost that equals no morph cost.
    ///
    /// [CR 702.37b]: https://yawgatog.com/resources/magic-rules/#R70237b
    pub const MORPH_COST: ActionSet = ActionSet(1 << 4);
    /// Paying its card's mana cost to turn a manifested creature face up (see CR 701.40b), and
    /// not a cloaked one: "pay a mana cost to turn a manifested creature face up" (Qarsi
    /// Deceiver).
    pub const MANIFEST_MANA_COST: ActionSet = ActionSet(1 << 5);
    /// No action: what a special action that no mana names answers to.
    pub const NONE: ActionSet = ActionSet(0);

    /// The actions of either set.
    #[must_use]
    pub const fn union(self, other: ActionSet) -> ActionSet {
        ActionSet(self.0 | other.0)
    }

    /// Whether every action of `other` is one of these.
    pub const fn contains(self, other: ActionSet) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether some action of `other` is one of these.
    pub const fn intersects(self, other: ActionSet) -> bool {
        self.0 & other.0 != 0
    }
}

impl AlsoPays {
    /// The filter on the sources whose activated abilities the mana pays for, for a restriction
    /// that names them.
    pub const fn ability_sources(self) -> Option<&'static Filter> {
        match self {
            AlsoPays::AbilitiesOf(filter)
            | AlsoPays::AbilitiesOfSources(filter)
            | AlsoPays::AbilitiesOrColorlessCost(filter) => Some(filter),
            AlsoPays::Nothing
            | AlsoPays::Everything
            | AlsoPays::EquipAbilities
            | AlsoPays::PowerUp
            | AlsoPays::ClassLevel
            | AlsoPays::Disturb
            | AlsoPays::CumulativeUpkeep
            | AlsoPays::LastExiledWithThis
            | AlsoPays::SpecialActions(_)
            | AlsoPays::CostsWithX
            | AlsoPays::EverythingButGeneric => None,
        }
    }

    /// Whether the mana pays for everything but the spells its restriction's `cast` rejects, in
    /// whole or but for generic mana.
    pub const fn pays_everything(self) -> bool {
        matches!(self, AlsoPays::Everything | AlsoPays::EverythingButGeneric)
    }

    /// Whether the mana pays for some activated abilities, for some special actions or for
    /// cumulative upkeep, which the game says of each such payment.
    pub const fn pays_abilities(self) -> bool {
        match self {
            AlsoPays::AbilitiesOf(_)
            | AlsoPays::AbilitiesOfSources(_)
            | AlsoPays::AbilitiesOrColorlessCost(_)
            | AlsoPays::EquipAbilities
            | AlsoPays::PowerUp
            | AlsoPays::ClassLevel
            | AlsoPays::CumulativeUpkeep
            | AlsoPays::SpecialActions(_) => true,
            AlsoPays::Nothing
            | AlsoPays::Disturb
            | AlsoPays::LastExiledWithThis
            | AlsoPays::Everything
            | AlsoPays::CostsWithX
            | AlsoPays::EverythingButGeneric => false,
        }
    }
}
