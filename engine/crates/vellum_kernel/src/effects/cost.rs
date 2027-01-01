//! What effects make one spell cost ([`CostChange`]).
//!
//! Implements: none. Stores the cost changes that casting reads (see CR 601.2f).

use vellum_card::{Colors, CounterKind, ManaColor};

use super::{Affects, Kinds, Payload};
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::rule_changes::RuleId;
use crate::state::State;

/// A change to what the affected spell costs, applied as its total cost is determined
/// (see [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)): "The total cost is the
/// mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs
/// and cost increases, and minus all cost reductions."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CostChange {
    /// It costs this much generic mana more.
    Increase(u8),
    /// It costs this much generic mana less, as the permission it was cast under from exile says
    /// ([`Governed::PlayExiledWithThisForLess`](vellum_card::Governed)).
    Decrease(u8),
    /// Its cost includes "waterbend" of this much generic mana, which its caster pays rather than
    /// its mana cost: it costs this much more than the mana cost they do not pay, and they may
    /// tap an artifact or creature rather than pay each of it (see CR 701.67a).
    Waterbend(u8),
    /// "Mana of any type can be spent to cast" it: every symbol of its cost may be paid with any
    /// mana ([`vellum_card::ManaCost::as_any_type`]).
    AnyType,
    /// "You may spend mana as though it were mana of any type to pay that spell's mana cost": the
    /// symbols of its mana cost, and of no additional cost, may be paid with any mana. With `used`
    /// its caster chose it, which used the effect up, and before that they still may.
    AnyTypeOnce { used: bool },
    /// Colorless mana can be spent to cast it "as though it were mana of any color": it may pay
    /// each colored symbol of its cost ([`vellum_card::ManaCost::paid_with_colorless`]).
    ColorlessAnyColor,
    /// Life equal to its mana value is paid rather than its mana cost, an alternative cost
    /// (see CR 118.9), as the rule change that let it be cast from the top of a library or from
    /// among the cards a permanent exiled says (`vellum_card`'s
    /// [`Governed::CastFromLibraryTop`](vellum_card::Governed) and `CastExiledWithThis`).
    LifeForMana,
    /// This many counters of this kind are paid by its caster rather than its mana cost, an
    /// alternative cost (see CR 118.9): as many as its mana value where the offer to cast it says
    /// so (`vellum_card`'s [`CastTerms::counters_for_mana_value`](vellum_card::CastTerms)).
    PaysCounters { kind: CounterKind, count: u8 },
    /// It was cast from a graveyard as this rule change allows (`vellum_card`'s
    /// [`Governed::CastFromGraveyard`](vellum_card::Governed)), which may ask for life beside its
    /// other costs (see CR 118.8) and may have the permanent it becomes enter with a counter.
    FromGraveyard(RuleId),
    /// It was cast from a graveyard as a spell of this card type, by its place in
    /// [`crate::chosen::CARD_TYPES`], under a permission for one of each permanent type
    /// ([`vellum_card::Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`]).
    GraveyardType(u8),
    /// "You may spend mana as though it were mana of any color to cast" it: every symbol of its
    /// cost but `{C}` may be paid with any mana ([`vellum_card::ManaCost::in_any_color`]).
    AnyColor,
    /// "You may spend mana from snow sources as though it were mana of any color to cast" it:
    /// every symbol of its cost but `{C}` may be paid with any mana of a snow source.
    SnowAnyColor,
    /// Its caster paid 2 life this many times for it to cost as many fewer symbols of this color,
    /// as `vellum_card`'s [`Governed::LifeForLess`](vellum_card::Governed) lets them.
    LifeForLess { color: ManaColor, times: u8 },
    /// "You may spend white mana as though it were mana of any color. You may spend other mana only
    /// as though it were colorless mana.", of a spell its caster cast so: mana of this color pays
    /// every colored symbol of its cost, and other mana none
    /// ([`vellum_card::ManaCost::paid_only_as`]).
    OnlyAs(ManaColor),
    /// It has the affinity that the permission it was cast under gives it
    /// ([`CastTerms::with_affinity`](vellum_card::CastTerms::with_affinity)), which the card that
    /// gave the permission names. A copy of the spell has none.
    Affinity,
    /// "You may spend white mana as though it were red mana.", of a spell its caster cast so: mana of
    /// the color `from` pays the symbols of its cost that mana of any of the colors in `to` does
    /// ([`vellum_card::ManaCost::ways_with_color_as`]).
    ColorAs { from: ManaColor, to: Colors },
    /// The offer it was cast under, or the permission its caster chose to cast it from a graveyard
    /// under, limits the spell it may be, and the text of the spell allows this value of X within
    /// that limit: one effect for each. A spell with none may have any value its text gives it.
    OfferedX(u8),
}

