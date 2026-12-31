//! Whether restricted mana may be spent on what a payment is for, read through the words that the
//! mana's source has, or had as it made the mana (see [CR 612.1]): "Some continuous effects change an
//! object's text."
//!
//! A source that has not made its mana reads its text as it is now. Mana in a pool keeps the words
//! that its source had ([`State::mana_words`]). While no text change is in force every word is as
//! printed, which one test says.
//!
//! Implements: none. The module above declares the rules of restricted mana.
//!
//! [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121

use vellum_card::{Ability, AlsoPays, Filter, ManaRestriction, ObjectAbility, Players, ZoneSet};
use vellum_kernel::mana_memory::{RememberedMana, RestrictionId};
use vellum_kernel::reference::Spell;

use super::keyworded::pays_disturb;
use super::source::{has_chosen, may_have_chosen};
use super::spells::{self, spell_has_chosen};
use super::{Paying, Restricted, chosen_type, with_x};
use crate::card::{Face, Words};
use crate::casting::payment_keywords;
use crate::continuous::rule_change;
use crate::filter::Evaluate;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// Where some restricted mana comes from, for what its restriction reads beside its words.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Made<L: Layout> {
    /// A pool holds it: the creature type that its source had chosen
    /// ([`RememberedMana::chosen_type`]), and the one card that it pays for, if it names one
    /// ([`RememberedMana::maker`]).
    Held(u8, Option<ObjectRef<L>>),
    /// The permanent in this slot would make it now.
    By(L::Slot),
}

impl<L: Layout> Made<L> {
    fn chosen_type(self, s: &State<L>) -> u8 {
        match self {
            Made::Held(chosen_type, _) => chosen_type,
            Made::By(slot) => chosen_type(s, slot),
        }
    }
}

impl<L: Layout> Paying<L> {
    /// Whether it is paid to cast the card that was `card` in exile. A spell is the next object that
    /// its card becomes (see CR 400.7), as nothing comes between exile and the stack.
    #[cold]
    #[inline(never)]
    fn casts(&self, s: &State<L>, card: ObjectRef<L>) -> bool {
        if let Some(spell) = self.object {
            let now = s.object_ref(spell.slot());
            return now.slot == card.slot && now.incarnation == card.incarnation.wrapping_add(1);
        }
        (self.card_at).is_some_and(|slot| s.object_ref(slot) == card)
    }

    /// Whether mana under `restriction` that an effect adds may be spent on it, read through `words`.
    pub(crate) fn accepts_added(
        &self,
        s: &State<L>,
        t: &GameTable,
        restriction: &'static ManaRestriction,
        words: &Words,
    ) -> bool {
        let made = Made::Held(RememberedMana::<L>::NO_TYPE, None);
        (t.restriction_id(restriction)).is_some_and(|id| self.accepts(s, t, id, made, words))
    }

    /// Whether it is paid to cast a commander, one that its caster owns if `theirs` (see
    /// CR 903.3), read of the card itself, since no face says that it is one.
    pub(super) fn casts_commander(&self, s: &State<L>, theirs: bool) -> bool {
        let slot = self
            .object
            .map(vellum_kernel::reference::Spell::slot)
            .or(self.card_at);
        slot.is_some_and(|slot| {
            s.is_commander(slot)
                && (!theirs
                    || self
                        .caster
                        .is_some_and(|you| s.object(slot).owner() == Some(you)))
        })
    }

    /// Whether it is paid to cast a spell matching an ownership filter (`Filter::Owned` or
    /// `Filter::Not(Filter::Owned)`), checked from the card's owner rather than its origin zone
    /// (see [CR 108.3]): "The owner of a card in the game is the player who started the game with
    /// it in their deck." Returns `None` for any other filter.
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    fn casts_ownership(&self, s: &State<L>, filter: Filter) -> Option<bool> {
        let (negated, players) = if let Filter::Owned(players) = filter {
            (false, players)
        } else if let Filter::Not(&Filter::Owned(players)) = filter {
            (true, players)
        } else {
            return None;
        };
        if !matches!(*players, Players::You | Players::EachOpponent) {
            return None;
        }
        let slot = self
            .object
            .map(vellum_kernel::reference::Spell::slot)
            .or(self.card_at);
        let (Some(slot), Some(you)) = (slot, self.caster) else {
            return Some(false);
        };
        // A card in a library or graveyard that the players share has no owner until a player
        // casts it, and then that player owns it ([`State::claim`]). It is judged as the spell it
        // would be, so that what is offered can also be paid for.
        let owner = s.object(slot).owner();
        let matches_owner = if *players == Players::You {
            owner == Some(you)
        } else {
            owner.is_some_and(|owner| s.opponents_of(you).contains(owner))
        };
        Some(matches_owner != negated)
    }

    /// Whether `mana`, which a pool holds, may be spent on it.
    #[inline]
    pub(crate) fn accepts_held(
        &self,
        s: &State<L>,
        t: &GameTable,
        mana: &RememberedMana<L>,
    ) -> bool {
        let words = s.mana_words(mana);
        let made = Made::Held(mana.chosen_type, mana.maker);
        self.accepts(s, t, mana.restriction, made, &words)
    }

