//! Matches the objects a triggered ability says its event is about.
//!
//! Implements: none. Applies the trigger's subject to the object or objects the event names.

use crate::bitboard::Bitboard;
use crate::card::{Keywords, Subject, Words};
use crate::casting::payment_keywords;
use crate::departed::{departed_matches_x, explorer_matches};
use crate::filter::{Evaluate, Filter};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, ObjectRef, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::{ChosenKind, Objects};
use vellum_kernel::Number as _;
use vellum_kernel::filter::{
    creature_types, same_name, shares_one_of, subtypes_share_creature_type,
};
use vellum_kernel::memos::LinkKind;
use vellum_kernel::stacks::TokenMultiplicity as _;

/// The subject of a triggered ability, read from the state at the time it triggers.
///
/// A filter is read for the ability's controller through the words of its source or grant.
pub(super) struct MatchSubject<'a, L: Layout> {
    pub(super) state: &'a State<L>,
    pub(super) table: &'a GameTable,
    pub(super) subject: &'a Subject,
    pub(super) source: Option<L::Slot>,
    pub(super) controller: Seat,
}

impl<L: Layout> MatchSubject<'_, L> {
    /// Whether the event's object is the permanent the ability names or an object its filter
    /// accepts. "Another" excludes the source before applying the filter.
    #[expect(
        clippy::inline_always,
        reason = "an outlined subject matcher adds a call to each trigger event arm"
    )]
    #[inline(always)]
    pub(super) fn matches(&self, object: ObjectRef<L>, words: impl FnOnce() -> Words) -> bool {
        let filter = match self.subject {
            Subject::This => {
                return self.source == Some(object.slot) && self.state.is_current(object);
            }
            Subject::AttachedTo => {
                return self.attached_host() == Some(object.slot) && self.state.is_current(object);
            }
            Subject::AttackingYouOrYourPlaneswalkers => {
                return self.state.is_current(object) && self.attacks_controller(object.slot);
            }
            Subject::Carried(_) => return false,
            Subject::A(Filter::Any) => return true,
            Subject::A(Filter::OneOf(Objects::PutOntoBattlefieldWithThis)) => {
                return self.state.is_current(object) && self.put_with_source(object.slot);
            }
            Subject::A(Filter::CreatedWithThis) => {
                return self.state.is_current(object)
                    && self.state.object(object.slot).is_token()
                    && self.put_with_source(object.slot);
            }
            Subject::A(filter) => filter,
            Subject::Another(filter) => {
                if self.source == Some(object.slot)
                    && (!L::Multiplicity::SUPPORTED || self.state.multiplicity(object.slot) <= 1)
                {
                    return false;
                }
                filter
            }
            Subject::ThisOr(filter) => {
                if self.source == Some(object.slot) {
                    return self.state.is_current(object);
                }
                if self.subject.is_this_or_partner() {
                    return self.is_partner(object);
                }
                filter
            }
        };
        if matches!(filter, Filter::SameNameAs(Objects::ExiledWithThis)) {
            return self.state.is_current(object) && self.names_an_exiled_card(object.slot);
        }
        if self.table.can(Capability::ReadsChosen) {
            if filter.reads_chosen() {
                return self.matches_chosen(object, filter, &words());
            }
            if filter.compares_own_name() {
                return self.state.is_current(object)
                    && self.matches_namesake(object.slot, filter, &words());
            }
        }
        self.state.is_current(object)
            && filter.matches(
                self.state,
                self.table,
                object.slot,
                self.controller,
                &words(),
            )
    }

    /// [`MatchSubject::matches`] of a permanent that `by` puts counters on, for a filter that may
    /// ask for a permanent "they control" ([`vellum_card::Trigger::is_on_putters_own`]): the filter
    /// reads that player, plus one, as X.
    pub(super) fn matches_put_by(
        &self,
        object: ObjectRef<L>,
        words: impl FnOnce() -> Words,
        by: impl FnOnce() -> Seat,
    ) -> bool {
        let (Subject::A(filter) | Subject::Another(filter)) = self.subject else {
            return self.matches(object, words);
        };
        if !filter.reads_carried_player() {
            return self.matches(object, words);
        }
        let itself = matches!(self.subject, Subject::Another(_))
            && self.source == Some(object.slot)
            && (!L::Multiplicity::SUPPORTED || self.state.multiplicity(object.slot) <= 1);
        let (s, t, x) = (self.state, self.table, u32::from(by().get()) + 1);
        !itself
            && s.is_current(object)
            && filter.matches_x(s, t, object.slot, self.controller, &words(), x)
    }

    /// Whether `object` is the creature soulbond has paired the source with
    /// ([`Subject::THIS_OR_PARTNER`]). Damage is matched before the state-based actions that could
    /// break the pair (see CR 702.95e), so a partner dealt lethal damage is still paired.
    #[cold]
    #[inline(never)]
    fn is_partner(&self, object: ObjectRef<L>) -> bool {
        self.state.is_current(object)
            && self
                .source
                .is_some_and(|source| self.state.paired_with(source) == Some(object.slot))
    }

    /// Whether an ability of the source put the permanent in `slot` onto the battlefield
    /// ([`Objects::PutOntoBattlefieldWithThis`]): "the creature put onto the battlefield with [this
    /// permanent]" (see [CR 607.2a]). The permanent remembers the source, so one that left and
    /// returned another way is not that creature (see CR 400.7).
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    #[cold]
    #[inline(never)]
    fn put_with_source(&self, slot: L::Slot) -> bool {
        self.source.is_some_and(|source| {
            let source = self.state.object_ref(source);
            (self.state)
                .linked(LinkKind::PutOntoBattlefieldWith, source)
                .contains(slot)
        })
    }

    /// [`MatchSubject::matches`] for a filter that reads a value the ability's source chose
    /// ([`Filter::reads_chosen`]): "a source of the chosen color", "a creature of the chosen
    /// type". Nothing passes where the source chose nothing (see [CR 607.5a]): "If an ability refers to
    /// an undefined choice, that part of the ability won't do anything."
    ///
    /// [CR 607.5a]: https://yawgatog.com/resources/magic-rules/#R6075a
    #[cold]
    #[inline(never)]
    fn matches_chosen(&self, object: ObjectRef<L>, filter: &Filter, words: &Words) -> bool {
        let (s, t, you) = (self.state, self.table, self.controller);
        let x = self.chosen_x(filter);
        x != 0 && s.is_current(object) && filter.matches_x(s, t, object.slot, you, words, x)
    }

    /// [`MatchSubject::matches`] for a filter that asks for the name of the ability's source as the
    /// event happens ([`Filter::compares_own_name`]), which may be a name it copied (see [CR 201.2a]):
    /// "Two or more objects have the same name if they have at least one name in common".
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    #[cold]
    #[inline(never)]
    fn matches_namesake(&self, slot: L::Slot, filter: &Filter, words: &Words) -> bool {
        let part = |filter: &Filter| self.matches_namesake(slot, filter, words);
        let (s, t) = (self.state, self.table);
        if let Filter::SameNameAs(Objects::This) = filter {
            (self.source)
                .is_some_and(|source| same_name(s.names_of(t, slot), s.names_of(t, source)))
        } else if let Filter::Not(filter) = filter {
            !part(filter)
        } else if let Filter::All(filters) = filter {
            filters.iter().all(part)
        } else if let Filter::AnyOf(filters) = filter {
            filters.iter().any(part)
        } else {
            filter.matches(s, t, slot, self.controller, words)
        }
    }

    /// The value the ability's source chose, as the X that `filter` reads ([`State::chosen_x`]):
    /// zero if it chose none, or if the filter reads none.
    fn chosen_x(&self, filter: &Filter) -> u32 {
        (self.source).map_or(0, |source| self.state.chosen_x(self.table, source, filter))
    }

    /// Whether `filter`, which is no part of the subject, accepts `source` as a source of damage, read
    /// for the ability's controller. One that has left is read as it last existed (see CR 608.2h).
    pub(super) fn accepts_dealer(
        &self,
        filter: &Filter,
        source: ObjectRef<L>,
        words: Words,
    ) -> bool {
        crate::replacement::damage::accepts_source(
            self.state,
            self.table,
            *filter,
            source,
            self.controller,
            &words,
        )
    }

    /// [`MatchSubject::matches`] for the source of damage, which may have left before it dealt
    /// the damage: a creature sacrificed to pay for its own ability still deals it
    /// (see [CR 113.7a]): "Once activated or triggered, an ability exists on the stack
    /// independently of its source." What the source was is its last-known information
    /// (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last
    /// known information." "This creature" and "enchanted creature" still name a permanent.
    ///
    /// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[inline]
    pub(super) fn matches_source(
        &self,
        source: ObjectRef<L>,
        words: impl FnOnce() -> Words,
    ) -> bool {
        if self.state.is_current(source) {
            self.matches(source, words)
        } else {
            self.matches_departed(source, words())
        }
    }

    #[cold]
    #[inline(never)]
    fn matches_departed(&self, source: ObjectRef<L>, words: Words) -> bool {
        let own = self.source == Some(source.slot);
        let filter = match self.subject {
            Subject::A(Filter::Any) => return true,
            Subject::A(filter) => filter,
            Subject::Another(filter) | Subject::ThisOr(filter) if !own => filter,
            Subject::Another(_)
            | Subject::ThisOr(_)
            | Subject::This
            | Subject::AttachedTo
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::Carried(_) => return false,
        };
        self.state.last_known(source).is_some_and(|row| {
            let (s, t, you) = (self.state, self.table, self.controller);
            let x = self.chosen_x(filter);
            (x != 0 || !filter.reads_chosen())
                && departed_matches_x(s, t, *filter, (source.slot, row), you, &words, x)
        })
    }

    /// [`MatchSubject::matches`] for the source of a mana ability being activated. Only "a source
    /// with the chosen name" and "a card in your graveyard" may be a card in another zone than the
    /// battlefield. No cost has moved it yet.
    #[cold]
    #[inline(never)]
    pub(super) fn matches_activated(
        &self,
        source: ObjectRef<L>,
        words: impl FnOnce() -> Words,
    ) -> bool {
        if self.subject.is_the_named() {
            return self.matches_named(source);
        }
        if self.subject.is_a_graveyard_card() {
            return self.state.is_current(source)
                && self.state.object(source.slot).zone() == Zone::Graveyard;
        }
        self.state.permanent(source).is_some() && self.matches(source, words)
    }

    /// Whether `source`, whose ability was activated, has the name that the trigger's source chose
    /// ([`vellum_card::Subject::is_the_named`]), whatever zone it is in. A permanent that a cost
    /// took is read as it last was (see [CR 608.2h]), as it may have been a copy or a token. A card
    /// that a cost took from another zone has the same name wherever it is now. Nothing passes
    /// where the trigger's source chose no name.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(super) fn matches_named(&self, source: ObjectRef<L>) -> bool {
        let (s, t) = (self.state, self.table);
        let Some(chooser) = self.source else {
            return false;
        };
        let left = (!s.is_current(source))
            .then(|| s.last_known(source))
            .flatten();
        s.card_names_chosen(t, chooser).any(|name| {
            left.map_or_else(
                || s.has_name(t, source.slot, name),
                |row| row.names(t).include(name),
            )
        })
    }

    /// [`MatchSubject::matches`] for a permanent that explored or connived under the control of `player`, which
    /// may have left before it did ([`explorer_matches`]). "This creature" names a permanent that is
    /// still on the battlefield.
    #[cold]
    #[inline(never)]
    pub(super) fn matches_explorer(
        &self,
        explorer: ObjectRef<L>,
        player: Seat,
        words: impl FnOnce() -> Words,
    ) -> bool {
        let filter = match self.subject {
            _ if self.state.is_current(explorer) => return self.matches(explorer, words),
            Subject::A(filter) => filter,
            Subject::Another(filter) | Subject::ThisOr(filter)
                if self.source != Some(explorer.slot) =>
            {
                filter
            }
            Subject::Another(_)
            | Subject::ThisOr(_)
            | Subject::This
            | Subject::AttachedTo
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::Carried(_) => return false,
        };
        let (s, t, you) = (self.state, self.table, self.controller);
        explorer_matches(s, t, *filter, (explorer, player), you, &words())
    }

    /// [`MatchSubject::matches`] for the spell of a cast, in a game where a cast trigger's
    /// filter may read a value its source chose ([`vellum_card::Filter::Chosen`]), compare the
    /// spell's mana value with an amount ([`vellum_card::StatValue::Amount`]) or ask what the
    /// spell targets ([`vellum_card::Filter::Targets`]) or whether it shares a creature type with
    /// "this creature" ([`vellum_card::Filter::SharesCreatureTypeWithThis`]), which both read the
    /// ability's source (for a granted ability, the permanent that has it), compare
    /// its name with those of the cards exiled with the source or in `caster`'s graveyard
    /// ([`vellum_card::Filter::compares_with_cards`]), or in
    /// which a rule may give a spell `caster` casts convoke, delve or improvise
    /// ([`payment_keywords::of`]). The
    /// amount is read now, for the ability's source, as the spell is cast (see [CR 603.2]):
    /// "Whenever a game event or game state matches a triggered ability's trigger event, that
    /// ability automatically triggers." Nothing reads it again: a counter put on the source
    /// after the trigger changes nothing, unlike an intervening "if" (see CR 603.4).
    ///
    /// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
    #[cold]
    #[inline(never)]
    pub(super) fn matches_cast(
        &self,
        spell: ObjectRef<L>,
        caster: Seat,
        source: Option<ObjectRef<L>>,
        words: impl FnOnce() -> Words,
    ) -> Result<bool, Full> {
        let filter = match self.subject {
            Subject::A(filter) | Subject::Another(filter) => filter,
            Subject::ThisOr(filter) if self.source != Some(spell.slot) => filter,
            Subject::This
            | Subject::AttachedTo
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::Carried(_)
            | Subject::ThisOr(_) => return Ok(self.matches(spell, words)),
        };
        let amount = filter.reads_amount();
        let chosen = self.table.can(Capability::ReadsChosen) && filter.reads_chosen();
        let by_source = filter.reads_spell_targets() || filter.shares_type_with_source();
        let named = filter.compares_names();
        let given = self.given_keywords(spell, caster);
        if amount.is_none() && !chosen && !by_source && !named && given.is_none() {
            return Ok(self.matches(spell, words));
        }
        if (self.source == Some(spell.slot) && matches!(self.subject, Subject::Another(_)))
            || !self.state.is_current(spell)
        {
            return Ok(false);
        }
        let words = words();
        let x = match (self.source, amount) {
            // The value the source chose as it entered (see CR 607.2d), which `check` lets
            // no filter read beside an amount.
            (Some(source), _) if chosen => self.state.chosen_x(self.table, source, filter),
            // "Loki's power" once Loki has left is read from the row kept as it did (see CR
            // 608.2h).
            (Some(_), Some(vellum_card::Amount::Power(Objects::This)))
                if source.is_some_and(|source| !self.state.is_current(source)) =>
            {
                let row = source.and_then(|source| self.state.last_known(source));
                row.map_or(0, |row| {
                    u32::try_from(row.derived.power.to_i64()).unwrap_or(0)
                })
            }
            (Some(source), Some(amount)) => {
                let (s, t, you) = (self.state, self.table, self.controller);
                let count =
                    crate::interpret::counted_amount_for(s, t, source, you, *amount, words)?;
                u32::try_from(count.to_i64()).unwrap_or(0)
            }
            // A filter that asks what the spell targets, or for a creature type in common, reads
            // "this creature" as the source's slot; with no source, nothing is.
            (Some(source), None) if by_source => crate::filter::source_as_x(source),
            (None, _) | (Some(_), None) => 0,
        };
        let passes = |filter: &Filter| {
            let (s, t, you) = (self.state, self.table, self.controller);
            // "A spell with the chosen name": the name the source chose as it entered (see CR
            // 607.2d), which no number X stands for.
            if let Filter::Chosen(ChosenKind::CardName) = filter {
                return (self.source)
                    .is_some_and(|source| s.has_chosen_name(t, source, spell.slot));
            }
            if matches!(filter, Filter::SameNameAs(Objects::ExiledWithThis)) {
                return self.names_an_exiled_card(spell.slot);
            }
            if filter.names_a_card_in_casters_graveyard() {
                return names_a_card_in_graveyard(s, t, spell.slot, caster);
            }
            if let Some(cards) = filter.shares_type_with_graveyard() {
                return shares_type_with_graveyard(s, t, spell.slot, &cards, you, &words);
            }
            if let Filter::SharesOneOf(qualities, Objects::ExiledWithThis) = filter {
                return self.source.is_some_and(|source| {
                    let cards = s.exiled_with(t, s.object_ref(source));
                    shares_one_of(s, t, spell.slot, qualities, cards)
                });
            }
            filter.matches_x(s, t, spell.slot, you, &words, x)
        };
        Ok(if given.is_some() || named {
            let has = self.state.keywords(self.table, spell.slot);
            passes_with(filter, has.union(given.unwrap_or(Keywords::NONE)), &passes)
        } else {
            passes(filter)
        })
    }

    /// Whether the spell or permanent in `slot` has a name in common with a card in exile that the source
    /// exiled, for good or until it leaves the battlefield (see [CR 607.2a]): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an instruction to
    /// exile them in the first ability." A token that was exiled is no card there.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    #[cold]
    #[inline(never)]
    fn names_an_exiled_card(&self, slot: L::Slot) -> bool {
        self.source
            .is_some_and(|source| self.state.named_as_exiled_with(self.table, slot, source))
    }

    /// The keywords of the spell `caster` casts, if a rule change in force gives it one its face
    /// does not print. A game with no such rule makes the one test.
    fn given_keywords(&self, spell: ObjectRef<L>, caster: Seat) -> Option<Keywords> {
        let (s, t) = (self.state, self.table);
        if t.rules_of(RuleKind::GrantPayment).is_empty() || !s.is_current(spell) {
            return None;
        }
        #[expect(
            clippy::disallowed_methods,
            reason = "a spell on the stack is the face being cast alone"
        )]
        let face = s.definition(spell.slot).face(t);
        let has = payment_keywords::of_cast(s, t, caster, spell.slot, face);
        (has != face.keywords).then_some(has)
    }

    /// [`MatchSubject::matches`] for a declared attacker, which a filter may ask to be a Vehicle
    /// the source crewed this turn ([`Filter::CrewedByThisThisTurn`]). One AND in a game with no
    /// such card.
    #[inline]
    pub(super) fn matches_attacker(&self, attacker: ObjectRef<L>, words: Words) -> bool {
        if self.table.can(Capability::ReadsCrewedBy)
            && let Some(filter) = self.filter()
            && filter.reads_crewed_by()
        {
            return self.matches_by_source(attacker, filter, &words);
        }
        self.matches(attacker, || words)
    }

    /// [`MatchSubject::matches`] for a permanent that entered, which a filter may ask for a name in
    /// common with a card exiled with the source ([`Filter::is_named_as_exiled`]): "whenever a land
    /// an opponent controls with the same name as the exiled card enters". One AND in a game with
    /// no such filter.
    #[expect(
        clippy::inline_always,
        reason = "every enters trigger asks it, and with two callers the compiler called it out of \
                  line"
    )]
    #[inline(always)]
    pub(super) fn matches_entering(
        &self,
        entered: ObjectRef<L>,
        words: impl FnOnce() -> Words,
    ) -> bool {
        if self.table.can(Capability::NamesExiledCards)
            && let Subject::A(filter) = self.subject
            && filter.is_named_as_exiled()
        {
            return self.matches_named_as_exiled(entered, filter, &words());
        }
        self.matches(entered, words)
    }

    #[cold]
    #[inline(never)]
    fn matches_named_as_exiled(
        &self,
        entered: ObjectRef<L>,
        filter: &Filter,
        words: &Words,
    ) -> bool {
        let (s, t, you) = (self.state, self.table, self.controller);
        if !s.is_current(entered) {
            return false;
        }
        if let Filter::SameNameAs(Objects::ExiledWithThis) = filter {
            self.names_an_exiled_card(entered.slot)
        } else if let Filter::All(filters) = filter
            && filter.is_named_as_exiled()
        {
            (filters.iter()).all(|filter| self.matches_named_as_exiled(entered, filter, words))
        } else {
            filter.matches(s, t, entered.slot, you, words)
        }
    }

    /// [`MatchSubject::matches`] for a permanent about to leave the battlefield, which a filter
    /// may ask to be one the source dealt damage to this turn
    /// ([`Filter::DealtDamageByThisThisTurn`]), or what the source is attached to did
    /// ([`Filter::DEALT_DAMAGE_BY_HOST`]), or one in a block with the source
    /// ([`Filter::InCombatWith`]). One AND each in a game with no such card.
    #[inline]
    pub(super) fn matches_dying(&self, left: ObjectRef<L>, words: &Words) -> bool {
        if self.table.can(Capability::ReadsDamagedBy)
            && let Some(filter) = self.filter()
            && (filter.reads_damaged_by() || filter.reads_damaged_by_host())
        {
            return if filter.reads_damaged_by_host() {
                self.matches_by_host(left, filter, words)
            } else {
                self.matches_by_source(left, filter, words)
            };
        }
        if self.table.can(Capability::ReadsBlocks)
            && let Some(filter) = self.filter()
            && filter.reads_block()
        {
            return self.matches_by_block(left, filter, words);
        }
        self.matches(left, || *words)
    }

    /// The filter of a subject that is "a [filter]" or "another [filter]".
    fn filter(&self) -> Option<&Filter> {
        if let Subject::A(filter) | Subject::Another(filter) = self.subject {
            Some(filter)
        } else {
            None
        }
    }

    /// Whether `object` passes `filter`, that of the subject, which asks what the source did to
    /// it: the source's slot is the filter's X ([`crate::filter::source_as_x`]). Nothing passes
    /// for an ability with no source.
    #[cold]
    #[inline(never)]
    fn matches_by_source(&self, object: ObjectRef<L>, filter: &Filter, words: &Words) -> bool {
        self.source.is_some_and(|source| {
            let x = crate::filter::source_as_x(source);
            self.matches_with(object, filter, words, (source, x))
        })
    }

    /// [`MatchSubject::matches_by_source`] for a filter that asks what the permanent that the source
    /// is attached to dealt damage to. Which permanent that is, is read before anything of the event
    /// leaves, so both creatures may die at once (see CR 603.10a). Nothing passes while the source
    /// is attached to nothing.
    #[cold]
    #[inline(never)]
    fn matches_by_host(&self, object: ObjectRef<L>, filter: &Filter, words: &Words) -> bool {
        self.source
            .zip(self.attached_host())
            .is_some_and(|(source, host)| {
                let x = crate::filter::source_as_x(host);
                self.matches_with(object, filter, words, (source, x))
            })
    }

    /// [`MatchSubject::matches_by_source`] for a filter that asks what is in a block with the
    /// source, which names the object as well as its slot ([`crate::filter::object_as_x`]).
    #[cold]
    #[inline(never)]
    fn matches_by_block(&self, object: ObjectRef<L>, filter: &Filter, words: &Words) -> bool {
        self.source.is_some_and(|source| {
            let x = crate::filter::object_as_x(self.state.object_ref(source));
            self.matches_with(object, filter, words, (source, x))
        })
    }

    /// Whether `object` passes `filter`, which reads this X, of the ability of the source in this
    /// slot.
    fn matches_with(
        &self,
        object: ObjectRef<L>,
        filter: &Filter,
        words: &Words,
        (source, x): (L::Slot, u32),
    ) -> bool {
        let (s, t, you) = (self.state, self.table, self.controller);
        s.is_current(object)
            && (source != object.slot || matches!(self.subject, Subject::A(_)))
            && filter.matches_x(s, t, object.slot, you, words, x)
    }

    /// The permanent the source is attached to at the instant the trigger is checked
    /// (see [CR 701.3a]): attaching means to "put it onto that object or player".
    /// Leaves-the-battlefield triggers read this before the move, while the attachment
    /// is still in place (see CR 603.10a).
    ///
    /// [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
    #[cold]
    #[inline(never)]
    pub(super) fn attached_host(&self) -> Option<L::Slot> {
        self.source
            .and_then(|slot| self.state.object(slot).attached_to())
    }

    /// Whether the creature in `slot` attacks the ability's controller, a planeswalker they
    /// control or a battle they protect (see [CR 506.2]): "During the combat phase of a two-player game, the nonactive
    /// player is the defending player; that player, planeswalkers they control, and battles they
    /// protect may be attacked." A creature whose planeswalker left combat attacks nothing (see
    /// CR 506.4c).
    ///
    /// [CR 506.2]: https://yawgatog.com/resources/magic-rules/#R5062
    #[cold]
    #[inline(never)]
    fn attacks_controller(&self, slot: L::Slot) -> bool {
        match self.state.object(slot).attack_target() {
            Some(AttackTarget::Player(player)) => player == self.controller,
            Some(AttackTarget::Planeswalker(walker)) => {
                self.state.controller(walker) == self.controller
            }
            Some(AttackTarget::Battle(battle)) => {
                self.state.protector(battle) == Some(self.controller)
            }
            Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_)) | None => false,
        }
    }

    /// How many of the event's objects the subject accepts. "One or more" triggers once,
    /// with the number of matching permanents.
    pub(super) fn count(&self, mut objects: Bitboard<L::Slot>, words: &Words) -> u64 {
        let filter = match self.subject {
            Subject::A(filter) => filter,
            Subject::Another(filter) => {
                if let Some(slot) = self.source {
                    objects.remove(slot);
                }
                filter
            }
            Subject::ThisOr(filter) => {
                let this = self
                    .source
                    .filter(|&slot| objects.contains(slot))
                    .map_or(0, |slot| {
                        objects.remove(slot);
                        self.state.each_token(Bitboard::single(slot)).count()
                    });
                let others = self.state.permanents_in(objects).slots().filter(|slot| {
                    filter.matches(self.state, self.table, slot, self.controller, words)
                });
                return this + self.state.each_token(others).count();
            }
            Subject::This
            | Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => {
                unreachable!("the card table refuses a single subject for a set of objects")
            }
        };
        let matching =
            self.state.permanents_in(objects).slots().filter(|slot| {
                filter.matches(self.state, self.table, slot, self.controller, words)
            });
        self.state.each_token(matching).count()
    }
}

