//! [`Filter::Stat`]: an object's mana value, power or toughness compared with a number.

use super::Filter;
use crate::Amount;
use crate::effect::{Comparison, Objects};

/// A number characteristic of an object that a [`Filter::Stat`] reads ([CR 202.3]): "The mana
/// value of an object is a number equal to the total amount of mana in its mana cost,
/// regardless of color." Power and toughness are the numbers of [CR 208.1]: "A creature card
/// has two numbers separated by a slash printed in its lower right corner. The first number is
/// its power (the amount of damage it deals in combat); the second is its toughness".
///
/// A permanent's are its derived ones, after continuous effects ([CR 613.4]); elsewhere they are
/// the face's. A spell on the stack counts the announced X of its mana cost ([CR 202.3e]).
///
/// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
/// [CR 208.1]: https://yawgatog.com/resources/magic-rules/#R2081
/// [CR 613.4]: https://yawgatog.com/resources/magic-rules/#R6134
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stat {
    ManaValue,
    Power,
    Toughness,
    /// "Total power and toughness": the sum of the two, as "creature with total power and
    /// toughness 5 or less" compares it.
    PowerPlusToughness,
    /// Base power, "creatures you control with base power 0": the object's own, as
    /// [`StatValue::BasePower`] defines it (see CR 208.4b). A creature whose power counters or
    /// other effects raise still has the base power it had. It is read of a permanent as it is
    /// now, so only what may name a [`StatValue::BasePower`] says it
    /// ([`Filter::reads_base_pt`]), and no amount does ([`Stat::is_of_a_filter_alone`]).
    BasePower,
    /// Toughness after characteristic-defining and setting effects, before modifiers, counters
    /// or switches (see CR 208.4b). Read of a permanent as it is now ([`Filter::reads_base_pt`]),
    /// and by no amount ([`Stat::is_of_a_filter_alone`]).
    BaseToughness,
    /// Zero for even power, one for odd.
    PowerParity,
}

impl Stat {
    /// Whether only a [`Filter::Stat`] compares it: nothing evaluates the greatest or the total
    /// base power or toughness of several objects, or keeps them for one that has left.
    pub const fn is_of_a_filter_alone(self) -> bool {
        matches!(
            self,
            Stat::BasePower | Stat::BaseToughness | Stat::PowerParity
        )
    }

    /// The number's name: "power", "mana value".
    pub const fn name(self) -> &'static str {
        match self {
            Stat::Power | Stat::PowerParity => "power",
            Stat::Toughness => "toughness",
            Stat::ManaValue => "mana value",
            Stat::PowerPlusToughness => "total power and toughness",
            Stat::BasePower => "base power",
            Stat::BaseToughness => "base toughness",
        }
    }
}