impl<L: Layout> State<L> {
    /// The generic mana the cost changes on the spell `object` add to its cost
    /// (see [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "plus all additional
    /// costs and cost increases"). With no cost change live on any object, one AND.
    #[inline]
    pub fn cost_increase(&self, object: ObjectRef<L>) -> u64 {
        let affected = Affects::object(object);
        self.effects
            .of(Kinds::COST)
            .iter()
            .filter(|e| e.affected == affected)
            .fold(0, |total, e| {
                if let Payload::Cost(CostChange::Increase(n) | CostChange::Waterbend(n)) = e.payload
                {
                    total + u64::from(n)
                } else {
                    total
                }
            })
    }

    /// The generic mana that the permission the spell `object` was cast under takes off its cost
    /// ([`CostChange::Decrease`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn cost_decrease(&self, object: ObjectRef<L>) -> u8 {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(|e| e.affected == affected)
            .find_map(|e| {
                if let Payload::Cost(CostChange::Decrease(n)) = e.payload {
                    Some(n)
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    /// The colors that the caster of the spell `object` paid life for fewer symbols of, each with how
    /// many times ([`CostChange::LifeForLess`]).
    pub fn symbols_less_for_life(
        &self,
        object: ObjectRef<L>,
    ) -> impl Iterator<Item = (ManaColor, u8)> + '_ {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(move |e| e.affected == affected)
            .filter_map(|e| {
                if let Payload::Cost(CostChange::LifeForLess { color, times }) = e.payload {
                    Some((color, times))
                } else {
                    None
                }
            })
    }

    /// The card whose permission has the spell `object` cost more, if one does
    /// ([`CostChange::Increase`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn cost_increased_by(&self, object: ObjectRef<L>) -> Option<L::Card> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .find(|e| {
                e.affected == affected
                    && matches!(e.payload, Payload::Cost(CostChange::Increase(_)))
            })
            .map(|e| e.source)
    }

    /// The card whose permission has the spell `object` have affinity, if one does
    /// ([`CostChange::Affinity`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn affinity_given_by(&self, object: ObjectRef<L>) -> Option<L::Card> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .find(|e| e.affected == affected && e.payload == Payload::Cost(CostChange::Affinity))
            .map(|e| e.source)
    }

    /// How much of the generic mana in the cost of the spell `object` its caster may tap
    /// artifacts and creatures for, as the permission it was cast by says
    /// ([`CostChange::Waterbend`]).
    #[inline]
    pub fn cost_waterbend(&self, object: ObjectRef<L>) -> u8 {
        let affected = Affects::object(object);
        self.effects
            .of(Kinds::COST)
            .iter()
            .filter(|e| e.affected == affected)
            .fold(0, |total: u8, e| {
                if let Payload::Cost(CostChange::Waterbend(n)) = e.payload {
                    total.saturating_add(n)
                } else {
                    total
                }
            })
    }

    /// Whether mana of any type can be spent to cast the spell `object`
    /// ([`CostChange::AnyType`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn paid_with_any_type(&self, object: ObjectRef<L>) -> bool {
        self.has_cost_change(object, CostChange::AnyType)
    }

    /// Whether mana of any type may pay the mana cost of the spell `object`, by an effect that serves
    /// one spell ([`CostChange::AnyTypeOnce`]), and if so whether its caster has chosen that. With no
    /// cost change live on any object, one AND.
    #[inline]
    pub fn paid_with_any_type_once(&self, object: ObjectRef<L>) -> Option<bool> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(|e| e.affected == affected)
            .find_map(|e| {
                if let Payload::Cost(CostChange::AnyTypeOnce { used }) = e.payload {
                    Some(used)
                } else {
                    None
                }
            })
    }

    /// Whether the offer the spell `object` was cast under lets its X be `x`
    /// ([`CostChange::OfferedX`]): any value where no offer limited it.
    #[cold]
    #[inline(never)]
    pub fn offer_allows_x(&self, object: ObjectRef<L>, x: u64) -> bool {
        let affected = Affects::object(object);
        let mut limited = false;
        for e in (self.effects.of(Kinds::COST).iter()).filter(|e| e.affected == affected) {
            if let Payload::Cost(CostChange::OfferedX(allowed)) = e.payload {
                if u64::from(allowed) == x {
                    return true;
                }
                limited = true;
            }
        }
        !limited
    }

    /// Sets how many counters the caster of the spell `object` pays rather than its mana cost
    /// ([`CostChange::PaysCounters`]).
    #[cold]
    #[inline(never)]
    pub fn set_counters_for_cost(&mut self, object: ObjectRef<L>, count: u8) {
        let affected = Affects::object(object);
        for e in self.effects.entries.as_mut_slice() {
            if e.affected == affected
                && let Payload::Cost(CostChange::PaysCounters { kind, .. }) = e.payload
            {
                e.payload = Payload::Cost(CostChange::PaysCounters { kind, count });
            }
        }
    }

    /// Settles for the spell `object` whether its caster uses the effect that serves one spell
    /// ([`CostChange::AnyTypeOnce`]). The effect itself is the caller's to end.
    #[cold]
    #[inline(never)]
    pub fn settle_any_type_once(&mut self, object: ObjectRef<L>, used: bool) {
        let affected = Affects::object(object);
        let undecided = Payload::<L>::Cost(CostChange::AnyTypeOnce { used: false });
        if used {
            for e in self.effects.entries.as_mut_slice() {
                if e.affected == affected && e.payload == undecided {
                    e.payload = Payload::Cost(CostChange::AnyTypeOnce { used: true });
                }
            }
        } else {
            let done = (self.effects).end(|e| !(e.affected == affected && e.payload == undecided));
            self.settle_ended(done);
        }
    }

    /// Whether colorless mana can be spent as though it were mana of any color to cast the spell
    /// `object` ([`CostChange::ColorlessAnyColor`]). With no cost change live on any object, one
    /// AND.
    #[inline]
    pub fn paid_with_colorless(&self, object: ObjectRef<L>) -> bool {
        self.has_cost_change(object, CostChange::ColorlessAnyColor)
    }

    /// Whether mana can be spent as though it were mana of any color to cast the spell `object`
    /// ([`CostChange::AnyColor`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn paid_with_any_color(&self, object: ObjectRef<L>) -> bool {
        self.has_cost_change(object, CostChange::AnyColor)
    }

    /// The color whose mana pays for the spell `object` as though it were mana of another color, and
    /// those others ([`CostChange::ColorAs`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn paid_with_color_as(&self, object: ObjectRef<L>) -> Option<(ManaColor, Colors)> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(|e| e.affected == affected)
            .find_map(|e| {
                if let Payload::Cost(CostChange::ColorAs { from, to }) = e.payload {
                    Some((from, to))
                } else {
                    None
                }
            })
    }

    /// The color whose mana alone pays the colored symbols of the spell `object`
    /// ([`CostChange::OnlyAs`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn paid_only_as(&self, object: ObjectRef<L>) -> Option<ManaColor> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(|e| e.affected == affected)
            .find_map(|e| {
                if let Payload::Cost(CostChange::OnlyAs(color)) = e.payload {
                    Some(color)
                } else {
                    None
                }
            })
    }

    /// Whether mana from snow sources can be spent as though it were mana of any color to cast the
    /// spell `object` ([`CostChange::SnowAnyColor`]). With no cost change live on any object, one
    /// AND.
    #[inline]
    pub fn paid_with_snow_as_any_color(&self, object: ObjectRef<L>) -> bool {
        self.has_cost_change(object, CostChange::SnowAnyColor)
    }

    /// The rule change that let the spell `object` be cast from a graveyard, if one did
    /// ([`CostChange::FromGraveyard`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn cast_from_graveyard_by(&self, object: ObjectRef<L>) -> Option<RuleId> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(|e| e.affected == affected)
            .find_map(|e| {
                if let Payload::Cost(CostChange::FromGraveyard(rule)) = e.payload {
                    Some(rule)
                } else {
                    None
                }
            })
    }

    /// The counters that the caster of the spell `object` pays rather than its mana cost, if they
    /// do ([`CostChange::PaysCounters`]). With no cost change live on any object, one AND.
    #[inline]
    pub fn counters_for_cost(&self, object: ObjectRef<L>) -> Option<(CounterKind, u8)> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(|e| e.affected == affected)
            .find_map(|e| {
                if let Payload::Cost(CostChange::PaysCounters { kind, count }) = e.payload {
                    Some((kind, count))
                } else {
                    None
                }
            })
    }

    /// The card type, by its place in [`crate::chosen::CARD_TYPES`], that the spell `object` is
    /// cast from a graveyard as, if its caster has settled one ([`CostChange::GraveyardType`]).
    /// With no cost change live on any object, one AND.
    #[inline]
    pub fn graveyard_type_of(&self, object: ObjectRef<L>) -> Option<u8> {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::COST).iter())
            .filter(|e| e.affected == affected)
            .find_map(|e| {
                if let Payload::Cost(CostChange::GraveyardType(card_type)) = e.payload {
                    Some(card_type)
                } else {
                    None
                }
            })
    }

    /// Whether the cost change `change` is on the spell `object`. With no cost change live on
    /// any object, one AND.
    #[inline]
    pub fn has_cost_change(&self, object: ObjectRef<L>, change: CostChange) -> bool {
        let affected = Affects::object(object);
        self.effects
            .of(Kinds::COST)
            .iter()
            .any(|e| e.affected == affected && e.payload == Payload::Cost(change))
    }
}
