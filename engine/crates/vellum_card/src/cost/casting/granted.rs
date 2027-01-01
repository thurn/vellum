//! [`KeyedGrants`]: the costs a game's rule changes give spells, what they ask for beside
//! the other costs of spells cast from a graveyard, and how a [`Castings`] names what a cast pays.

use crate::counter::CounterKind;
use crate::definition::Face;
use crate::effect::Condition;
use crate::filter::Filter;
use crate::mana::ManaCost;

use super::super::{Cost, CostPart};

use super::{CastingKind, CastingOption, Castings, CostKeyword};

/// The keyword of a [`KeyedGrant`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GrantedKeyword {
    /// One of the table's, which [`crate::Governed::KeyedCost`] gives some spells.
    Keyed(CostKeyword),
    /// Warp, which [`crate::Governed::GrantWarp`] gives some cards in a hand.
    Warp,
    /// Evoke, which [`crate::Governed::GrantEvoke`] gives some permanent spells.
    Evoke,
    /// Blitz, its cost the mana cost of the face cast, which
    /// [`crate::Governed::GrantBlitzAtManaCost`] gives some creature spells.
    Blitz {
        /// The least mana value of the spells it is given, which the X that the caster announces
        /// has to reach.
        least_mana_value: u8,
    },
    /// No keyword: the cost some spells may be cast for rather than their mana cost, from
    /// whatever zone ([`crate::Governed::AlternativeCost`]), as "{W}{U}{B}{R}{G}".
    Cost,
    /// The same, for spells cast from this zone.
    CostFrom(crate::ids::Zone),
    /// No keyword, and nothing to pay: one spell on each of a player's turns, cast from one of
    /// these zones ([`crate::Governed::CastFreeOnceEachTurn`]).
    FreeFrom(crate::ids::ZoneSet),
    /// Life equal to mana value instead of mana cost ([`crate::Governed::LifeForManaValueOnce`]).
    LifeForManaValueFrom(crate::ids::ZoneSet),
    /// No keyword, and no mana: collecting this evidence
    /// ([`crate::Governed::CollectEvidenceInstead`]).
    Evidence(u8),
    /// Foretell, its cost the mana cost of the face cast reduced by {2}, which an effect gives a
    /// card in a hand ([`crate::Ability::foretell_for_less`]).
    Foretell,
    /// Madness, its cost the mana cost of the face cast, which [`crate::Governed::GrantMadness`]
    /// gives some cards.
    Madness,
    /// The suspend cost of the face cast, which a resolving effect lets a player pay rather than its
    /// mana cost ([`crate::CastSubstitute::SuspendCost`]).
    Suspend,
    /// Beam me up, its cost the mana cost of the face cast, which
    /// [`crate::Modification::GrantBeamMeUp`] gives some cards in a graveyard.
    BeamMeUp {
        /// Whether what gives it can't be the creature returned.
        not_granter: bool,
    },
    /// Miracle, which [`crate::Modification::GrantMiracle`] gives some cards in a hand.
    Miracle,
    /// Miracle reduced by N generic mana ([`crate::Modification::GrantMiracleReduced`]).
    MiracleReduced(u8),
    /// Generic mana equal to the mana value of the face cast, which
    /// [`crate::Governed::PayManaValueInstead`] gives some spells.
    ManaValue,
    /// Escape, its cost the mana cost of the face cast and exiling this many other cards, which
    /// [`crate::Modification::GrantEscapeFor`] gives a card in a graveyard.
    Escape(u8),
    /// Flashback for a cost with colored mana, which an effect gives a card in a graveyard
    /// ([`crate::FlashbackCost::Mana`]).
    Flashback,
    /// Escape for a mana cost of its own and exiling this many other cards, which
    /// [`crate::Modification::GrantEscapeAt`] gives a card in a graveyard.
    EscapeAt(u8),
}