/// What a [`Filter::Stat`] compares the object's number with.
///
/// A filter holds at most one value that is not a [`StatValue::Number`], because its reader
/// passes one evaluated number for it (`check`'s `Malformed::TwoStatValues`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatValue {
    /// A printed number: Disdainful Stroke's "spell with mana value 4 or greater", casualty's
    /// "a creature with power N or greater". A comparison with a negative power uses the
    /// negative number ([CR 107.1b]): "If a calculation or comparison needs to use a negative
    /// value, it does so."
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    Number(i8),
    /// The X of the spell or ability whose target or effect this filter is part of: Thieving
    /// Skydiver's and Repeal's "with mana value X or less" and "with mana value X". Only where
    /// that ability has an X.
    X,
    /// [`StatValue::X`] and this many more: Sidisi, Regent of the Mire's "target creature card
    /// with mana value X plus 1".
    XPlus(u8),
    /// The power of the object the filter is printed on: Arcane Proxy's "with mana value less
    /// than or equal to this creature's power", mentor's "with power less than this creature's
    /// power" ([CR 702.134a]), Guardian Scalelord. The power is read whenever the filter is, so
    /// a target that has stopped passing is illegal as the ability resolves (see [CR 608.2b]);
    /// once the source has left the battlefield, its last known power is used
    /// ([CR 608.2h]). Only the targets and effects of a permanent's ability say it.
    ///
    /// [CR 702.134a]: https://yawgatog.com/resources/magic-rules/#R702134a
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    SourcePower,
    /// The power of the creature that a blocking trigger's event names first: the attacker of
    /// "a creature becomes blocked by a creature with lesser power", the blocker of "a creature
    /// blocks a creature with lesser power" (No Quarter). Only the opposing creature's filter of
    /// such a trigger says it (`check`'s `triggering_power`). The powers are compared once, as
    /// the trigger event happens ([CR 509.3d]), so a later change doesn't matter: this is no
    /// intervening "if" (see [CR 603.4]). A negative power compares as one (see [CR 107.1b]).
    ///
    /// [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    TriggeringPower,
    /// The object's own power: "with toughness greater than its power" (Tapestry Warden). The
    /// object the filter tests answers it, so its reader passes no number for it, and a
    /// negative power compares as one (see [CR 107.1b]).
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    OwnPower,
    /// "The number of these counters on it" ([CR 122.1]), as in Corrosion's "with mana value less than
    /// or equal to the number of rust counters on it". The object the filter tests answers it, so its
    /// reader passes no number for it, and an object with mana value 0 and no such counter passes
    /// that one. Last known information does not answer it.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    OwnCounters(crate::CounterKind),
    /// "the number of cards in its controller's graveyard": evaluated per candidate object from
    /// the card count in that object's controller's graveyard (rechecked on resolution, see
    /// [CR 608.2b]). The object the filter tests answers it, so its reader passes no number for
    /// it. Only targets say it. Drown in the Loch.
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    ControllerGraveyardCount,
    /// The object's own base power: "creatures you control each with power greater than its base
    /// power". See [CR 208.4b]: "These effects see that creature’s characteristics after applying
    /// any characteristic-defining abilities and abilities that set power and/or toughness,
    /// ignoring any effects and counters that modify power and/or toughness without setting them."
    /// A switch leaves it alone too. Only a [`Stat::Power`] is compared with it, for the object the
    /// filter tests as it is now: last known information does not hold it.
    ///
    /// [CR 208.4b]: https://yawgatog.com/resources/magic-rules/#R2084b
    BasePower,
    /// An amount that the filter's reader evaluates and passes in: Chalice of the Void's cast
    /// trigger "a spell with mana value equal to the number of charge counters on this
    /// artifact", Mockingbird's "with mana value less than or equal to the amount of mana spent
    /// to cast this creature", and a prohibition on casting spells with mana value greater
    /// than the number of lands the caster controls. Only a cast trigger's subject, an effect
    /// the interpreter reads, a casting prohibition and a spell cost evaluate it, a rule that a
    /// resolving effect starts about the creatures that can't block, which keeps the number it had
    /// as the effect began ("with power less than or equal to that number"), and a target for
    /// the amounts that `check`'s `Scope::bounds_targets` lists, such as the counters on its
    /// source ("with mana value equal to the number of coin counters on this artifact") and the
    /// life total of the spell's controller ("with power greater than or equal to your life
    /// total").
    ///
    /// "Greater than" a target's power ("all creatures with power greater than target creature's
    /// power", Fell the Mighty) is of the objects an instruction names, and never of a target.
    Amount(&'static Amount),
    /// An odd number: "a source you control with an odd mana value". The object the filter tests
    /// answers it, so its reader passes no number for it. Written with [`Comparison::Equal`]
    /// ([`mana_value_odd`]). Obosh, the Preypiercer.
    Odd,
    /// An even number, which 0 is: "a creature card with an even mana value". Read as
    /// [`StatValue::Odd`] is ([`mana_value_even`]). Gyruda, Doom of Depths.
    Even,
}

