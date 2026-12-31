//! What an object shares with others a resolution names: a card type, a name, a creature type or a
//! color. An object that has left is read as it last was.
//!
//! Implements: none. It carries out rules that other modules implement.

use vellum_card::{Objects, SharedQuality, Types};
use vellum_kernel::filter::{Names, same_name};

use crate::casting::splice;
use crate::interpret::Scene;
use crate::layout::Layout;
use crate::state::Zone;

impl<L: Layout> Scene<'_, L> {
    /// The card types that one or more of the objects `named` names have, whose bits a
    /// [`Filter::SharesCardTypeWith`] reads of X. What the ability triggered on, a spell or a
    /// permanent, is read as it is or as it last was in its zone (see [CR 608.2h]): "if it's no
    /// longer in that zone ... the effect uses the object's last known information." So are a
    /// target that an instruction moved, also as [`Objects::Each`], and what one sacrificed
    /// ([`Objects::Sacrificed`]): a land that had become a creature shares a type with creatures.
    /// So is the permanent a cost took ([`Objects::Paid`]).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(crate) fn types_among(&self, named: Objects) -> vellum_card::Types {
        if named == Objects::TriggeredOn
            && let Some(types) = self.departed_triggered_on_types()
        {
            return types;
        }
        // "A permanent ... that shares a card type with the sacrificed permanent", which a cost
        // took and which has left.
        if let Objects::Paid(_) = named
            && self.paid_gone()
        {
            let row = self.paid_object().and_then(|paid| self.s.last_known(paid));
            return row.map_or(vellum_card::Types::NONE, |row| row.derived.types);
        }
        if named == Objects::Sacrificed {
            return self.sacrificed_types();
        }
        let moved = (self.moved(named)).fold(vellum_card::Types::NONE, |types, known| {
            types.union(known.types)
        });
        let known = self
            .revealed_discards(named)
            .fold(moved, |types, (_, card)| types.union(card.types(self.t)));
        (self.objects(named))
            .one_per_stack()
            .fold(known, |types, slot| {
                let last = (named == Objects::Each)
                    .then(|| self.target_moved(slot))
                    .flatten();
                let its = last.map_or_else(|| self.s.types(self.t, slot), |known| known.types);
                types.union(its)
            })
    }

    /// Whether the object in `slot` has a permanent type (see CR 110.4) in common with one of the
    /// objects `others` names, one that has left being read as [`Scene::types_among`] reads it.
    pub(super) fn shares_a_permanent_type(&self, slot: L::Slot, others: Objects) -> bool {
        let shared = self.s.types(self.t, slot).0 & self.types_among(others).0;
        shared & vellum_card::Types::PERMANENT.0 != 0
    }

    /// Whether the permanent in `slot` could produce a type of mana that one of the objects `others`
    /// names could (see CR 106.7). What the ability triggered on is read as it last was, once it has
    /// left (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn shares_a_type_of_mana(&self, slot: L::Slot, others: Objects) -> bool {
        let (s, t) = (self.s, self.t);
        let kinds = if others == Objects::TriggeredOn
            && let Some(row) = self.departed_triggered_on_row()
        {
            crate::mana::could_have_produced(s, t, row)
        } else {
            (self.objects(others))
                .one_per_stack()
                .fold(0, |kinds, other| {
                    kinds | crate::mana::permanent_could_produce(s, t, other)
                })
        };
        kinds != 0 && crate::mana::permanent_could_produce(s, t, slot) & kinds != 0
    }

    /// Whether the object in `slot` has the power or the toughness, whichever `qualities` asks for,
    /// that the ability's source last had, once that source has left (see CR 608.2h). False while it
    /// was no creature then, and so had neither (see CR 208.3), and while it is still there, where [`vellum_kernel::filter::shares_one_of`] compares the two.
    pub(super) fn shares_departed_size(
        &self,
        slot: L::Slot,
        qualities: &[SharedQuality],
        others: Objects,
    ) -> bool {
        let sizes = [SharedQuality::Power, SharedQuality::Toughness];
        if others != Objects::This
            || !qualities.iter().any(|quality| sizes.contains(quality))
            || !self.objects(others).is_empty()
        {
            return false;
        }
        let source = self.subject.of.source;
        let Some(row) = source.and_then(|object| self.s.last_known(object)) else {
            return false;
        };
        let creature = Types::CREATURE;
        if !row.derived.types.intersects(creature)
            || !self.s.types(self.t, slot).intersects(creature)
        {
            return false;
        }
        (qualities.contains(&SharedQuality::Power)
            && self.s.power(self.t, slot) == { row.derived.power })
            || (qualities.contains(&SharedQuality::Toughness)
                && self.s.toughness(self.t, slot) == { row.derived.toughness })
    }

    /// The card types of the object the ability triggered on, once it has left its zone, as it
    /// last existed there: a spell from the row kept as it left the stack, a permanent from its
    /// last-known row. None while it is still there, or with neither row.
    #[cold]
    #[inline(never)]
    pub(crate) fn departed_triggered_on_types(&self) -> Option<vellum_card::Types> {
        let object = self.subject.info.object?;
        if self.s.is_present(object) {
            return None;
        }
        (self.s.departed_spell(object).map(|spell| spell.types))
            .or_else(|| self.s.last_known(object).map(|row| row.derived.types))
    }

    /// Whether the object in `slot` has a name in common with one of the objects `others`
    /// names (see [CR 201.2a]): "Two or more objects have the same name if they have at least
    /// one name in common, even if one or more of those objects have additional names." A split
    /// card off the stack has both of its halves' names, a copy has the name it copied, and a
    /// permanent whose name an effect set has only that one (see CR 612.8). A target the effect
    /// has already moved is read as it was last known (see [CR 608.2h]): "if it's no longer in
    /// that zone, ... the effect uses the object's last known information." So is the card a cost
    /// took ([`Objects::Paid`]) that has moved again since, an ability's own source that has
    /// left, such as a countered spell whose ripple is still on the stack, and "that creature" of
    /// an ability that triggered as it left the battlefield.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub(super) fn shares_a_name(&self, slot: L::Slot, others: Objects) -> bool {
        let names = self.s.names_of(self.t, slot);
        if let Objects::Paid(_) = others
            && self.paid_gone()
        {
            let row = self.paid_object().and_then(|paid| self.s.last_known(paid));
            return row.is_some_and(|row| same_name(names, row.names(self.t)));
        }
        self.objects(others)
            .any(|other| same_name(names, self.s.names_of(self.t, other)))
            || self
                .moved(others)
                .any(|known| same_name(names, known.names(self.t)))
            || matches!(others, Objects::This | Objects::TriggeredOn)
                && self
                    .departed_names(others)
                    .is_some_and(|known| same_name(names, known))
    }

    /// The names that `of`, the ability's source or the object it triggered on, had as it left its
    /// zone, once it has left (see CR 608.2h): a spell's as it was on the stack, and any other
    /// object's from its last-known row.
    #[cold]
    #[inline(never)]
    pub(super) fn departed_names(&self, of: Objects) -> Option<Names> {
        let left = self.departed_permanent(of)?;
        Some(match self.s.departed_spell(left) {
            Some(spell) => spell.names(self.t),
            None => self.s.last_known(left)?.names(self.t),
        })
    }

    /// Whether the object in `slot` has the same name as a card spliced onto one of `spells`: one
    /// still on the stack, or a target the effect has moved, with the cards it had there (see CR
    /// 608.2h). A spell loses its splice changes as it leaves the stack (see CR 702.47e).
    #[cold]
    #[inline(never)]
    pub(super) fn is_named_as_spliced(&self, slot: L::Slot, spells: Objects) -> bool {
        let names = self.s.names_of(self.t, slot);
        let on_stack = self.objects(spells) & self.s.in_zone(Zone::Stack);
        on_stack.any(|spell| splice::has_name_of_spliced(self.s, self.t, spell, names))
            || (self.moved_places(spells)).any(|place| {
                (self.registers.spliced.iter())
                    .any(|&(of, card)| of == place && splice::is_named_as::<L>(self.t, card, names))
            })
    }

    /// Whether the object in `slot` has a creature type in common with one of the objects `others`
    /// names (see CR 205.3m). A target the effect has already moved is read from its saved
    /// subtypes, and a source or triggering object that has left the battlefield is read from its
    /// last-known information (see [CR 608.2h]). So is the permanent a cost took
    /// ([`Objects::Paid`]), such as "the sacrificed creature", and of several that it took each
    /// must have a type in common: "shares a creature type with each creature tapped this way".
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    pub(super) fn shares_creature_type(&self, slot: L::Slot, others: Objects) -> bool {
        let mine = vellum_kernel::filter::creature_types(self.s, self.t, slot);
        if let Objects::Paid(_) = others {
            return self.shares_creature_type_with_each_paid(mine);
        }
        // A creature that convoked the spell and has left since is one of them, as it last was.
        if others == Objects::Convoked
            && let Some(spell) = self.source()
            && self.s.departed_convokers(spell.slot).any(|row| {
                let theirs = row.derived.subtypes;
                vellum_kernel::filter::subtypes_share_creature_type(self.t, mine, theirs)
            })
        {
            return true;
        }
        // The creature that died is compared as it last existed, not as the card it became
        // (see CR 608.2h).
        if others == Objects::TriggeredOn
            && let Some(object) = self.subject.info.object
            && self.s.permanent(object).is_none()
            && let Some(row) = self.s.last_known(object)
        {
            return vellum_kernel::filter::subtypes_share_creature_type(
                self.t,
                mine,
                row.derived.subtypes,
            );
        }
        let live = self.objects(others);
        let has_live = !live.is_empty();
        if live.any(|other| {
            let theirs = vellum_kernel::filter::creature_types(self.s, self.t, other);
            vellum_kernel::filter::subtypes_share_creature_type(self.t, mine, theirs)
        }) {
            return true;
        }
        let mut has_moved = false;
        for known in self.moved(others) {
            has_moved = true;
            if let Some(copiable) = known.copiable
                && vellum_kernel::filter::subtypes_share_creature_type(
                    self.t,
                    mine,
                    copiable.subtypes(self.t),
                )
            {
                return true;
            }
        }
        if !has_live && !has_moved {
            let departed = if others == Objects::This {
                self.subject.of.source
            } else if others == Objects::TriggeredOn {
                self.subject.info.object
            } else {
                None
            };
            if let Some(row) = departed.and_then(|object| self.s.last_known(object)) {
                return vellum_kernel::filter::subtypes_share_creature_type(
                    self.t,
                    mine,
                    row.derived.subtypes,
                );
            }
        }
        false
    }

    /// Whether the object in `slot` has a color in common with one of the objects `others` names
    /// (see CR 105.2). A colorless object shares a color with nothing. A target the effect has
    /// already moved, a source or triggering object that has left the battlefield and the
    /// permanent a cost took are read as last known (see [CR 608.2h]): "the effect uses the
    /// object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    pub(super) fn shares_a_color(&self, slot: L::Slot, others: Objects) -> bool {
        let mine = self.s.colors(self.t, slot);
        if mine.is_empty() {
            return false;
        }
        if let Objects::Paid(_) = others
            && self.paid_gone()
        {
            let row = self.paid_object().and_then(|paid| self.s.last_known(paid));
            return row.is_some_and(|row| mine.intersects(row.derived.colors));
        }
        let live = self.objects(others);
        if live.any(|other| mine.intersects(self.s.colors(self.t, other)))
            || self
                .moved(others)
                .any(|known| mine.intersects(known.colors))
        {
            return true;
        }
        if !live.is_empty() || self.moved(others).next().is_some() {
            return false;
        }
        let departed = if others == Objects::This {
            self.subject.of.source
        } else if others == Objects::TriggeredOn {
            self.subject.info.object
        } else {
            None
        };
        (departed.and_then(|object| self.s.last_known(object)))
            .is_some_and(|row| mine.intersects(row.derived.colors))
    }
}