/// A keyword and its cost that a rule change gives some spells
/// ([`crate::Governed::KeyedCost`]), as "web-slinging {G}{W}{U}", or some cards in a hand
/// ([`crate::Governed::GrantWarp`]), as "warp {2}{R}". Or a cost that no keyword names
/// ([`crate::Governed::AlternativeCost`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyedGrant {
    pub keyword: GrantedKeyword,
    pub cost: ManaCost,
    /// What is paid beside the mana of a cost that no keyword names: counters of the caster.
    pub parts: &'static [CostPart],
}

impl KeyedGrant {
    /// Granted jump-start ([`crate::Modification::GrantJumpStart`]): cast an instant or sorcery
    /// card from a graveyard by discarding a card in addition to paying its other costs, then
    /// exile it ([CR 702.133a](https://yawgatog.com/resources/magic-rules/#R702133a)).
    pub const JUMP_START: KeyedGrant = KeyedGrant {
        keyword: GrantedKeyword::Keyed(CostKeyword::JumpStart),
        cost: ManaCost::NONE,
        parts: &[],
    };

    /// Granted foretell ([`GrantedKeyword::Foretell`]). Its cost is read of the face cast.
    pub const FORETELL: KeyedGrant = KeyedGrant {
        keyword: GrantedKeyword::Foretell,
        cost: ManaCost::NONE,
        parts: &[],
    };

    /// Granted madness ([`GrantedKeyword::Madness`]). Its cost is the mana cost of the card,
    /// whichever face is cast ([`Face::card_cost`]).
    pub const MADNESS: KeyedGrant = KeyedGrant {
        keyword: GrantedKeyword::Madness,
        cost: ManaCost::NONE,
        parts: &[],
    };

    /// The suspend cost of the face cast ([`GrantedKeyword::Suspend`]).
    pub const SUSPEND: KeyedGrant = KeyedGrant {
        keyword: GrantedKeyword::Suspend,
        cost: ManaCost::NONE,
        parts: &[],
    };