impl StatValue {
    /// The amount this reads, if it is one ([`StatValue::Amount`]).
    pub const fn amount(self) -> Option<&'static Amount> {
        if let StatValue::Amount(amount) = self {
            Some(amount)
        } else {
            None
        }
    }

    /// Whether this asks if the number is odd or even, and names no number to compare with.
    pub const fn is_parity(self) -> bool {
        matches!(self, StatValue::Odd | StatValue::Even)
    }
}

impl Filter {
    /// "With [stat] [cmp] [value]": the general constructor of [`Filter::Stat`].
    pub const fn stat(stat: Stat, cmp: Comparison, value: StatValue) -> Filter {
        Filter::Stat { stat, cmp, value }
    }

    /// The card types whose permanents limit the mana value, if this is "with mana value less than or
    /// equal to the number of [lands] you control", of the player who would cast the spell
    /// ([`Amount::casters_permanents`]).
    pub const fn mana_value_at_most_casters(&self) -> Option<crate::Types> {
        if let Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value: StatValue::Amount(amount),
        } = self
        {
            amount.casters_permanents()
        } else {
            None
        }
    }

    /// How many [`Filter::Stat`] values other than [`StatValue::Number`] this filter holds,
    /// itself or through the filters it is made of (`check`'s `Malformed::TwoStatValues`). A
    /// [`Filter::Targets`] counts as one, since its reader passes the source's slot where it
    /// would pass X, and so does a [`Filter::SharesColorWithThis`], whose reader passes the
    /// spell's colors.
    /// [`Filter::SharesCreatureTypeWithThis`] counts as one too, since its reader passes the source's slot where it would pass X.
    /// So does [`Filter::EnchantedByAnother`], whose reader passes the source.
    #[allow(clippy::too_many_lines, reason = "one arm per filter")]
    pub const fn stat_values(&self) -> usize {
        match self {
            Filter::Stat {
                value:
                    StatValue::X
                    | StatValue::XPlus(_)
                    | StatValue::SourcePower
                    | StatValue::TriggeringPower
                    | StatValue::Amount(_),
                ..
            }
            | Filter::Targets { .. }
            | Filter::SharesColorWithThis
            | Filter::EnchantedByAnother
            | Filter::SharesCreatureTypeWithThis => 1,
            Filter::Not(filter) => filter.stat_values(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut total = 0;
                let mut i = 0;
                while i < filters.len() {
                    total += filters[i].stat_values();
                    i += 1;
                }
                total
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::HasRampage
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::Historic
            | Filter::Keywords(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::DealtDamageThisTurn
            | Filter::DealtNoncombatDamageThisTurn
            | Filter::WasCast
            | Filter::CastThisTurnByYou
            | Filter::RepresentedByCard
            | Filter::PaidWithManaFrom(_)
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::HasDealtDamage
            | Filter::HasDealtCombatDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::DealtDamageByMatchingThisTurn(_)
            | Filter::ControlledByDealtCombatDamageBy { .. }
            | Filter::BlockedOrBlockedByMatchingThisTurn(_)
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
            | Filter::AttackedThisCombat
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::Past(_)
            | Filter::ActivatedThisTurn
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedThisTurn
            | Filter::AttackedOrBlockedSinceYourLastUpkeep
            | Filter::WithCounter(_)
            | Filter::CountersAtLeast(..)
            | Filter::Token
            | Filter::Commander
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
            | Filter::SameNameAs(_)
            | Filter::SameNameAsSplicedOnto(_)
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::SharesColorWithObjects(_)
            | Filter::SharesOneOf(..)
            | Filter::CouldBeTargetedBy(_)
            | Filter::TargetedByAbilityOf(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::InCombatWith(..)
            | Filter::AttackingSameAs(_)
            | Filter::OneOf(_)
            | Filter::CreatedWithThis
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::InZone(_)
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayerOrPlaneswalkers(_)
            | Filter::AttackingAlone
            | Filter::AttackingAnotherPlayerThan(_)
            | Filter::AttackingPlayer(_)
            | Filter::ProtectedBy(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::CameUnderControlThisTurn
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::ExiledWithCardsNamed(_)
            | Filter::GraveArrival(_)
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Stickered(_)
            | Filter::Suspected
            | Filter::Prepared
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::GreatestAmong(..)
            | Filter::ControllerControls(_)
            | Filter::ControllerHasAtMost(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
            | Filter::SharesLandTypeWith(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Transformed
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasFreerunning
            | Filter::HasDisguise
            | Filter::HasMadness
            | Filter::HasMorph
            | Filter::HasProtection
            | Filter::HasPartner
            | Filter::HasAwaken
            | Filter::HasMutate
            | Filter::HasCascade
            | Filter::HasDisturb
            | Filter::HasEmbalm
            | Filter::HasEternalize
            | Filter::HasKicker
            | Filter::HasCycling
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasFading
            | Filter::HasCumulativeUpkeep
            | Filter::HasSuspend
            | Filter::CommanderKeyword(_)
            | Filter::HasAdventure
            | Filter::EnchantsCreature
            | Filter::DoubleFaced
            | Filter::Modal
            | Filter::CastFrom(_)
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::Stat {
                value:
                    StatValue::Number(_)
                    | StatValue::OwnPower
                    | StatValue::OwnCounters(_)
                    | StatValue::BasePower
                    | StatValue::ControllerGraveyardCount
                    | StatValue::Odd
                    | StatValue::Even,
                ..
            } => 0,
        }
    }

    /// The characteristic it says is equal to X, "with mana value X": what an object has of it
    /// settles the X of a cost that takes the object ([`crate::Ability::x_from_cost`]).
    pub const fn equal_to_x(&self) -> Option<Stat> {
        if let Filter::Stat {
            stat,
            cmp: Comparison::Equal,
            value: StatValue::X,
        } = self
        {
            return Some(*stat);
        }
        if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if let Some(stat) = filters[i].equal_to_x() {
                    return Some(stat);
                }
                i += 1;
            }
        }
        None
    }

    /// The comparison of this filter's stat, if it is a [`Filter::Stat`] of `stat` with a
    /// printed number: `Some((AtMost, 2))` for "with mana value 2 or less".
    pub const fn stat_number(&self, stat: Stat) -> Option<(Comparison, i8)> {
        if let Filter::Stat {
            stat: s,
            cmp,
            value: StatValue::Number(n),
        } = *self
            && s as u8 == stat as u8
        {
            Some((cmp, n))
        } else {
            None
        }
    }

    /// The least mana value that a spell needs for this filter to accept it, as "creature spell with
    /// mana value 4 or greater" asks for 4: of a filter that names one number or lists one among
    /// others that must all accept the spell. 0 for any other filter.
    pub const fn least_mana_value(&self) -> u8 {
        if let Some((Comparison::AtLeast, n)) = self.stat_number(Stat::ManaValue) {
            return if n > 0 { n.unsigned_abs() } else { 0 };
        }
        let mut least = 0;
        if let Filter::All(filters) = *self {
            let mut i = 0;
            while i < filters.len() {
                let one = filters[i].least_mana_value();
                if one > least {
                    least = one;
                }
                i += 1;
            }
        }
        least
    }

    /// Whether this is [`mana_value_of_that_spell`], whose number a rule change keeps from the
    /// time its effect began.
    pub const fn is_mana_value_of_that_spell(&self) -> bool {
        matches!(
            self,
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp: Comparison::Equal,
                value: StatValue::Amount(Amount::ManaValue(Objects::TriggeredOn)),
            }
        )
    }
}

/// "With the same mana value as that spell": the spells a cast trigger's effect stops players
/// from casting. The mana value is read once, of the spell the ability triggered on, as the
/// effect begins (see CR 608.2h).
pub const fn mana_value_of_that_spell() -> Filter {
    Filter::stat(
        Stat::ManaValue,
        Comparison::Equal,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    )
}

/// "With mana value N or less".
pub const fn mana_value_at_most(n: i8) -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(n))
}

