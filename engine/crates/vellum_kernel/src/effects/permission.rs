//! Casting permissions in the Effects store.
//!
//! Implements: none. Records which card each player may cast and on what terms.

use std::num::NonZeroU16;

use vellum_card::{
    CastTerms, Colors, Face, FaceIx, ManaColor, PermitStatus, Subtype, Types, Words,
};

use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::object::ObjectRef;
use crate::store::Duration;
use crate::turn::Turn;

#[cfg(doc)]
use super::Continuous;
use super::{CastLimit, CastReplacement, CostChange};

/// The generic mana a [`Permission`] has its player pay rather than the mana cost, and whether
/// they may tap an artifact or creature rather than pay each of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instead {
    pub generic: u8,
    /// The cost is "waterbend [cost]" (see CR 701.67a).
    pub waterbends: bool,
}

impl Instead {
    /// "By paying {`generic`} rather than its mana cost."
    #[must_use]
    pub const fn pay(generic: u8) -> Instead {
        Instead {
            generic,
            waterbends: false,
        }
    }

    /// "By waterbending {`generic`} rather than paying its mana cost."
    #[must_use]
    pub const fn waterbend(generic: u8) -> Instead {
        Instead {
            generic,
            waterbends: true,
        }
    }
}

/// Which faces of its card a [`Permission`] lets its player cast. No permission says both that
/// it is from an Adventure and which spells it is for, so one byte holds either.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FacesPermitted {
    #[default]
    Any,
    /// The permission from resolving an Adventure only allows the card's normal face
    /// (see [CR 716.3d]): "It can’t be cast as an Adventure this way".
    ///
    /// [CR 716.3d]: https://yawgatog.com/resources/magic-rules/#R7163d
    NotAdventure,
    /// "You may cast instant and sorcery spells from among them": a face that is one
    /// ([`CastTerms::spell`]).
    InstantsAndSorceries,
    /// "You may cast it ... as an Adventure" ([`CastTerms::adventure_only`]): the back face of a
    /// card that has one.
    AdventureOnly,
    /// "You may cast spells with exactly three colors from among them" ([`CastTerms::spell`]): a
    /// face of three colors (see [CR 105.2]). One half of a split card may have fewer
    /// than the card.
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    ThreeColors,
    /// "You may cast a creature spell from among cards exiled with this artifact": a face that is a
    /// creature ([`CastTerms::spell`]), so a creature card's Adventure is not cast under it.
    Creatures,
    /// "You may cast noncreature spells from among those cards" ([`CastTerms::spell`]): a face
    /// that is no creature, so a creature card's Adventure is cast under it.
    Noncreatures,
    /// "You may cast an artifact spell from among them this turn" ([`CastTerms::of_artifacts`]): a
    /// face that is an artifact.
    Artifacts,
    /// "You may cast permanent spells from among them" ([`CastTerms::of_permanents`]): a face
    /// with a permanent card type that isn't a land (see CR 305.9).
    Permanents,
    /// "You may cast red spells from among them" ([`CastTerms::of_one_color`]): a face of this
    /// color. The face is read and not the card, because only the spell must be of the
    /// color (see [CR 601.3e]): "These alternative characteristics replace the object’s
    /// characteristics for this determination." So one face of a modal double-faced card may be
    /// allowed and the other not.
    ///
    /// [CR 601.3e]: https://yawgatog.com/resources/magic-rules/#R6013e
    OfColor(ManaColor),
    /// "You may play lands from among those cards" ([`CastTerms::lands_alone`]): no face is cast.
    Lands,
}

impl FacesPermitted {
    /// The faces that a permission on `terms` allows. The definition check keeps the kind of
    /// spell to these and [`FacesPermitted::OfColor`], whose words the rules read as they start
    /// the permission.
    #[must_use]
    pub const fn of(terms: &CastTerms) -> FacesPermitted {
        if terms.of_instants_and_sorceries() {
            FacesPermitted::InstantsAndSorceries
        } else if terms.of_three_colors() {
            FacesPermitted::ThreeColors
        } else if terms.of_creatures() {
            FacesPermitted::Creatures
        } else if terms.of_noncreatures() {
            FacesPermitted::Noncreatures
        } else if terms.of_artifacts() {
            FacesPermitted::Artifacts
        } else if terms.of_permanents() {
            FacesPermitted::Permanents
        } else if terms.of_lands() {
            FacesPermitted::Lands
        } else if terms.adventure_only {
            FacesPermitted::AdventureOnly
        } else {
            FacesPermitted::Any
        }
    }