    /// Granted beam me up ([`GrantedKeyword::BeamMeUp`]). Its cost is read of the face cast.
    pub const fn beam_me_up(not_granter: bool) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::BeamMeUp { not_granter },
            cost: ManaCost::NONE,
            parts: &[],
        }
    }

    /// Granted escape exiling `n` other cards ([`GrantedKeyword::Escape`]).
    pub const fn escape_for(n: u8) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Escape(n),
            cost: ManaCost::NONE,
            parts: &[],
        }
    }

    /// Granted flashback ([`GrantedKeyword::Flashback`]) for `cost`.
    pub const fn flashback(cost: ManaCost) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Flashback,
            cost,
            parts: &[],
        }
    }

    /// The escape that `modification` gives a card in a graveyard, if it gives one: for the
    /// card's mana cost ([`crate::Modification::GrantEscapeFor`]) or for its own
    /// ([`crate::Modification::GrantEscapeAt`]).
    pub const fn of_escape(modification: &crate::Modification) -> Option<KeyedGrant> {
        if let crate::Modification::GrantEscapeFor(n) = *modification {
            Some(KeyedGrant::escape_for(n))
        } else if let crate::Modification::GrantEscapeAt { mana, exile } = *modification {
            Some(KeyedGrant {
                keyword: GrantedKeyword::EscapeAt(exile),
                cost: mana,
                parts: &[],
            })
        } else {
            None
        }
    }

    /// Whether it is the cast face's own mana cost, so that a face with none can't be cast for it
    /// (see CR 118.6).
    pub const fn is_printed_mana_cost(self) -> bool {
        matches!(self.keyword, GrantedKeyword::Escape(_))
    }

    /// Granted miracle ([`GrantedKeyword::Miracle`]) for `cost`.
    pub const fn miracle(cost: ManaCost) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Miracle,
            cost,
            parts: &[],
        }
    }

    /// A blitz for the mana cost of the face cast ([`GrantedKeyword::Blitz`]), given to spells with
    /// at least this mana value.
    pub const fn blitz(least_mana_value: u8) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Blitz { least_mana_value },
            cost: ManaCost::NONE,
            parts: &[],
        }
    }

    /// The least X that may be announced for a spell with the mana cost `printed` cast for this
    /// cost: the one that gives it the least mana value of the spells that have the keyword (see
    /// [CR 202.3e]): "X is treated as the number chosen for it while the object is on the stack."
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    pub fn least_x(self, printed: ManaCost) -> u8 {
        if let GrantedKeyword::Blitz { least_mana_value } = self.keyword
            && printed.x > 0
        {
            let printed_value = printed.mana_value();
            least_mana_value
                .saturating_sub(printed_value)
                .div_ceil(printed.x)
        } else {
            0
        }
    }

    /// Whether it is a blitz, whose cost is the mana cost of the face cast.
    pub const fn is_blitz(self) -> bool {
        matches!(self.keyword, GrantedKeyword::Blitz { .. })
    }

    /// Generic mana equal to the mana value ([`GrantedKeyword::ManaValue`]), read of the face
    /// cast.
    pub const MANA_VALUE: KeyedGrant = KeyedGrant {
        keyword: GrantedKeyword::ManaValue,
        cost: ManaCost::NONE,
        parts: &[],
    };

    /// [`KeyedGrant::option`] of a cast of `face`, whose suspend cost
    /// ([`Face::suspend_cost`]) is the cost of [`KeyedGrant::SUSPEND`]. A face without one is
    /// offered no such cast.
    ///
    /// The cost of [`KeyedGrant::MADNESS`] is read of the card instead, as it lies in exile
    /// when its owner is asked to cast it ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)):
    /// "its owner may cast it by paying [cost] rather than paying its mana cost."
    pub fn option_on(self, face: &Face) -> CastingOption {
        if self.keyword == GrantedKeyword::Madness
            && let Some(cost) = face.card_cost
        {
            return CastingOption::Madness(cost);
        }
        if self.keyword == GrantedKeyword::Suspend
            && let Some(cost) = face.suspend_cost()
        {
            return CastingOption::alternative(cost, self.parts);
        }
        self.option(face.cost)
    }

    /// The casting option that a cast of a face with the mana cost `printed` pays for this cost, as
    /// though the face listed it.
    pub fn option(self, printed: ManaCost) -> CastingOption {
        match self.keyword {
            GrantedKeyword::Foretell => CastingOption::Foretell(foretell_cost_for_less(printed)),
            GrantedKeyword::Madness => CastingOption::Madness(printed),
            GrantedKeyword::Miracle => CastingOption::Miracle(self.cost),
            GrantedKeyword::MiracleReduced(n) => {
                CastingOption::Miracle(super::reduced_mana_cost(printed, n))
            }
            GrantedKeyword::BeamMeUp { not_granter } => {
                CastingOption::keyed(CostKeyword::BeamMeUp { not_granter }, printed)
            }
            GrantedKeyword::ManaValue => {
                let value = printed.mana_value_with_x(0);
                let value = u8::try_from(value).unwrap_or(u8::MAX);
                CastingOption::alternative(ManaCost::generic(value), self.parts)
            }
            GrantedKeyword::Keyed(keyword) => CastingOption::keyed(keyword, self.cost),
            GrantedKeyword::Escape(n) => CastingOption::Escape {
                cost: printed,
                parts: super::option::escape_exiles(n),
            },
            GrantedKeyword::Flashback => CastingOption::Flashback {
                cost: self.cost,
                parts: self.parts,
            },
            GrantedKeyword::EscapeAt(n) => CastingOption::Escape {
                cost: self.cost,
                parts: super::option::escape_exiles(n),
            },
            GrantedKeyword::Warp => CastingOption::warp(self.cost),
            GrantedKeyword::Evoke => CastingOption::Evoke {
                cost: self.cost,
                parts: self.parts,
            },
            GrantedKeyword::Blitz { .. } => CastingOption::Blitz {
                cost: printed,
                parts: self.parts,
            },
            GrantedKeyword::Cost
            | GrantedKeyword::Suspend
            | GrantedKeyword::CostFrom(_)
            | GrantedKeyword::FreeFrom(_)
            | GrantedKeyword::LifeForManaValueFrom(_) => {
                CastingOption::alternative(self.cost, self.parts)
            }
            GrantedKeyword::Evidence(n) => {
                CastingOption::alternative(self.cost, Cost::collect_evidence(n).parts())
            }
        }
    }

    /// The kind of cost it is. One that no keyword names has none: [`CastingKind::Alternative`]
    /// is the alternative cost a face prints, which is what a card that asks about it means.
    pub const fn kind(self) -> Option<CastingKind> {
        match self.keyword {
            GrantedKeyword::Keyed(keyword) => keyword.kind(),
            GrantedKeyword::Escape(_) | GrantedKeyword::EscapeAt(_) => Some(CastingKind::Escape),
            GrantedKeyword::Flashback => Some(CastingKind::Flashback),
            GrantedKeyword::Warp => Some(CastingKind::Warp),
            GrantedKeyword::Evoke => Some(CastingKind::Evoke),
            GrantedKeyword::Blitz { .. } => Some(CastingKind::Blitz),
            GrantedKeyword::Foretell => Some(CastingKind::Foretell),
            GrantedKeyword::Madness => Some(CastingKind::Madness),
            GrantedKeyword::Miracle | GrantedKeyword::MiracleReduced(_) => {
                Some(CastingKind::Miracle)
            }
            GrantedKeyword::BeamMeUp { .. }
            | GrantedKeyword::Suspend
            | GrantedKeyword::Cost
            | GrantedKeyword::CostFrom(_)
            | GrantedKeyword::FreeFrom(_)
            | GrantedKeyword::LifeForManaValueFrom(_)
            | GrantedKeyword::Evidence(_)
            | GrantedKeyword::ManaValue => None,
        }
    }

    /// The keyword's own condition on the cast.
    pub const fn condition(self) -> Option<&'static Condition> {
        match self.keyword {
            GrantedKeyword::Keyed(keyword) => keyword.condition(),
            GrantedKeyword::Warp
            | GrantedKeyword::Suspend
            | GrantedKeyword::Evoke
            | GrantedKeyword::Blitz { .. }
            | GrantedKeyword::Foretell
            | GrantedKeyword::Madness
            | GrantedKeyword::Miracle
            | GrantedKeyword::MiracleReduced(_)
            | GrantedKeyword::BeamMeUp { .. }
            | GrantedKeyword::Cost
            | GrantedKeyword::CostFrom(_)
            | GrantedKeyword::FreeFrom(_)
            | GrantedKeyword::LifeForManaValueFrom(_)
            | GrantedKeyword::Evidence(_)
            | GrantedKeyword::Escape(_)
            | GrantedKeyword::Flashback
            | GrantedKeyword::EscapeAt(_)
            | GrantedKeyword::ManaValue => None,
        }
    }

    /// Whether a cast for it is one "without paying its mana cost" rather than for a cost.
    pub const fn is_free(self) -> bool {
        matches!(self.keyword, GrantedKeyword::FreeFrom(_))
    }

    /// Whether a cast for it pays life equal to mana value instead of mana cost.
    pub const fn pays_life_for_mana_value(self) -> bool {
        matches!(self.keyword, GrantedKeyword::LifeForManaValueFrom(_))
    }

    /// Whether a spell may be cast for it from a graveyard (see CR 702.81a).
    pub const fn from_graveyard(self) -> bool {
        use GrantedKeyword as K;
        matches!(
            self.keyword,
            K::Keyed(_) | K::Cost | K::ManaValue | K::Blitz { .. }
        ) || matches!(self.keyword, K::LifeForManaValueFrom(z) if z.contains(crate::ids::Zone::Graveyard))
    }

    /// The places it may have among a game's grants ([`KeyedGrants`]), the first that is free
    /// taken. The first is its own, and the second is one whose code can say what its own does: a
    /// cost paid from a graveyard may be paid with a granted retrace too
    /// ([`Castings::retraces_with`]), and any other cost leaves those places free for one.
    const fn places(self) -> [usize; KeyedGrants::MOST] {
        match self.keyword {
            GrantedKeyword::Keyed(_) | GrantedKeyword::Blitz { .. } => [0, 2, 3, 1],
            GrantedKeyword::Cost => [2, 0, 3, 1],
            GrantedKeyword::Warp => [1, 3, 2, 0],
            GrantedKeyword::CostFrom(_)
            | GrantedKeyword::Suspend
            | GrantedKeyword::Evoke
            | GrantedKeyword::FreeFrom(_)
            | GrantedKeyword::LifeForManaValueFrom(_)
            | GrantedKeyword::Evidence(_)
            | GrantedKeyword::Foretell
            | GrantedKeyword::BeamMeUp { .. }
            | GrantedKeyword::Madness
            | GrantedKeyword::Miracle
            | GrantedKeyword::MiracleReduced(_)
            | GrantedKeyword::Escape(_)
            | GrantedKeyword::Flashback
            | GrantedKeyword::EscapeAt(_)
            | GrantedKeyword::ManaValue => [3, 1, 2, 0],
        }
    }
}