    /// Whether the mana that `source` would make now may be spent on it.
    #[inline]
    pub(in crate::mana) fn accepts_made_by(
        &self,
        s: &State<L>,
        t: &GameTable,
        source: &Restricted<L>,
    ) -> bool {
        let made = Made::By(source.slot);
        self.accepts(s, t, source.restriction, made, &source.words)
    }

    /// Whether the mana that the ability `a` of the permanent in `slot`, which is its ability `id`,
    /// would make now is restricted and may be spent on it.
    pub(crate) fn accepts_from(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        (id, a): (ObjectAbility, &Ability),
    ) -> bool {
        (a.spend().and_then(|r| t.restriction_id(r))).is_some_and(|restriction| {
            let words = s.ability_words(t, slot, id);
            self.accepts(s, t, restriction, Made::By(slot), &words)
        })
    }

    /// Whether mana under the restriction the game numbered `restriction` may be spent on it, which
    /// comes from where `made` says, and whose text reads through `words`.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell the mana was spent on"
    )]
    pub(crate) fn accepts(
        &self,
        s: &State<L>,
        t: &GameTable,
        restriction: RestrictionId,
        made: Made<L>,
        words: &Words,
    ) -> bool {
        if with_x::accepts_symbol_cost(self, t.restriction(restriction)) {
            return true;
        }
        if t.restriction(restriction).also == AlsoPays::LastExiledWithThis {
            let card = match made {
                Made::Held(_, card) => card,
                Made::By(slot) => s.last_exiled(slot),
            };
            return card.is_some_and(|card| self.casts(s, card));
        }
        let Some((card, face)) = self.spell else {
            let bit = restriction.index() < 32 && self.abilities & (1 << restriction.index()) != 0;
            let also = t.restriction(restriction).also;
            if !words.is_none()
                && let Some(filter) = also.ability_sources()
            {
                return self.accepts_source(s, t, (also, *filter), made.chosen_type(s), words);
            }
            return (bit
                && (self.source)
                    .is_none_or(|source| has_chosen(s, t, also, source, made.chosen_type(s))))
                || also.pays_everything();
        };
        let restriction: &ManaRestriction = t.restriction(restriction);
        // See CR 601.2a: a spell is cast from the zone its card was in before the stack.
        if restriction.from != ZoneSet::ALL
            && !self
                .from
                .is_some_and(|zone| restriction.from.takes_cast_from(zone))
        {
            return false;
        }
        let spell: &Face = t.def(card).face(face);
        if restriction.also == AlsoPays::Disturb
            && pays_disturb(restriction.also, self.costs, spell, t.keyed_grants())
        {
            return true;
        }
        if restriction.cast == Filter::YOUR_COMMANDER_CARD || restriction.cast == Filter::Commander
        {
            return self.casts_commander(s, restriction.cast != Filter::Commander);
        }
        if let Some(owned) = self.casts_ownership(s, restriction.cast) {
            return owned;
        }
        if restriction.cast.reads_chosen() {
            let spelled = self.spelled(s, t, spell);
            return spell_has_chosen(
                t,
                restriction.cast,
                card,
                face,
                spell,
                spelled.as_ref(),
                (made.chosen_type(s), words),
            );
        }
        if matches!(restriction.cast, Filter::HasFlashback) {
            let cast = (spell, face);
            return spells::has_flashback(s, t, cast, self.costs, self.object, self.card_at);
        }
        // "Creature spells with no abilities": effects may give the spell on the stack one that
        // its face doesn't print (see CR 113.12).
        if asks_for_no_abilities(restriction.cast)
            && (self.object.map(Spell::slot).or(self.card_at)).is_some_and(|slot| {
                let caster = self.caster.unwrap_or_else(|| s.controller(slot));
                !Filter::NoAbilities.matches(s, t, slot, caster, words)
                    // Delve, convoke and improvise are given by rules, not put on the spell.
                    || !payment_keywords::of(s, t, caster, slot, spell).is_empty()
            })
        {
            return false;
        }
        let spelled = self.spelled(s, t, spell);
        rule_change::accepts_through(restriction.cast, spell, spelled.as_ref(), 0, words)
    }

    /// Whether the object whose ability is paid for passes `filter`, the sources whose abilities
    /// mana under `also` pays for, read through `words`: what [`Paying::abilities`] says for mana
    /// whose words are as printed.
    #[cold]
    #[inline(never)]
    fn accepts_source(
        &self,
        s: &State<L>,
        t: &GameTable,
        (also, filter): (AlsoPays, Filter),
        chosen_type: u8,
        words: &Words,
    ) -> bool {
        let Some(slot) = self.source else {
            return false;
        };
        let Some(you) = s.controller_or_owner(slot) else {
            return false;
        };
        if !matches!(also, AlsoPays::AbilitiesOfSources(_)) && !s.object(slot).on_battlefield() {
            return false;
        }
        if filter.reads_chosen() {
            may_have_chosen(s, t, filter, slot, you, words)
                && has_chosen(s, t, also, slot, chosen_type)
        } else {
            filter.matches(s, t, slot, you, words)
        }
    }
}

/// Whether `filter` accepts only spells with no abilities.
fn asks_for_no_abilities(filter: Filter) -> bool {
    filter == Filter::NoAbilities
        || matches!(filter, Filter::All(parts) if parts.contains(&Filter::NoAbilities))
}