    /// The faces of the one color in `color` ([`CastTerms::of_one_color`]).
    #[must_use]
    pub fn of_color(color: Colors) -> FacesPermitted {
        let named = (ManaColor::ALL.into_iter().zip(Colors::EACH))
            .find_map(|(one, each)| color.contains(each).then_some(one));
        match named {
            Some(one) => FacesPermitted::OfColor(one),
            None => unreachable!("the definition check asks for the word of one color"),
        }
    }
}

/// Which mana a [`Permission`] lets its player spend on the spell's cost (see [CR 609.4b]): "If an
/// effect allows a player to spend mana “as though it were mana of any [type or color],” this
/// affects only how the player may pay a cost."
///
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpendAs {
    /// The mana the cost asks for.
    #[default]
    Itself,
    /// Mana of any type for every symbol ([`CastTerms::any_mana`]).
    AnyType,
    /// Mana of any type for every symbol but `{C}` ([`CastTerms::any_color`]).
    AnyColor,
    /// Colorless mana for each colored symbol too ([`CastTerms::colorless_any_color`]).
    ColorlessAsAnyColor,
}

impl SpendAs {
    /// What `terms` say of the mana.
    #[must_use]
    pub const fn of(terms: CastTerms) -> SpendAs {
        if terms.any_mana {
            SpendAs::AnyType
        } else if terms.any_color {
            SpendAs::AnyColor
        } else if terms.colorless_any_color {
            SpendAs::ColorlessAsAnyColor
        } else {
            SpendAs::Itself
        }
    }

    /// The change to what the spell costs that says so while it is on the stack.
    #[must_use]
    pub const fn change(self) -> Option<CostChange> {
        match self {
            SpendAs::Itself => None,
            SpendAs::AnyType => Some(CostChange::AnyType),
            SpendAs::AnyColor => Some(CostChange::AnyColor),
            SpendAs::ColorlessAsAnyColor => Some(CostChange::ColorlessAnyColor),
        }
    }
}

/// Which spells a [`Permission`] lets its player cast without paying their mana costs, an
/// alternative cost (see [CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Free {
    #[default]
    No,
    /// Every spell cast under it is ([`CastTerms::free`]): "You may cast it without paying its
    /// mana cost."
    Every,
    /// Some may be cast so, or for their mana costs: "You may cast Equipment spells this way
    /// without paying their mana costs." Which is on the card that permits it
    /// ([`vellum_card::CardDef::permit_free_for`]).
    Some,
    /// None: every spell cast under it is cast for life equal to its mana value rather than its mana
    /// cost, an alternative cost too ([`CastTerms::pay_life_mana_value`]).
    ForLife,
}

impl Free {
    /// What `free` says of every spell cast.
    #[must_use]
    pub const fn every(free: bool) -> Free {
        if free { Free::Every } else { Free::No }
    }
}

/// What a [`Permission`] lets its player play, and how many cards: any number, or no more than the
/// limit it shares with the permissions that the same instruction gave ([`CastTerms::max_casts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plays<L: Layout = Small> {
    /// Spells alone.
    Spells(Option<CastLimit<L>>),
    /// A land card may be played under it as well as a spell cast
    /// (see [CR 116.2a](https://yawgatog.com/resources/magic-rules/#R1162a)): "To play a land, a
    /// player puts that land onto the battlefield from the zone it was in (usually that
    /// player's hand)."
    Lands {
        /// "Each land played this way enters tapped."
        tapped: bool,
        limit: Option<CastLimit<L>>,
    },
    /// "If you do, it enters tapped." The player can play lands and cast spells. Both lands
    /// and the permanents those spells become enter tapped.
    PermanentsTapped(Option<CastLimit<L>>),
}

impl<L: Layout> Plays<L> {
    /// Spells alone, or with `lands` lands too, which enter untapped.
    #[must_use]
    pub const fn lands_too(lands: bool) -> Plays<L> {
        if lands {
            Plays::Lands {
                tapped: false,
                limit: None,
            }
        } else {
            Plays::Spells(None)
        }
    }

    /// The same cards, no more than `limit` of them.
    #[must_use]
    pub fn limited(self, limit: Option<CastLimit<L>>) -> Plays<L> {
        match self {
            Plays::Spells(_) => Plays::Spells(limit),
            Plays::Lands { tapped, .. } => Plays::Lands { tapped, limit },
            Plays::PermanentsTapped(_) => Plays::PermanentsTapped(limit),
        }
    }