/// The foretell cost that is "equal to its mana cost reduced by {2}", of a card whose mana cost is
/// `printed`. Only generic mana is taken off ([CR 118.7a]): "Effects that reduce a cost by an amount
/// of generic mana affect only the generic mana component of that cost." So {1}{G}{G} gives {G}{G}.
/// An {X} stays, and once a value is announced for it, what the generic mana left of the {2} comes off
/// that value too, which is generic mana ([CR 107.3a]): "While a spell is on the stack, any X in its
/// mana cost or in any alternative cost or additional cost it has equals the announced value."
///
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
pub const fn foretell_cost_for_less(printed: ManaCost) -> ManaCost {
    ManaCost {
        generic: printed.generic.saturating_sub(2),
        ..printed
    }
}

/// What gives an [`AddedGrant`], and so where a cast that pays it is made from and what else limits
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AddedBy {
    /// A rule change, for casts from the caster's graveyard
    /// ([`crate::Governed::CastFromGraveyard`]).
    GraveyardRule,
    /// A permanent, for one cast from its controller's graveyard on each of their turns
    /// ([`crate::Ability::cast_from_graveyard_each_turn_paying`]).
    EachTurn,
    /// An ability the card itself was granted, for casts of it from its owner's graveyard
    /// ([`crate::Ability::cast_this_from_graveyard_paying`]).
    OwnAbility,
    /// A rule change, for casts from the top of the caster's library
    /// ([`crate::Governed::CastFromLibraryTopWithParts`]).
    LibraryTop,
    /// A rule change, for casts from among the cards exiled with a permanent
    /// ([`crate::Governed::LinkedCast`]).
    LinkedExile,
}