/// Whether the spell in `slot` has a name in common with a card in `player`'s graveyard, as
/// "a creature or planeswalker spell with the same name as a card in their graveyard" asks of the
/// spell's caster alone. A spell cast face down has no name, and shares none (see [CR 201.2a]):
/// "Two or more objects have the same name if they have at least one name in common".
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
#[cold]
#[inline(never)]
fn names_a_card_in_graveyard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> bool {
    let names = s.names_of(t, slot);
    s.graveyard(player)
        .iter()
        .any(|&card| same_name(names, s.names_of(t, card)))
}

/// Whether the spell in `slot` has a creature type in common with a card in the graveyard of `you`
/// that `cards` accepts, as the spell is cast ([`Filter::shares_type_with_graveyard`]). A spell cast
/// from that graveyard has left it. A spell or a card with no creature types shares none (see
/// CR 205.3m), and one with changeling is every creature type in each zone (see CR 702.73a).
#[cold]
#[inline(never)]
fn shares_type_with_graveyard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    cards: &Filter,
    you: Seat,
    words: &Words,
) -> bool {
    let mine = creature_types(s, t, slot);
    s.graveyard(you).iter().any(|&card| {
        cards.matches(s, t, card, you, words)
            && subtypes_share_creature_type(t, mine, creature_types(s, t, card))
    })
}

/// Whether a spell that has the keywords `has` passes `filter`, of which `passes` answers each
/// part that does not ask about keywords.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other filter is the caller's to answer"
)]
fn passes_with(filter: &Filter, has: Keywords, passes: &impl Fn(&Filter) -> bool) -> bool {
    let part = |filter: &Filter| passes_with(filter, has, passes);
    match *filter {
        Filter::Keywords(wanted) => has.matches(wanted),
        Filter::Not(filter) => !part(filter),
        Filter::All(filters) => filters.iter().all(part),
        Filter::AnyOf(filters) => filters.iter().any(part),
        _ => passes(filter),
    }
}