/// "With mana value N or greater".
pub const fn mana_value_at_least(n: i8) -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(n))
}

/// "With mana value N".
pub const fn mana_value_is(n: i8) -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Number(n))
}

/// "With an odd mana value".
pub const fn mana_value_odd() -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Odd)
}

/// "With an even mana value", which a mana value of 0 is.
pub const fn mana_value_even() -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Even)
}

/// "With mana value X or less".
pub const fn mana_value_at_most_x() -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::X)
}

/// "With mana value less than or equal to [amount]", as Dimension X Pizzasaur's "the number of
/// counters among permanents you control". Check mana value against the current amount as targets
/// are chosen and rechecked.
pub const fn mana_value_at_most_amount(amount: &'static Amount) -> Filter {
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(amount),
    )
}

/// "With mana value X".
pub const fn mana_value_is_x() -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::X)
}

/// "With mana value X plus N".
pub const fn mana_value_is_x_plus(n: u8) -> Filter {
    Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::XPlus(n))
}

/// "With power N or less".
pub const fn power_at_most(n: i8) -> Filter {
    Filter::stat(Stat::Power, Comparison::AtMost, StatValue::Number(n))
}

/// "With power N or greater".
pub const fn power_at_least(n: i8) -> Filter {
    Filter::stat(Stat::Power, Comparison::AtLeast, StatValue::Number(n))
}