/// What a permission to cast spells from a graveyard or from the top of a library asks for beside
/// their other costs, where it is paid with objects: "by foraging in addition to paying their other
/// costs". A cast from a graveyard pays it as the option [`CastingOption::FromGraveyard`] that a face
/// may list for itself, and one from a library as [`CastingOption::Additional`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AddedGrant {
    pub by: AddedBy,
    /// The spells that may be cast so.
    pub spells: Filter,
    pub parts: &'static [CostPart],
    pub enters_with: Option<CounterKind>,
    /// "If a spell cast this way would be put into your graveyard, exile it instead."
    pub exiled_instead: bool,
}

impl AddedGrant {
    /// What [`crate::Ability::cast_this_from_graveyard_paying`] asks for, for any spell.
    pub const fn own_ability(parts: &'static [CostPart]) -> AddedGrant {
        AddedGrant {
            by: AddedBy::OwnAbility,
            spells: Filter::Any,
            parts,
            enters_with: None,
            exiled_instead: false,
        }
    }

    /// The most ways one can be paid: forage's two.
    pub const MOST_WAYS: u8 = 2;

    /// The casting option that a cast paying it the way numbered `way` pays: a choice of costs
    /// ([`CostPart::OneOf`]) has a way for each of its costs, announced with the cast (see CR
    /// 601.2b), and any other cost has one.
    pub fn option(self, way: u8) -> Option<CastingOption> {
        let parts = match self.parts {
            [CostPart::OneOf(ways)] => ways.get(usize::from(way))?.parts(),
            parts => (way == 0).then_some(parts)?,
        };
        Some(match self.by {
            AddedBy::GraveyardRule | AddedBy::EachTurn | AddedBy::OwnAbility => {
                CastingOption::FromGraveyard {
                    only_if: None,
                    parts,
                    enters_with: self.enters_with,
                }
            }
            AddedBy::LibraryTop | AddedBy::LinkedExile => CastingOption::Additional {
                cost: ManaCost::NONE,
                parts,
            },
        })
    }