    /// Converts the cast limit to layout `M` after [`Permission::fits`] has checked it.
    pub(crate) fn relayout<M: Layout>(self) -> Plays<M> {
        match self {
            Plays::Spells(limit) => Plays::Spells(limit.map(CastLimit::relayout)),
            Plays::Lands { tapped, limit } => Plays::Lands {
                tapped,
                limit: limit.map(CastLimit::relayout),
            },
            Plays::PermanentsTapped(limit) => {
                Plays::PermanentsTapped(limit.map(CastLimit::relayout))
            }
        }
    }
}

/// A permission to cast the affected card from the zone it is in, with the terms a spell
/// cast under it is cast on
/// (see [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013)): "A player can begin to
/// cast a spell only if a rule or effect allows that player to cast it". It is an entry on
/// one incarnation of the card, so it ends when the card leaves that zone
/// (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)), whatever its duration.
///
/// The terms are about the spell, which is a new object: as it is cast the rules start
/// them on it, a [`Continuous::Cost`] for the increase and a [`Continuous::Move`] for the
/// replacement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Permission<L: Layout = Small> {
    /// Who may cast the card, which need not be its owner.
    pub player: Seat,
    /// Generic mana the spell costs more, as in "A spell cast this way costs {2} more to
    /// cast."
    pub increase: u8,
    /// Which faces of the card it lets its player cast.
    pub faces: FacesPermitted,
    /// Where the spell goes instead as it leaves the stack: "If that spell would be put
    /// into your graveyard, exile it instead.", or flashback's own.
    pub replacement: Option<CastReplacement>,
    /// The turn during which this permission was granted, if it applies only on later turns.
    /// The first turn is number 1, and a type that says so keeps an entry of the store to its
    /// size ([`super::ContinuousEffect`]).
    pub unavailable_on_turn: Option<NonZeroU16>,
    /// Whether the spell is cast without paying its mana cost, an alternative cost
    /// (see [CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)): "Alternative costs
    /// are usually phrased, ... 'You may cast [this object] without paying its mana cost.'"
    pub free: Free,
    /// The spell is cast by paying this much generic mana rather than its mana cost, an
    /// alternative cost too (see [CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)):
    /// "Some spells have alternative costs." Airbend's is {2} (see CR 701.65a). Never with
    /// `free`.
    pub instead: Option<Instead>,
    /// The player may cast the card only during their own turn.
    pub during_your_turn: bool,
    /// Whether a land may be played under it too, or how many spells may be cast.
    pub plays: Plays<L>,
    /// Which mana can be spent to cast the spell. The spell keeps it as a
    /// [`CostChange`](super::CostChange).
    pub spends: SpendAs,
    /// Whether the card is plotted or foretold while the permission lasts, or the spell cast
    /// under it has an affinity.
    pub status: PermitStatus,
}

// A permission that opens immediately, costs its mana cost, plays no land and makes the card
// neither plotted nor foretold hashes as it did before permissions kept those, as does one
// with no cost instead of the mana cost.
impl<L: Layout> std::hash::Hash for Permission<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.player.hash(h);
        self.increase.hash(h);
        (self.faces == FacesPermitted::NotAdventure).hash(h);
        self.replacement.hash(h);
        if let Some(turn) = self.unavailable_on_turn {
            turn.hash(h);
        }
        if self.is_free() || self.plays_land() {
            (self.is_free(), self.plays_land()).hash(h);
        }
        if self.status != PermitStatus::None {
            self.status.hash(h);
        }
        if let Some(Instead {
            generic,
            waterbends,
        }) = self.instead
        {
            // Apart from the turn above, which is hashed alone too.
            (generic, if waterbends { "waterbend" } else { "instead" }).hash(h);
        }
        if self.lands_tapped() {
            "lands tapped".hash(h);
        }
        if self.permanents_tapped() {
            "permanents tapped".hash(h);
        }
        if self.during_your_turn {
            "during your turn".hash(h);
        }
        if self.faces == FacesPermitted::InstantsAndSorceries {
            "instants and sorceries".hash(h);
        }
        if self.faces == FacesPermitted::AdventureOnly {
            "only as an Adventure".hash(h);
        }
        if self.faces == FacesPermitted::ThreeColors {
            "three colors".hash(h);
        }
        if self.faces == FacesPermitted::Creatures {
            "creatures".hash(h);
        }
        if self.faces == FacesPermitted::Noncreatures {
            "noncreatures".hash(h);
        }
        if self.faces == FacesPermitted::Artifacts {
            "artifacts".hash(h);
        }
        if self.faces == FacesPermitted::Permanents {
            "permanents".hash(h);
        }
        if let FacesPermitted::OfColor(color) = self.faces {
            ("of color", color).hash(h);
        }
        if self.faces == FacesPermitted::Lands {
            "lands alone".hash(h);
        }
        match self.spends {
            SpendAs::Itself => {}
            SpendAs::AnyType => "any mana".hash(h),
            SpendAs::AnyColor => "as any color".hash(h),
            SpendAs::ColorlessAsAnyColor => "colorless as any color".hash(h),
        }
        if self.free == Free::Some {
            "some spells free".hash(h);
        }
        if self.is_for_life() {
            "for life".hash(h);
        }
        if let Some(limit) = self.limit() {
            ("limit", limit).hash(h);
        }
    }
}