impl Filter {
    /// Not "with power greater than this creature's power": what
    /// [`crate::Governed::BlocksOnly`] lets Spitfire Handler block, which "can't block creatures
    /// with power greater than this creature's power".
    pub const NO_STRONGER_THAN_THIS: Filter = Filter::Not(&Filter::stat(
        Stat::Power,
        Comparison::MoreThan,
        StatValue::SourcePower,
    ));

    /// "Creatures with power less than this creature's toughness": what
    /// [`crate::Governed::BlocksOnly`] lets the creature that Ironclaw Curse enchants block, which
    /// "can't block creatures with power equal to or greater than the enchanted creature's
    /// toughness". Only that rule of the creature a permanent is attached to reads it, as blockers
    /// are declared.
    pub const WEAKER_THAN_BLOCKERS_TOUGHNESS: Filter = Filter::Not(&Filter::stat(
        Stat::Power,
        Comparison::AtLeast,
        StatValue::Amount(&Amount::Toughness(crate::Objects::AttachedTo)),
    ));
}

/// "With power greater than its base power".
pub const fn power_above_base() -> Filter {
    Filter::stat(Stat::Power, Comparison::MoreThan, StatValue::BasePower)
}

/// "With base power N".
pub const fn base_power_is(n: i8) -> Filter {
    Filter::stat(Stat::BasePower, Comparison::Equal, StatValue::Number(n))
}

/// "With base toughness N".
pub const fn base_toughness_is(n: i8) -> Filter {
    Filter::stat(Stat::BaseToughness, Comparison::Equal, StatValue::Number(n))
}

/// "With toughness N or less".
pub const fn toughness_at_most(n: i8) -> Filter {
    Filter::stat(Stat::Toughness, Comparison::AtMost, StatValue::Number(n))
}

/// "With total power and toughness N or less".
pub const fn total_power_and_toughness_at_most(n: i8) -> Filter {
    Filter::stat(
        Stat::PowerPlusToughness,
        Comparison::AtMost,
        StatValue::Number(n),
    )
}

/// "With toughness N or greater".
pub const fn toughness_at_least(n: i8) -> Filter {
    Filter::stat(Stat::Toughness, Comparison::AtLeast, StatValue::Number(n))
}