    /// The numbers of the ways to pay it ([`AddedGrant::option`]).
    pub fn ways(self) -> impl Iterator<Item = u8> {
        (0..Self::MOST_WAYS).filter(move |&way| self.option(way).is_some())
    }

    /// Whether a cast that pays it has its player forage.
    pub fn is_forage(self) -> bool {
        self.parts.iter().any(CostPart::is_forage)
    }
}

/// The distinct [`KeyedGrant`]s of a game's cards, by number: 0 is a keyword of the
/// [`CostKeyword`] table, 1 is warp, 2 is a cost with no keyword and 3 is one of spells cast from
/// a named zone, a free one, or evidence collected. A second grant of one sort takes a number that is still
/// free, so a game may have Leyline of Mutation's cost and another that no keyword names. A game's
/// card table finds them once, so a cast says which it pays by its number alone and its cost is
/// read without the rule change, which may end before it is paid: the permanent that makes it may
/// be the creature returned. The [`AddedGrant`]s of the game are beside them for the same reason, each
/// with as many places as it has ways to be paid. Last are the keywords with an additional cost
/// that the game's rule changes give spells ([`super::AddedKeyword`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedGrants(
    [Option<KeyedGrant>; KeyedGrants::MOST],
    [Option<AddedGrant>; KeyedGrants::MOST_ADDED],
    pub(super) [Option<super::AddedKeyword>; Castings::MOST],
);

/// The number of one of a game's [`KeyedGrants`], as a type with no other values, so that an enum
/// whose variant holds one takes no more than its byte ([`crate::PermitStatus::FlashbackFor`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyedPlace {
    First,
    Second,
    Third,
    Fourth,
}

impl KeyedPlace {
    const ALL: [KeyedPlace; KeyedGrants::MOST] = [
        KeyedPlace::First,
        KeyedPlace::Second,
        KeyedPlace::Third,
        KeyedPlace::Fourth,
    ];

    /// The number a cast names the grant by ([`Castings::with_keyed`]).
    pub const fn number(self) -> u8 {
        self as u8
    }
}

impl KeyedGrants {
    /// The most a game has, of whatever sorts: a [`Castings`] has one code for each number, so a
    /// game whose cards give a fifth different cost needs a wider [`Castings`].
    pub const MOST: usize = 4;
    pub const NONE: KeyedGrants = KeyedGrants(
        [None; KeyedGrants::MOST],
        [None; KeyedGrants::MOST_ADDED],
        [None; Castings::MOST],
    );

    /// Adds `grant` unless it is there already; whether there was room for it.
    #[must_use]
    pub fn add(&mut self, grant: KeyedGrant) -> bool {
        if self.0.contains(&Some(grant)) {
            return true;
        }
        let free = (grant.places().into_iter()).find(|&place| self.0[place].is_none());
        if let Some(place) = free {
            self.0[place] = Some(grant);
        }
        free.is_some()
    }

    /// The most ways that a game's cards may give to pay for [`AddedGrant`]s, all grants together:
    /// what an offered cast has room to number ([`super::FaceCosts`]).
    pub const MOST_ADDED: usize = 15;

    /// Adds `grant` unless it is there already; whether there was room for it
    /// ([`KeyedGrants::MOST_ADDED`]).
    #[must_use]
    pub fn add_beside(&mut self, grant: AddedGrant) -> bool {
        if self.1.contains(&Some(grant)) {
            return true;
        }
        let ways = grant.ways().count();
        if ways == 0 || self.added().count() + ways > KeyedGrants::MOST_ADDED {
            return false;
        }
        let Some(place) = self.1.iter_mut().find(|place| place.is_none()) else {
            return false;
        };
        *place = Some(grant);
        true
    }

