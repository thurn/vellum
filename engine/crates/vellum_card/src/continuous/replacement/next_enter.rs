//! How the next permanents to enter do so ([`Replaced::NextEnter`]), and where one that was not cast
//! goes instead.

use super::{Replaced, Replacement, Rewrite};
use crate::characteristics::{Keywords, Subtype};
use crate::counter::CounterKind;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::GrantIx;

impl Replacement {
    /// "If [objects] would enter and it wasn't cast, put it into [instead] instead": "If a
    /// nontoken creature would enter and it wasn't cast, exile it instead."
    pub const fn enters_not_cast(objects: &'static Filter, instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: true,
            },
            rewrite: Rewrite::ToZone(instead),
        }
    }

    /// "Each [objects] that wasn't cast from your hand enters with [count] additional [kind]
    /// counters on it" ([CR 614.1c], [CR 614.12]).
    pub const fn enters_not_cast_with_counters(
        objects: &'static Filter,
        kind: CounterKind,
        count: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::EntersNotCastFromHand(objects),
            rewrite: Rewrite::EntersWithCounters(kind, count),
        }
    }

    /// "The next time one or more [objects] enter this turn, each enters with [n] additional [kind]
    /// counters on it" ([CR 614.1c]): "Effects that read “[This permanent] enters with . . . ,”
    /// “As [this permanent] enters . . . ,” or “[This permanent] enters as . . . ” are replacement
    /// effects." It is started by [`crate::Effect::ReplaceUntil`] and never a static ability. It
    /// applies to every such object of the first event that has one, and that event ends it. The
    /// filter is read for "you", the controller of the spell or ability that started it, of the
    /// object as it would exist on the battlefield (see CR 614.12). The amount is
    /// [`Amount::Fixed`].
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    pub const fn next_enter_with_counters(
        objects: &'static Filter,
        kind: CounterKind,
        n: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::NextEnter(objects),
            rewrite: Rewrite::EntersWithCounters(kind, n),
        }
    }

    /// "The next time one or more [objects] enter this turn, they enter as copies of [of]"
    /// ([CR 614.1c]), started and used up as [`Replacement::next_enter_with_counters`] is. `of`
    /// names one permanent, a target of the spell or ability that starts it. The permanents have
    /// its copiable values as they are when they enter ([CR 707.2]): "When copying an object, the
    /// copy acquires the copiable values of the original object’s characteristics", or as they last
    /// were on the battlefield if it has left (see CR 608.2h). What the copied card says of its own
    /// entering applies to them (see CR 707.5), and what they themselves said of theirs does not.
    /// A permanent that enters face down stays so (see CR 708.10). Mystic Reflection.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    pub const fn next_enter_as_copies_of(objects: &'static Filter, of: Objects) -> Replacement {
        Replacement {
            replaces: Replaced::NextEnter(objects),
            rewrite: Rewrite::EnterAsCopyOf(of),
        }
    }

    /// "[Objects] enter as a copy of enchanted creature" ([CR 614.1c]), a static ability of an Aura:
    /// each object that enters while the Aura is on the battlefield has the copiable values of what
    /// the Aura enchants as it enters ([CR 707.2]), as [`Replacement::next_enter_as_copies_of`]
    /// gives them, and keeps them once the Aura has left. The filter is read for the Aura's
    /// controller, of the object as it would exist on the battlefield (see CR 614.12). Infinite
    /// Reflection.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    pub const fn enter_as_copies_of_host(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EnterAsCopyOf(Objects::AttachedTo),
        }
    }

    /// "[Objects] enter as a copy of this creature" ([CR 614.1c]), a static ability: each object
    /// that enters while the permanent with the ability is on the battlefield has that permanent's
    /// copiable values as it enters ([CR 707.2]), and so has this ability too. The rest is as for
    /// [`Replacement::enter_as_copies_of_host`]. It never applies to its own permanent, nor to what
    /// enters at the same time (see CR 614.12). Essence of the Wild.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    pub const fn enter_as_copies_of_this(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EnterAsCopyOf(Objects::This),
        }
    }

    /// The permanent that a replacement started by [`crate::Effect::ReplaceUntil`] has objects
    /// enter as copies of ([`Rewrite::EnterAsCopyOf`]).
    pub(crate) const fn lasting_original(&self) -> Option<&Objects> {
        if let Rewrite::EnterAsCopyOf(of) = &self.rewrite {
            Some(of)
        } else {
            None
        }
    }

    /// The players whose next roll a replacement started by [`crate::Effect::ReplaceUntil`] is
    /// about ([`Replacement::extra_die_you_ignore`]).
    pub const fn lasting_players(&self) -> Option<&Players> {
        if let Replaced::RollDie(players) = &self.replaces {
            Some(players)
        } else {
            None
        }
    }

    /// The filter of the objects that a replacement started by [`crate::Effect::ReplaceUntil`] is
    /// about: those put into a zone, dying, given counters or entering.
    pub(crate) const fn lasting_objects(&self) -> Option<&'static Filter> {
        if let Replaced::PutInto(filter, _)
        | Replaced::Dies(filter)
        | Replaced::NextEnter(filter)
        | Replaced::Enters {
            objects: filter, ..
        }
        | Replaced::Counters {
            objects: filter, ..
        } = self.replaces
        {
            Some(filter)
        } else {
            None
        }
    }

    /// "Each other [objects] enters with an additional [n] [kind] counters on it": Grumgully,
    /// the Generous's "Each other non-Human creature you control enters with an additional
    /// +1/+1 counter on it." and Metallic Mimic's "Each other creature you control of the chosen
    /// type ...". The filter is read for the permanent's controller, of the entering object as
    /// it would exist on the battlefield ([CR 614.12]): "To determine which replacement effects
    /// apply and how they apply, check the characteristics of the permanent as it would exist
    /// on the battlefield". The permanent with the ability is not yet on the battlefield as it
    /// enters itself, so its own ability never gives it counters. The amount is
    /// [`Amount::Fixed`], [`Amount::PlayersWho`] ("for each opponent who lost life this turn"),
    /// the lands that entered under your control this turn, or an [`Amount::Count`] of permanents
    /// ("for each Angel you already control": Giada, Font of Hope), which counts the permanent
    /// with the ability and not the one entering, or an [`PaidAmount::ManaSpentFrom`] of
    /// [`Objects::Those`], the permanent entering: "for each mana from a Treasure spent to cast
    /// them" (Kalain, Reclusive Painter), or the [`Amount::Power`] or [`Amount::Toughness`] of
    /// [`Objects::This`], read as the other permanent enters: "a number of additional +1/+1
    /// counters on it equal to [this creature]'s toughness" (Arwen, Weaver of Hope), or the
    /// [`Amount::Counters`] of [`Objects::This`], read the same way: "an additional X +1/+1
    /// counters on it, where X is the number of +1/+1 counters on this creature" (Bloodspore
    /// Thrinax). The card table refuses any other.
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    pub const fn others_enter_with_counters(
        objects: &'static Filter,
        kind: CounterKind,
        n: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersWithCounters(kind, n),
        }
    }

    /// "For each kind of counter on [`source`], each other [objects] enters with a counter of that
    /// kind on it" ([`Rewrite::WithEachCounterKindOn`]): one counter of each kind, however many the
    /// source has (see [CR 122.1]). The filter is read as for
    /// [`Replacement::others_enter_with_counters`], and the kinds as the other permanent enters. The
    /// source gives itself none, and gives none to what enters at the same time (see
    /// [CR 614.12]). The definition check takes [`Objects::This`] as the source and refuses any
    /// other. Blue, Loyal Raptor.
    ///
    /// [`source`]: Rewrite::WithEachCounterKindOn
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    pub const fn others_enter_with_each_counter_kind_on(
        source: Objects,
        objects: &'static Filter,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::WithEachCounterKindOn(source),
        }
    }

    /// [`Replacement::others_enter_with_counters`], and each is a `subtype` in addition to its
    /// other types ([`Rewrite::EntersWithCountersAs`]). The amount is [`Amount::Power`] of
    /// [`Objects::This`], read as the other permanent enters.
    pub const fn others_enter_as(
        objects: &'static Filter,
        kind: CounterKind,
        n: &'static Amount,
        subtype: Subtype,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersWithCountersAs(kind, n, subtype),
        }
    }

    /// [`Replacement::enters_with_counters`], and it enters with `keywords` for as long as it
    /// stays on the battlefield ([`Rewrite::EntersWithCountersAnd`]).
    pub const fn enters_with_counters_and(
        kind: CounterKind,
        n: &'static Amount,
        keywords: Keywords,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::ThisEnters,
            rewrite: Rewrite::EntersWithCountersAnd(kind, n, keywords),
        }
    }

    /// "It enters with that many counters on it and with this ability"
    /// ([`Rewrite::EntersWithCountersAndAbility`]): the ability at `grant` of the face's
    /// [`crate::Face::grants`], counting from 0 as [`crate::Modification::grant`] does. An effect
    /// that begins as it enters gives it, so an effect that later removes all abilities removes it,
    /// and it is not one of the copiable values. The replacement ability must apply only if one kicker
    /// was paid ([`crate::Condition::Paid`]). Anavolver's "with a +1/+1 counter on it and with
    /// "Pay 3 life: Regenerate this creature.""
    pub const fn enters_with_counters_and_ability(
        kind: CounterKind,
        n: &'static Amount,
        grant: u8,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::ThisEnters,
            rewrite: Rewrite::EntersWithCountersAndAbility(kind, n, GrantIx::new(grant)),
        }
    }
}