impl<L: Layout> Permission<L> {
    /// A permission for `player` to cast the card on no terms but the card's own.
    #[must_use]
    pub const fn new(player: Seat) -> Permission<L> {
        Permission {
            player,
            increase: 0,
            faces: FacesPermitted::Any,
            replacement: None,
            unavailable_on_turn: None,
            free: Free::No,
            instead: None,
            during_your_turn: false,
            plays: Plays::Spells(None),
            spends: SpendAs::Itself,
            status: PermitStatus::None,
        }
    }

    /// Whether a land card may be played under it as well as a spell cast.
    #[inline]
    pub fn plays_land(self) -> bool {
        matches!(self.plays, Plays::Lands { .. } | Plays::PermanentsTapped(_))
    }

    /// Whether a land played under it enters tapped.
    #[inline]
    pub fn lands_tapped(self) -> bool {
        matches!(self.plays, Plays::Lands { tapped: true, .. }) || self.permanents_tapped()
    }

    /// Whether every permanent played under it enters tapped, a land or a permanent spell's.
    #[inline]
    pub fn permanents_tapped(self) -> bool {
        matches!(self.plays, Plays::PermanentsTapped(_))
    }

    /// The limit on the cards played under it and the permissions given with it, if they say one
    /// ([`CastTerms::max_casts`]).
    #[inline]
    pub fn limit(self) -> Option<CastLimit<L>> {
        match self.plays {
            Plays::Spells(limit) | Plays::Lands { limit, .. } | Plays::PermanentsTapped(limit) => {
                limit
            }
        }
    }

    /// Whether layout `M` can represent this permission's cast limit group.
    pub(crate) fn fits<M: Layout>(self) -> Result<(), crate::fit::Misfit> {
        if let Some(limit) = self.limit() {
            limit.fits::<M>()?;
        }
        Ok(())
    }

    /// Converts this permission to layout `M` after [`Permission::fits`] has checked it.
    pub(crate) fn relayout<M: Layout>(self) -> Permission<M> {
        Permission {
            player: self.player,
            increase: self.increase,
            faces: self.faces,
            replacement: self.replacement,
            unavailable_on_turn: self.unavailable_on_turn,
            free: self.free,
            instead: self.instead,
            during_your_turn: self.during_your_turn,
            plays: self.plays.relayout(),
            spends: self.spends,
            status: self.status,
        }
    }

    /// Whether this permission's casting window is open on `turn`: it has opened, and the turn
    /// is the player's own if the permission says "during your turn".
    #[inline]
    pub fn available_on(self, turn: &Turn) -> bool {
        self.unavailable_on_turn.map(NonZeroU16::get) != Some(turn.number())
            && (!self.during_your_turn || turn.active() == self.player)
    }

    /// Whether this permission lets its player begin to cast the card now: its window is
    /// open ([`Permission::available_on`]), and a plotted card's only at sorcery speed, which
    /// `as_sorcery` says (see [CR 702.170d]): "A plotted card's owner may cast it from exile
    /// without paying its mana cost during their main phase while the stack is empty during
    /// any turn after the turn in which it became plotted."
    ///
    /// [CR 702.170d]: https://yawgatog.com/resources/magic-rules/#R702170d
    #[inline]
    pub fn available(self, turn: &Turn, as_sorcery: impl FnOnce() -> bool) -> bool {
        self.available_on(turn) && (self.status != PermitStatus::Plotted || as_sorcery())
    }