    /// Each way to pay what the game's permissions ask for beside the other costs of a spell, by the
    /// number a cast names it with ([`Castings::with_added_way`]): the grant and the number of its
    /// own way ([`AddedGrant::option`]).
    pub fn added(&self) -> impl Iterator<Item = (u8, AddedGrant, u8)> + '_ {
        let ways =
            (self.1.iter().flatten()).flat_map(|&grant| grant.ways().map(move |n| (grant, n)));
        (0..)
            .zip(ways)
            .map(|(number, (grant, way))| (number, grant, way))
    }

    /// The grant that a cast paying the way numbered `number` pays, and the number of its own way
    /// ([`KeyedGrants::added`]).
    #[inline]
    pub fn added_at(&self, number: u8) -> Option<(AddedGrant, u8)> {
        (self.added()).find_map(|(at, grant, way)| (at == number).then_some((grant, way)))
    }

    /// The grant numbered `number`.
    pub fn get(&self, number: u8) -> Option<KeyedGrant> {
        self.0.get(usize::from(number)).copied().flatten()
    }

    /// Each grant with its number.
    pub fn iter(&self) -> impl Iterator<Item = (u8, KeyedGrant)> + '_ {
        (0..)
            .zip(self.0)
            .filter_map(|(number, grant)| Some((number, grant?)))
    }

    /// The number of [`KeyedGrant::SUSPEND`], if this game has a card that lets a player cast a spell
    /// for its suspend cost.
    pub fn suspend(&self) -> Option<u8> {
        self.iter()
            .find_map(|(number, grant)| (grant == KeyedGrant::SUSPEND).then_some(number))
    }

    /// The number of [`KeyedGrant::FORETELL`], if this game has a card that gives that foretell.
    #[inline]
    pub fn foretell(&self) -> Option<u8> {
        self.iter()
            .find_map(|(number, grant)| (grant == KeyedGrant::FORETELL).then_some(number))
    }

    /// The number of [`KeyedGrant::MADNESS`], if this game has a card that grants madness.
    #[inline]
    pub fn madness(&self) -> Option<u8> {
        self.iter()
            .find_map(|(number, grant)| (grant == KeyedGrant::MADNESS).then_some(number))
    }

    /// The number of each [`KeyedGrant::beam_me_up`] that this game's cards give, with whether what
    /// gives it can't be the creature returned.
    pub fn beam_me_up(&self) -> impl Iterator<Item = (u8, bool)> + '_ {
        self.iter().filter_map(|(number, grant)| {
            if let GrantedKeyword::BeamMeUp { not_granter } = grant.keyword {
                Some((number, not_granter))
            } else {
                None
            }
        })
    }

    /// The number and the cost of each [`KeyedGrant::miracle`] that this game's cards give.
    pub fn miracles(&self) -> impl Iterator<Item = (u8, ManaCost)> + '_ {
        self.iter().filter_map(|(number, grant)| {
            (grant.keyword == GrantedKeyword::Miracle).then_some((number, grant.cost))
        })
    }

    /// Whether a card of this game has an effect that gives a card in a graveyard escape
    /// ([`KeyedGrant::of_escape`]).
    pub fn gives_escape(&self) -> bool {
        self.iter()
            .any(|(_, grant)| grant.kind() == Some(CastingKind::Escape))
    }

    /// The number of `grant`, if this game has a card that gives it.
    pub fn number_of(&self, grant: KeyedGrant) -> Option<u8> {
        self.iter()
            .find_map(|(number, given)| (given == grant).then_some(number))
    }

    /// The place of the [`KeyedGrant::flashback`] for `cost`, if a card of this game gives it.
    pub fn flashback(&self, cost: ManaCost) -> Option<KeyedPlace> {
        let wanted = Some(KeyedGrant::flashback(cost));
        (KeyedPlace::ALL.into_iter()).find(|&place| self.0[usize::from(place.number())] == wanted)
    }

    /// The number of [`KeyedGrant::JUMP_START`], if this game has a card that grants jump-start.
    #[inline]
    pub fn jump_start(&self) -> Option<u8> {
        self.iter()
            .find_map(|(number, grant)| (grant == KeyedGrant::JUMP_START).then_some(number))
    }
}