impl Filter {
    /// Whether this compares the base power or base toughness of the object it tests
    /// ([`Stat::BasePower`], [`Stat::BaseToughness`], [`StatValue::BasePower`]), itself or
    /// through a filter it is made of.
    pub const fn reads_base_pt(&self) -> bool {
        if let Filter::Stat { stat, value, .. } = self {
            return matches!(stat, Stat::BasePower | Stat::BaseToughness)
                || matches!(value, StatValue::BasePower);
        }
        if let Filter::Not(filter) = self {
            return filter.reads_base_pt();
        }
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].reads_base_pt() {
                    return true;
                }
                i += 1;
            }
        }
        false
    }

    /// Whether this compares the base power of the object it tests ([`Stat::BasePower`],
    /// [`StatValue::BasePower`]), itself or through a filter it is made of.
    pub const fn reads_base_power(&self) -> bool {
        if let Filter::Stat { stat, value, .. } = self {
            return matches!(stat, Stat::BasePower) || matches!(value, StatValue::BasePower);
        }
        if let Filter::Not(filter) = self {
            return filter.reads_base_power();
        }
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].reads_base_power() {
                    return true;
                }
                i += 1;
            }
        }
        false
    }

    /// Whether this compares with the power of the object it is printed on
    /// ([`StatValue::SourcePower`]), itself or through a filter it is made of.
    #[allow(
        clippy::too_many_lines,
        reason = "one exhaustive match, a line per filter"
    )]
    pub const fn reads_source_power(&self) -> bool {
        match self {
            Filter::Stat { value, .. } => matches!(value, StatValue::SourcePower),
            Filter::Not(filter) => filter.reads_source_power(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_source_power() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayerOrPlaneswalkers(_)
            | Filter::AttackingAlone
            | Filter::AttackingAnotherPlayerThan(_)
            | Filter::AttackingPlayer(_)
            | Filter::ProtectedBy(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::CameUnderControlThisTurn
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::ExiledWithCardsNamed(_)
            | Filter::GraveArrival(_)
            | Filter::DealtDamageThisTurn
            | Filter::DealtNoncombatDamageThisTurn
            | Filter::WasCast
            | Filter::CastThisTurnByYou
            | Filter::RepresentedByCard
            | Filter::PaidWithManaFrom(_)
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::HasDealtDamage
            | Filter::HasDealtCombatDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::DealtDamageByMatchingThisTurn(_)
            | Filter::ControlledByDealtCombatDamageBy { .. }
            | Filter::BlockedOrBlockedByMatchingThisTurn(_)
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
            | Filter::AttackedThisCombat
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::Past(_)
            | Filter::ActivatedThisTurn
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedThisTurn
            | Filter::AttackedOrBlockedSinceYourLastUpkeep
            | Filter::WithCounter(_)
            | Filter::CountersAtLeast(..)
            | Filter::Token
            | Filter::Commander
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
            | Filter::SameNameAs(_)
            | Filter::SameNameAsSplicedOnto(_)
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::SharesColorWithObjects(_)
            | Filter::SharesOneOf(..)
            | Filter::CouldBeTargetedBy(_)
            | Filter::TargetedByAbilityOf(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::InCombatWith(..)
            | Filter::AttackingSameAs(_)
            | Filter::OneOf(_)
            | Filter::CreatedWithThis
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Stickered(_)
            | Filter::Suspected
            | Filter::Prepared
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::GreatestAmong(..)
            | Filter::ControllerControls(_)
            | Filter::ControllerHasAtMost(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
            | Filter::SharesLandTypeWith(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Transformed
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasFreerunning
            | Filter::HasDisguise
            | Filter::HasMadness
            | Filter::HasMorph
            | Filter::HasProtection
            | Filter::HasPartner
            | Filter::HasAwaken
            | Filter::HasMutate
            | Filter::HasCascade
            | Filter::HasDisturb
            | Filter::HasEmbalm
            | Filter::HasEternalize
            | Filter::HasKicker
            | Filter::HasCycling
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasFading
            | Filter::HasCumulativeUpkeep
            | Filter::HasSuspend
            | Filter::CommanderKeyword(_)
            | Filter::HasAdventure
            | Filter::EnchantsCreature
            | Filter::DoubleFaced
            | Filter::Modal
            | Filter::CastFrom(_)
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::HasRampage
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::EnchantedByAnother
            | Filter::SharesCreatureTypeWithThis
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
        }
    }
}