    /// Whether every spell cast under it is cast without paying its mana cost.
    #[inline]
    pub fn is_free(self) -> bool {
        self.free == Free::Every
    }

    /// Whether every spell cast under it is cast for life equal to its mana value rather than its mana
    /// cost ([`Free::ForLife`]).
    #[inline]
    pub fn is_for_life(self) -> bool {
        self.free == Free::ForLife
    }

    /// Whether the spell's mana cost is not paid: it is cast without paying it, or by paying
    /// another cost ([`Permission::instead`]). Either way the card's own alternative costs can't
    /// be paid (see CR 118.9a), and X is zero (see CR 107.3b). Not of a permission to cast it for life
    /// ([`Permission::is_for_life`]), whose casts are options of their own.
    #[inline]
    pub fn waives_mana_cost(self) -> bool {
        self.is_free() || self.instead.is_some()
    }

    /// The generic mana the permission has its caster pay on top of the mana cost, if that is
    /// paid: the increase, and the cost paid instead of the mana cost. The total cost is the sum
    /// "of the mana cost or alternative cost ... plus all additional costs and cost increases"
    /// (see CR 601.2f), so generic mana paid for either counts alike.
    #[inline]
    pub fn generic(self) -> u8 {
        let instead = self.instead.map_or(0, |instead| instead.generic);
        self.increase.saturating_add(instead)
    }

    /// How much of [`Permission::generic`] its player may tap artifacts and creatures for
    /// (see CR 701.67a).
    #[inline]
    pub fn waterbend(self) -> u8 {
        match self.instead {
            Some(instead) if instead.waterbends => {
                // The increase's saturation leaves no more than the rest of the byte.
                self.generic() - self.increase
            }
            _ => 0,
        }
    }

    /// Whether this is an airbent card's permission, for {2} rather than its mana cost
    /// (see CR 701.65a).
    pub fn is_airbent(self) -> bool {
        let airbent = vellum_card::CastTerms::AIRBENT.instead;
        self.instead == airbent.map(|cost| Instead::pay(cost.generic))
    }

    /// Whether this permission authorizes casting the face `ix` of its card, which is `face`.
    #[inline]
    pub fn allows_face(self, ix: FaceIx, face: &Face) -> bool {
        match self.faces {
            FacesPermitted::Any => true,
            FacesPermitted::NotAdventure => ix != FaceIx::BACK,
            FacesPermitted::InstantsAndSorceries => face.is_instant_or_sorcery(),
            FacesPermitted::Creatures => face.types.contains(Types::CREATURE),
            FacesPermitted::Noncreatures => !face.types.contains(Types::CREATURE),
            FacesPermitted::Artifacts => face.types.contains(Types::ARTIFACT),
            FacesPermitted::Permanents => {
                face.types.intersects(Types::PERMANENT) && !face.types.contains(Types::LAND)
            }
            FacesPermitted::ThreeColors => face.colors.0.count_ones() == 3,
            FacesPermitted::OfColor(color) => face.colors.contains(Colors::EACH[color.index()]),
            FacesPermitted::Lands => false,
            // An Adventure is known by its subtype, which no other back face has.
            FacesPermitted::AdventureOnly => {
                ix == FaceIx::BACK
                    && (face.subtypes.read(&Words::NONE)).contains(Subtype::Adventure)
            }
        }
    }

    /// Whether it is the permission from resolving an Adventure.
    #[inline]
    pub fn on_adventure(self) -> bool {
        self.faces == FacesPermitted::NotAdventure
    }

    /// Whether this permission may authorize casting one face of its card and not another
    /// ([`Permission::allows_face`]).
    #[inline]
    pub fn reads_face(self) -> bool {
        self.faces != FacesPermitted::Any
    }

    /// Whether the card has flashback by it, its flashback cost the card's mana cost
    /// (see [CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "'Flashback
    /// [cost]' means 'You may cast this card from your graveyard if the resulting spell is an
    /// instant or sorcery spell by paying [cost] rather than paying its mana cost'". Paying it
    /// is an alternative cost, so no other can be chosen with it.
    #[inline]
    pub fn is_flashback(self) -> bool {
        self.replacement == Some(CastReplacement::Flashback)
    }
}

/// A casting permission's card, its terms, its duration, and the card whose spell or ability
/// granted it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Permitted<L: Layout = Small> {
    pub card: ObjectRef<L>,
    pub terms: Permission<L>,
    pub duration: Duration,
    pub source: L::Card,
}
