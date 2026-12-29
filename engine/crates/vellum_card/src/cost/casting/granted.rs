//! [`KeyedGrants`]: the costs a game's rule changes give spells, what they ask for beside
//! the other costs of spells cast from a graveyard, and how a [`Castings`] names what a cast pays.

use crate::counter::CounterKind;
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
    /// Beam me up, its cost the mana cost of the face cast, which
    /// [`crate::Modification::GrantBeamMeUp`] gives some cards in a graveyard.
    BeamMeUp {
        /// Whether what gives it can't be the creature returned.
        not_granter: bool,
    },
    /// Miracle, which [`crate::Modification::GrantMiracle`] gives some cards in a hand.
    Miracle,
    /// Generic mana equal to the mana value of the face cast, which
    /// [`crate::Governed::PayManaValueInstead`] gives some spells.
    ManaValue,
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

    /// Granted madness ([`GrantedKeyword::Madness`]). Its cost is read of the face cast.
    pub const MADNESS: KeyedGrant = KeyedGrant {
        keyword: GrantedKeyword::Madness,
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

    /// Granted miracle ([`GrantedKeyword::Miracle`]) for `cost`.
    pub const fn miracle(cost: ManaCost) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Miracle,
            cost,
            parts: &[],
        }
    }

    /// Generic mana equal to the mana value ([`GrantedKeyword::ManaValue`]), read of the face
    /// cast.
    pub const MANA_VALUE: KeyedGrant = KeyedGrant {
        keyword: GrantedKeyword::ManaValue,
        cost: ManaCost::NONE,
        parts: &[],
    };

    /// The casting option that a cast of a face with the mana cost `printed` pays for this cost, as
    /// though the face listed it.
    pub fn option(self, printed: ManaCost) -> CastingOption {
        match self.keyword {
            GrantedKeyword::Foretell => CastingOption::Foretell(foretell_cost_for_less(printed)),
            GrantedKeyword::Madness => CastingOption::Madness(printed),
            GrantedKeyword::Miracle => CastingOption::Miracle(self.cost),
            GrantedKeyword::BeamMeUp { not_granter } => {
                CastingOption::keyed(CostKeyword::BeamMeUp { not_granter }, printed)
            }
            GrantedKeyword::ManaValue => {
                let value = printed.mana_value_with_x(0);
                let value = u8::try_from(value).unwrap_or(u8::MAX);
                CastingOption::alternative(ManaCost::generic(value), self.parts)
            }
            GrantedKeyword::Keyed(keyword) => CastingOption::keyed(keyword, self.cost),
            GrantedKeyword::Warp => CastingOption::warp(self.cost),
            GrantedKeyword::Evoke => CastingOption::Evoke {
                cost: self.cost,
                parts: self.parts,
            },
            GrantedKeyword::Cost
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
            GrantedKeyword::Warp => Some(CastingKind::Warp),
            GrantedKeyword::Evoke => Some(CastingKind::Evoke),
            GrantedKeyword::Foretell => Some(CastingKind::Foretell),
            GrantedKeyword::Madness => Some(CastingKind::Madness),
            GrantedKeyword::Miracle => Some(CastingKind::Miracle),
            GrantedKeyword::BeamMeUp { .. }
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
            | GrantedKeyword::Evoke
            | GrantedKeyword::Foretell
            | GrantedKeyword::Madness
            | GrantedKeyword::Miracle
            | GrantedKeyword::BeamMeUp { .. }
            | GrantedKeyword::Cost
            | GrantedKeyword::CostFrom(_)
            | GrantedKeyword::FreeFrom(_)
            | GrantedKeyword::LifeForManaValueFrom(_)
            | GrantedKeyword::Evidence(_)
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
        matches!(self.keyword, K::Keyed(_) | K::Cost | K::ManaValue)
            || matches!(self.keyword, K::LifeForManaValueFrom(z) if z.contains(crate::ids::Zone::Graveyard))
    }

    /// The places it may have among a game's grants ([`KeyedGrants`]), the first that is free
    /// taken. The first is its own, and the second is one whose code can say what its own does: a
    /// cost paid from a graveyard may be paid with a granted retrace too
    /// ([`Castings::retraces_with`]), and any other cost leaves those places free for one.
    const fn places(self) -> [usize; KeyedGrants::MOST] {
        match self.keyword {
            GrantedKeyword::Keyed(_) => [0, 2, 3, 1],
            GrantedKeyword::Cost => [2, 0, 3, 1],
            GrantedKeyword::Warp => [1, 3, 2, 0],
            GrantedKeyword::CostFrom(_)
            | GrantedKeyword::Evoke
            | GrantedKeyword::FreeFrom(_)
            | GrantedKeyword::LifeForManaValueFrom(_)
            | GrantedKeyword::Evidence(_)
            | GrantedKeyword::Foretell
            | GrantedKeyword::BeamMeUp { .. }
            | GrantedKeyword::Madness
            | GrantedKeyword::Miracle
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
            AddedBy::GraveyardRule | AddedBy::EachTurn => CastingOption::FromGraveyard {
                only_if: None,
                parts,
                enters_with: self.enters_with,
            },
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
/// with as many places as it has ways to be paid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyedGrants(
    [Option<KeyedGrant>; KeyedGrants::MOST],
    [Option<AddedGrant>; AddedGrant::MOST_WAYS as usize],
);

impl KeyedGrants {
    /// The most a game has, of whatever sorts: a [`Castings`] has one code for each number, so a
    /// game whose cards give a fifth different cost needs a wider [`Castings`].
    pub const MOST: usize = 4;
    pub const NONE: KeyedGrants = KeyedGrants(
        [None; KeyedGrants::MOST],
        [None; AddedGrant::MOST_WAYS as usize],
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

    /// Adds `grant` unless it is there already; whether there was room for it, as a [`Castings`]
    /// has codes for [`AddedGrant::MOST_WAYS`] ways in all.
    #[must_use]
    pub fn add_beside(&mut self, grant: AddedGrant) -> bool {
        if self.1.contains(&Some(grant)) {
            return true;
        }
        let (taken, ways) = (self.added().count(), grant.ways().count());
        let free = (self.1.iter_mut())
            .find(|place| place.is_none())
            .filter(|_| ways > 0 && taken + ways <= usize::from(AddedGrant::MOST_WAYS));
        let Some(place) = free else {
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

    /// The number of [`KeyedGrant::JUMP_START`], if this game has a card that grants jump-start.
    #[inline]
    pub fn jump_start(&self) -> Option<u8> {
        self.iter()
            .find_map(|(number, grant)| (grant == KeyedGrant::JUMP_START).then_some(number))
    }
}

impl Castings {
    /// The bits of a cast for a keyword cost a rule change gives: those of [`Castings::FREE`]
    /// and [`Castings::GRANTED_MAYHEM`], which are alternative costs, so no cast pays both of
    /// them (see CR 118.9a). Retrace is an additional cost, so the bits of
    /// [`Castings::GRANTED_RETRACE`] may be set with these.
    const KEYED: u8 = Castings::FREE.0 | Castings::GRANTED_MAYHEM.0;

    /// The bits of a cast for the warp cost a rule change gives: those of [`Castings::ESCAPE`]
    /// and [`Castings::GRANTED_MAYHEM`], two alternative costs too. Warp is cast from a hand
    /// (see CR 702.185a), so never with a retrace.
    const WARP: u8 = Castings::ESCAPE.0 | Castings::GRANTED_MAYHEM.0;

    /// The bits of a cast for a cost that a rule change gives and no keyword names: those of
    /// [`Castings::KEYED`] and [`Castings::GRANTED_HARMONIZE`]. A retrace may be paid with it too.
    const COST: u8 = Castings::KEYED | Castings::GRANTED_HARMONIZE.0;

    /// The same for a cost of spells cast from a named zone, those of [`Castings::WARP`] and
    /// [`Castings::GRANTED_HARMONIZE`]: never with a retrace.
    const COST_FROM: u8 = Castings::WARP | Castings::GRANTED_HARMONIZE.0;

    /// The same options, cast for the cost a rule change gives that is numbered
    /// `number` among the game's ([`KeyedGrants`]).
    #[must_use]
    pub const fn with_keyed(self, number: u8) -> Castings {
        assert!(
            (number as usize) < KeyedGrants::MOST,
            "no such granted keyword cost"
        );
        assert!(
            !self.is_free()
                && !self.escapes()
                && !self.has_granted_mayhem()
                && !self.has_granted_harmonize()
                && !self.has_granted_emerge()
                && self.granted_keyed().is_none(),
            "one alternative cost at most"
        );
        let code = match number {
            0 => Castings::KEYED,
            1 => Castings::WARP,
            2 => Castings::COST,
            _ => Castings::COST_FROM,
        };
        assert!(
            Castings::retraces_with(number) || !self.retraces(),
            "no code for that cost with a granted retrace"
        );
        Castings(self.0 | code)
    }

    /// Whether a cast for the cost numbered `number` ([`Castings::with_keyed`]) may be a granted
    /// retrace too. There is no code for the other two numbers with one, so such a cast is not
    /// offered where a game's cards give a third cost that can be paid from a graveyard.
    pub const fn retraces_with(number: u8) -> bool {
        number == 0 || number == 2
    }

    /// The number of the cost a rule change gives that the cast pays
    /// ([`Castings::with_keyed`]).
    pub const fn granted_keyed(self) -> Option<u8> {
        if self.0 & Castings::KEYED == Castings::KEYED {
            Some(if self.0 & Castings::COST == Castings::COST {
                2
            } else {
                0
            })
        } else if self.0 & Castings::UNLISTED == Castings::WARP {
            Some(1)
        } else if self.0 & Castings::UNLISTED == Castings::COST_FROM {
            Some(3)
        } else {
            None
        }
    }

    /// The codes of a cast for what a permission asks beside its other costs, by the number of the
    /// way ([`KeyedGrants::added`]): the bits of [`Castings::GRANTED_HARMONIZE`] with those
    /// of [`Castings::GRANTED_MAYHEM`] or [`Castings::ESCAPE`]. Two of those are alternative costs,
    /// so no other cast has both.
    const ADDED_WAYS: [Castings; AddedGrant::MOST_WAYS as usize] = [
        Castings(Castings::GRANTED_HARMONIZE.0 | Castings::GRANTED_MAYHEM.0),
        Castings(Castings::GRANTED_HARMONIZE.0 | Castings::ESCAPE.0),
    ];

    /// The same options, cast from a graveyard or the top of a library for what a permission asks
    /// beside the other costs, paid the way numbered `way` ([`KeyedGrants::added`]).
    #[must_use]
    pub const fn with_added_way(self, way: u8) -> Castings {
        assert!(
            self.0 & Castings::UNLISTED == 0,
            "one way that no face lists at most"
        );
        Castings(self.0 | Castings::ADDED_WAYS[way as usize].0)
    }

    /// The number of the way a cast pays what a permission asks beside its other costs
    /// ([`Castings::with_added_way`]).
    pub const fn added_way(self) -> Option<u8> {
        let code = self.0 & Castings::UNLISTED;
        if code == Castings::ADDED_WAYS[0].0 {
            Some(0)
        } else if code == Castings::ADDED_WAYS[1].0 {
            Some(1)
        } else {
            None
        }
    }

    /// Whether the cast pays the warp cost a rule change gives ([`crate::Governed::GrantWarp`]),
    /// one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_warp(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| grant.keyword == GrantedKeyword::Warp)
    }

    /// Whether the cast pays the jump-start an effect grants ([`crate::Modification::GrantJumpStart`]),
    /// one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_jump_start(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| grant == KeyedGrant::JUMP_START)
    }

    /// Whether the cast pays the beam me up an effect grants
    /// ([`crate::Modification::GrantBeamMeUp`]), one of `grants`, the game's.
    #[inline]
    pub fn pays_granted_beam_me_up(self, grants: &KeyedGrants) -> bool {
        self.granted_keyed()
            .and_then(|number| grants.get(number))
            .is_some_and(|grant| matches!(grant.keyword, GrantedKeyword::BeamMeUp { .. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CastingKind, CastingKinds, CastingOption, Cost, Face, mana};

    fn grant(cost: &'static str) -> KeyedGrant {
        KeyedGrant {
            keyword: GrantedKeyword::Keyed(CostKeyword::WebSlinging),
            cost: mana(cost),
            parts: &[],
        }
    }

    /// A face whose options leave none that a cast here pays past its list.
    static LISTS_TWO: Face = Face::EMPTY.casting(&[CastingOption::Gift, CastingOption::Bargain]);

    #[test]
    fn a_granted_cost_is_told_from_the_other_granted_casts() {
        for (costs, retraces) in [
            (Castings::only(1).with_keyed(0), false),
            (Castings::only(1).with_retrace().with_keyed(0), true),
            (Castings::only(1).with_keyed(0).with_retrace(), true),
        ] {
            assert_eq!(costs.granted_keyed(), Some(0));
            assert_eq!(costs.retraces(), retraces);
            assert!(!costs.is_free() && !costs.escapes() && !costs.has_granted_mayhem());
            assert!(costs.contains(crate::CastingIx::new(1)));
            assert_eq!(costs.indices().count(), 1);
        }
        for costs in [
            Castings::NONE,
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
        ] {
            assert_eq!(costs.granted_keyed(), None);
        }
    }

    #[test]
    fn a_granted_warp_cost_is_told_from_the_other_granted_casts() {
        let costs = Castings::only(1).with_keyed(1);
        assert_eq!(costs.granted_keyed(), Some(1));
        assert!(!costs.is_free() && !costs.escapes() && !costs.has_granted_mayhem());
        assert!(!costs.retraces());
        assert_eq!(costs.indices().count(), 1);
        assert!(!costs.has_granted_harmonize());

        let warp = |cost| KeyedGrant {
            keyword: GrantedKeyword::Warp,
            cost: mana(cost),
            parts: &[],
        };
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(warp("{2}{R}")));
        assert_eq!(grants.iter().collect::<Vec<_>>(), [(1, warp("{2}{R}"))]);
        assert!(grants.add(grant("{G}{W}{U}")), "a place of its own");
        assert!(costs.pays_granted_warp(&grants));
        for costs in [
            Castings::NONE.with_keyed(0),
            Castings::GRANTED_HARMONIZE,
            Castings::GRANTED_RETRACE.with_keyed(0),
        ] {
            assert!(!costs.pays_granted_warp(&grants));
        }
        assert!(grants.add(warp("{B}")), "a second takes a free number");
        assert!(Castings::NONE.with_keyed(3).pays_granted_warp(&grants));
        let costs = Castings::NONE.with_keyed(1);
        let paid: Vec<_> = costs.paid(&Face::EMPTY, &grants).collect();
        assert_eq!(paid, [CastingOption::warp(mana("{2}{R}"))]);
        assert!(
            costs
                .kinds(&Face::EMPTY, &grants)
                .contains(CastingKind::Warp)
        );
    }

    #[test]
    fn a_cast_for_evidence_pays_it_and_no_mana() {
        let evidence = |n| KeyedGrant {
            keyword: GrantedKeyword::Evidence(n),
            cost: ManaCost::NONE,
            parts: &[],
        };
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(evidence(10)) && grants.add(evidence(10)));
        let costs = Castings::only(1).with_keyed(3);
        let paid: Vec<_> = costs.paid(&LISTS_TWO, &grants).collect();
        let parts = Cost::collect_evidence(10).parts();
        assert_eq!(
            paid,
            [
                CastingOption::Bargain,
                CastingOption::alternative(ManaCost::NONE, parts)
            ]
        );
        // "If its alternative cost was paid" and "if evidence was collected" are about costs that
        // the face prints.
        assert_eq!(
            costs.kinds(&LISTS_TWO, &grants),
            CastingKinds::NONE.with(CastingKind::Bargain)
        );
    }

    #[test]
    fn a_cost_no_keyword_names_is_told_from_the_other_granted_casts() {
        let cost = |keyword| KeyedGrant {
            keyword,
            cost: mana("{W}{U}{B}{R}{G}"),
            parts: &[],
        };
        let anywhere = cost(GrantedKeyword::Cost);
        let from_exile = cost(GrantedKeyword::CostFrom(crate::Zone::Exile));
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(anywhere) && grants.add(from_exile));
        assert_eq!(
            grants.iter().collect::<Vec<_>>(),
            [(2, anywhere), (3, from_exile)]
        );
        for (costs, number, retraces) in [
            (Castings::only(1).with_keyed(2), 2, false),
            (Castings::only(1).with_retrace().with_keyed(2), 2, true),
            (Castings::only(1).with_keyed(3), 3, false),
        ] {
            assert_eq!(costs.granted_keyed(), Some(number));
            assert_eq!(costs.retraces(), retraces);
            assert!(!costs.is_free() && !costs.escapes() && !costs.pays_granted_warp(&grants));
            assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
            assert!(!costs.discards_instead() && costs.added_way().is_none());
            assert_eq!(costs.indices().count(), 1);
            assert!(
                (costs.paid(&Face::EMPTY, &grants))
                    .any(|paid| paid == CastingOption::alternative(anywhere.cost, &[]))
            );
            // "If its alternative cost was paid" is about the cost the face prints.
            assert!(!(costs.kinds(&Face::EMPTY, &grants)).contains(CastingKind::Alternative));
        }
        assert_eq!(Castings::NONE.with_keyed(0).granted_keyed(), Some(0));
        assert_eq!(Castings::NONE.with_keyed(1).granted_keyed(), Some(1));
        assert_eq!(
            Castings::GRANTED_RETRACE.with_keyed(0).granted_keyed(),
            Some(0)
        );
    }

    #[test]
    fn a_cast_from_a_graveyard_pays_one_way_to_forage() {
        let mut grants = KeyedGrants::NONE;
        let forage = AddedGrant {
            by: AddedBy::GraveyardRule,
            exiled_instead: false,
            spells: Filter::Any,
            parts: &[CostPart::FORAGE],
            enters_with: Some(CounterKind::Finality),
        };
        assert!(grants.add_beside(forage) && grants.add_beside(forage));
        assert!(!grants.add_beside(AddedGrant {
            enters_with: None,
            ..forage
        }));
        assert_eq!(forage.ways().collect::<Vec<_>>(), [0, 1]);
        for (way, cost) in [(0, Cost::FORAGE_EXILE), (1, Cost::FORAGE_SACRIFICE)] {
            let costs = Castings::only(1).with_added_way(way);
            assert_eq!(costs.added_way(), Some(way));
            assert!(!costs.is_free() && !costs.escapes() && !costs.retraces());
            assert!(!costs.has_granted_mayhem() && !costs.has_granted_harmonize());
            assert!(!costs.discards_instead() && costs.granted_keyed().is_none());
            let paid: Vec<_> = costs.paid(&LISTS_TWO, &grants).collect();
            assert_eq!(
                paid,
                [
                    CastingOption::Bargain,
                    CastingOption::FromGraveyard {
                        only_if: None,
                        parts: cost.parts(),
                        enters_with: Some(CounterKind::Finality),
                    }
                ]
            );
        }
        for costs in [
            Castings::FREE,
            Castings::ESCAPE,
            Castings::GRANTED_RETRACE,
            Castings::GRANTED_MAYHEM,
            Castings::GRANTED_HARMONIZE,
            Castings::DISCARD_INSTEAD,
            Castings::NONE.with_keyed(0),
            Castings::NONE.with_keyed(1),
        ] {
            assert_eq!(costs.added_way(), None);
        }
    }

    /// Maestros Ascendancy's cost and Falco Spara's have a way each, told apart by its number, and
    /// leave no room for a third.
    #[test]
    fn two_added_costs_with_one_way_each_have_numbers_of_their_own() {
        const SACRIFICE: &[CostPart] = &[CostPart::sacrifice(Filter::Any)];
        const COUNTER: &[CostPart] = &[CostPart::remove_any_counter_from(Filter::Any)];
        let grant = |by, parts| AddedGrant {
            by,
            spells: Filter::Any,
            parts,
            enters_with: None,
            exiled_instead: false,
        };
        let graveyard = grant(AddedBy::EachTurn, SACRIFICE);
        let library = grant(AddedBy::LibraryTop, COUNTER);
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add_beside(graveyard) && grants.add_beside(library));
        assert!(!grants.add_beside(grant(AddedBy::GraveyardRule, COUNTER)));
        let paid = |way| -> Vec<_> {
            (Castings::NONE
                .with_added_way(way)
                .paid(&Face::EMPTY, &grants))
            .collect()
        };
        assert_eq!(paid(0), [graveyard.option(0).expect("its one way")]);
        assert_eq!(
            paid(1),
            [CastingOption::Additional {
                cost: ManaCost::NONE,
                parts: COUNTER,
            }]
        );
    }

    #[test]
    fn a_cast_pays_the_grant_it_numbers() {
        let mut grants = KeyedGrants::NONE;
        assert!(grants.add(grant("{G}{W}{U}")));
        assert!(grants.add(grant("{G}{W}{U}")), "the same grant again");
        let costs = Castings::NONE.with_keyed(0);
        let paid: Vec<_> = costs.paid(&Face::EMPTY, &grants).collect();
        assert_eq!(
            paid,
            [CastingOption::keyed(
                CostKeyword::WebSlinging,
                mana("{G}{W}{U}")
            )]
        );
        assert!(
            costs
                .kinds(&Face::EMPTY, &grants)
                .contains(CastingKind::WebSlinging)
        );
    }

    /// Primal Prayers' and Leyline of Mutation's costs, which no keyword names, are each told
    /// apart, and each may be paid with a granted retrace.
    #[test]
    fn different_costs_of_one_sort_have_numbers_of_their_own() {
        const ENERGY: &[CostPart] = &[CostPart::PayCounters(CounterKind::Energy, 1)];
        let cost = |mana_cost| KeyedGrant {
            keyword: GrantedKeyword::Cost,
            cost: mana(mana_cost),
            parts: &[],
        };
        let energy = KeyedGrant {
            parts: ENERGY,
            ..cost("{0}")
        };
        let all = [cost("{W}{U}{B}{R}{G}"), energy, cost("{0}"), cost("{2}")];
        let mut grants = KeyedGrants::NONE;
        for grant in all {
            assert!(grants.add(grant) && grants.add(grant));
        }
        assert!(!grants.add(cost("{3}")), "no number is left");
        assert!(grants.add(all[3]), "one it has already");
        for (grant, retraces) in all.into_iter().zip([true, true, false, false]) {
            let (number, _) = (grants.iter())
                .find(|&(_, given)| given == grant)
                .expect("a number of its own");
            assert_eq!(Castings::retraces_with(number), retraces);
            let costs = Castings::only(1).with_keyed(number);
            let paid: Vec<_> = costs.paid(&LISTS_TWO, &grants).collect();
            assert_eq!(paid, [CastingOption::Bargain, grant.option(LISTS_TWO.cost)]);
        }
    }
}
