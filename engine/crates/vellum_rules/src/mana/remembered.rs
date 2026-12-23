//! Mana that remembers ([CR 106.6]): "Some spells or abilities that produce mana restrict how
//! that mana can be spent, have an additional effect that affects the spell or ability that mana
//! is spent on, or create a delayed triggered ability (see rule 603.7a) that triggers when that
//! mana is spent. This doesn't affect the mana's type."
//!
//! Implements: CR 106.6
//!
//! A source whose mana ability makes restricted mana is a class of its own in a payment its
//! restriction accepts, and in no other ([`super::sources::Sources::of`]). Mana that remembers
//! in a pool pays only what its restriction accepts. Spent on a spell, its rider becomes a rule
//! change on that spell, which `vellum_kernel`'s [`State::effect_rules_on`] reads. Everything
//! here is read only in a game whose cards make such mana ([`Capability::RemembersMana`]).
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_card::{
    AbilityIx, AlsoPays, Behavior, Effect, Filter, ManaRestriction, ObjectAbility, Players, ZoneSet,
};

use crate::bitboard::Bitboard;
use crate::card::{Castings, CostAction, CostPart, Face, FaceIx, ManaColor, Words};
use crate::continuous::rule_change;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small};
use crate::replacement::event::Sink;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::mana_memory::{RememberedMana, RestrictionId};
use vellum_kernel::reference::{Permanent, Spell};

use crate::state::{
    Continuous, Derived, Duration, ObjectRef, StackEntry, StackItem, State, Subject, Zone,
};
use crate::table::{Capability, GameTable, is_tap_for_mana};

use super::sources::{allowed, can_tap};

/// What a payment is for, as mana whose restriction reads it sees it: the spell it casts, if
/// it casts one, or the permanent whose activated ability it activates.
#[derive(Clone, Copy, Debug)]
pub struct Paying<L: Layout = Small> {
    /// The spell's card and the face it is cast as.
    spell: Option<(L::Card, FaceIx)>,
    /// The spell on the stack, which a rider changes: none while the rules check whether a
    /// card could be cast at all.
    object: Option<Spell<L>>,
    /// For an activated ability of a permanent, the restrictions whose
    /// [`ManaRestriction::abilities`] accept that permanent, a bit per restriction by the
    /// game's number: read as the payment starts, while the permanent is on the battlefield.
    /// The game numbers such restrictions first ([`GameTable::restriction`]).
    abilities: u32,
    /// Whether the spell reads the colors of mana spent to cast it (`Amount::ColorsSpent`), so
    /// that plans spending different colors are different choices ([`super::colors`]).
    colors: bool,
    /// The zone the spell is cast from, which a restriction may name
    /// ([`ManaRestriction::from`]): none for a payment that casts no spell, or where the spell
    /// does not remember it.
    from: Option<Zone>,
    /// A spell with a mandatory tap cost needs to distinguish sources that could pay it.
    pub(super) tap_cost: Option<(L::Slot, FaceIx, Castings)>,
    /// The life the payer still pays for it once its mana is paid, which no mana ability may
    /// take ([`Paying::owing`]).
    owes: u16,
}

impl<L: Layout> Paying<L> {
    /// A payment for no spell: an ability's cost, or one an effect asks for. Only mana whose
    /// restriction pays for everything but other spells ([`AlsoPays::Everything`]) pays it.
    pub const NOTHING: Paying<L> = Paying {
        spell: None,
        object: None,
        abilities: 0,
        colors: false,
        from: None,
        tap_cost: None,
        owes: 0,
    };

    /// A payment for casting `face` of `card`, which is not yet on the stack.
    pub(crate) fn card(card: L::Card, face: FaceIx) -> Paying<L> {
        Paying {
            spell: Some((card, face)),
            object: None,
            abilities: 0,
            colors: false,
            from: None,
            tap_cost: None,
            owes: 0,
        }
    }

    /// A payment for activating an activated ability of the object in `slot`: in a game whose
    /// cards make no restricted mana, one for nothing. Mana whose restriction lets it pay for
    /// "abilities of colorless Eldrazi" pays for no ability of an Eldrazi card in a graveyard,
    /// which is no permanent, where mana for "an ability of an Ally source" pays for an Ally
    /// card's in any zone.
    #[inline]
    pub fn activating(s: &State<L>, t: &GameTable, slot: L::Slot, equip: bool) -> Paying<L> {
        if !t.can(Capability::RemembersMana) {
            return Paying::NOTHING;
        }
        abilities_of(s, t, slot, equip)
    }

    /// A payment for casting the card in `slot` as its face `face`, not yet on the stack: in a
    /// game whose cards make no restricted mana, one for nothing, which reads nothing.
    #[inline]
    pub fn casting(s: &State<L>, t: &GameTable, slot: L::Slot, face: FaceIx) -> Paying<L> {
        if !t.can(Capability::RemembersMana) {
            return Paying::NOTHING;
        }
        let (card, face) = s.copiable(slot).turned(t, face).record(t);
        Paying {
            from: Some(s.object(slot).zone()),
            ..Paying::card(card, face)
        }
    }

    /// The same payment by a player who then pays `life` more life for it, as "As an additional
    /// cost to cast this spell, pay 3 life." says. Mana abilities are activated before costs are
    /// paid (see CR 601.2g), and life is paid only from a life total at least as large (see
    /// CR 119.4), so one that takes life leaves that much.
    #[inline]
    pub(crate) fn owing(self, life: u16) -> Self {
        Paying { owes: life, ..self }
    }

    /// The life the payer still pays for it once its mana is paid.
    #[inline]
    pub(crate) fn owes(self) -> u16 {
        self.owes
    }

    /// The most life the mana abilities `player` activates for this payment may take: none
    /// where their life total can't change.
    #[cold]
    #[inline(never)]
    pub(super) fn life_for_mana(self, s: &State<L>, t: &GameTable, player: Seat) -> u64 {
        if !rule_change::life_can_change(s, t, player) {
            return 0;
        }
        let life = vellum_kernel::Number::to_i64(s.player(player).life());
        u64::try_from(life - i64::from(self.owes)).unwrap_or(0)
    }

    /// Keep the spell's tap requirement when planning its mana. A source that could pay
    /// that cost cannot be exchanged freely for another that makes the same mana.
    pub(crate) fn with_tap_cost(
        mut self,
        t: &GameTable,
        slot: L::Slot,
        face: FaceIx,
        def: &Face,
        costs: Castings,
    ) -> Self {
        if def
            .cost_parts(costs, t.keyed_grants())
            .any(|part| part.required_tap().is_some())
        {
            self.tap_cost = Some((slot, face, costs));
        }
        self
    }

    /// Sources that could also pay one of the spell's mandatory taps (see CR 118.3).
    #[allow(
        clippy::disallowed_methods,
        reason = "only the face being cast contributes the chosen spell costs"
    )]
    pub(super) fn tap_candidates(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
    ) -> Option<Bitboard<L::Slot>> {
        let (slot, face, costs) = self.tap_cost?;
        let def = s.copiable(slot).turned(t, face).face(t);
        let mut eligible = Bitboard::EMPTY;
        for chosen in def
            .cost_parts(costs, t.keyed_grants())
            .filter_map(CostPart::required_tap)
        {
            eligible |=
                crate::casting::parts::candidates(s, t, player, slot, CostAction::Tap, chosen);
        }
        Some(eligible)
    }

    /// A payment for the spell or ability on the stack.
    #[inline]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell being paid for"
    )]
    pub(crate) fn entry(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Paying<L> {
        let paying =
            Self::spending(s, t, entry).owing(crate::casting::owed::after_mana(s, t, entry));
        if t.can(Capability::UsesPermanentToCast)
            && let StackItem::Spell {
                card, face, costs, ..
            } = entry.item
            && let Some(spell) = entry.spell()
        {
            return paying.with_tap_cost(t, spell.slot, face, t.def(card).face(face), costs);
        }
        paying
    }

    /// Spending restrictions and colors read by the spell or ability.
    #[inline]
    fn spending(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Paying<L> {
        if !t.can(Capability::RemembersMana) {
            return Paying::colors_of(t, entry, Paying::NOTHING);
        }
        let paying = match entry.item {
            StackItem::Spell { card, face, .. } => {
                let object = entry.spell().and_then(|spell| s.spell(spell));
                Paying {
                    object,
                    // Kept for every spell in a game with a restriction that asks for it.
                    from: object.and_then(|spell| s.cast_from(spell.slot())),
                    ..Paying::card(card, face)
                }
            }
            StackItem::Activated { of, .. } => (of.source)
                .filter(|&source| s.is_current(source))
                .map_or(Paying::NOTHING, |source| {
                    let equip = entry
                        .ability_in(t)
                        .is_some_and(vellum_card::Ability::is_equip);
                    abilities_of(s, t, source.slot, equip)
                }),
            StackItem::Triggered { .. } => Paying::NOTHING,
        };
        Paying::colors_of(t, entry, paying)
    }

    /// `paying`, marked as a payment for a spell that reads the colors of mana spent to cast
    /// it if `entry` is one. One AND in a game whose cards never read them.
    #[inline]
    fn colors_of(t: &GameTable, entry: &StackEntry<L>, paying: Paying<L>) -> Paying<L> {
        if !t.can_either(Capability::ColorsSpent, Capability::ManaSpent) {
            return paying;
        }
        Paying::reading_colors(t, entry, paying)
    }

    #[cold]
    #[inline(never)]
    fn reading_colors(t: &GameTable, entry: &StackEntry<L>, paying: Paying<L>) -> Paying<L> {
        let colors = matches!(entry.item, StackItem::Spell { card, face, .. }
            if crate::casting::reads_colors_spent(t, card, face)
                || crate::casting::reads_color_spent(t, card, face));
        Paying { colors, ..paying }
    }

    /// Whether the spell paid for reads the colors of mana spent to cast it, so that the
    /// payment's plans differ by the colors they spend.
    #[inline]
    pub(crate) fn reads_colors(&self) -> bool {
        self.colors
    }

    /// Whether restricted mana may pay any of it: a spell, an ability of a permanent some
    /// restriction accepts, or anything at all where some restriction lets its mana pay for
    /// everything but other spells ([`AlsoPays::Everything`]), in a game whose cards make such
    /// mana. One AND in any other game.
    #[inline]
    pub(crate) fn reads_restrictions(&self, t: &GameTable) -> bool {
        t.can(Capability::RemembersMana)
            && (self.spell.is_some() || self.abilities != 0 || pays_everything(t))
    }

    /// Whether mana under the restriction the game numbered `restriction` may be spent on it,
    /// whose source had chosen the creature type `chosen_type`
    /// ([`RememberedMana::chosen_type`]).
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell the mana was spent on"
    )]
    pub(crate) fn accepts(
        &self,
        t: &GameTable,
        restriction: RestrictionId,
        chosen_type: u8,
    ) -> bool {
        let Some((card, face)) = self.spell else {
            return (restriction.index() < 32 && self.abilities & (1 << restriction.index()) != 0)
                || t.restriction(restriction).also == AlsoPays::Everything;
        };
        let restriction: &ManaRestriction = t.restriction(restriction);
        // See CR 601.2a: a spell is cast from the zone its card was in before the stack.
        if restriction.from != ZoneSet::ALL
            && !self
                .from
                .is_some_and(|zone| restriction.from.contains(zone))
        {
            return false;
        }
        let spell: &Face = t.def(card).face(face);
        if restriction.cast.reads_chosen() {
            return spell_has_chosen(t, restriction.cast, card, face, spell, chosen_type);
        }
        rule_change::accepts(restriction.cast, spell, 0)
    }
}

/// Whether some restriction of the game lets its mana pay for everything but the spells it
/// rejects ([`AlsoPays::Everything`]), as "This mana can't be spent to cast a nonartifact
/// spell." does ([CR 106.6]): "Some spells or abilities that produce mana restrict how that
/// mana can be spent". The game numbers such restrictions last.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[inline]
fn pays_everything(t: &GameTable) -> bool {
    t.restrictions()
        .last()
        .is_some_and(|r| r.also == AlsoPays::Everything)
}

/// Whether mana under a restriction to the spells `filter` accepts may pay for a spell cast as
/// `spell`, before the mana is known: a part that reads the value the mana's source chose
/// ([`Filter::Chosen`]) may pass, as each source of such mana chose its own. The payment
/// reads that value of each mana it spends ([`Paying::accepts`]).
pub(crate) fn may_pay_for(filter: Filter, spell: &Face) -> bool {
    if !filter.reads_chosen() {
        return rule_change::accepts(filter, spell, 0);
    }
    match filter {
        Filter::Chosen(_) | Filter::Not(_) => true,
        Filter::All(fs) => fs.iter().all(|&f| may_pay_for(f, spell)),
        Filter::AnyOf(fs) => fs.iter().any(|&f| may_pay_for(f, spell)),
        other @ (Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Tapped
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::Keywords(_)
        | Filter::Renowned
        | Filter::GreatestOfController(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::SharesCreatureTypeWithThis
        | Filter::Targets { .. }
        | Filter::InZone(_)) => rule_change::accepts(other, spell, 0),
    }
}

/// Whether the spell of `card` cast as `face` passes `filter`, which reads the value numbered
/// `chosen` ([`ChosenValue::number`]) that the mana's source had chosen as it made the mana:
/// Cavern of Souls' "creature spell of the chosen type" (see [CR 106.6]): "Some spells or
/// abilities that produce mana restrict how that mana can be spent". A changeling is every
/// creature type. The spell's own characteristics are read, as any restriction reads them.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[cold]
#[inline(never)]
fn spell_has_chosen(
    t: &GameTable,
    filter: Filter,
    card: impl crate::ids::CardId,
    face: FaceIx,
    spell: &Face,
    chosen: u8,
) -> bool {
    let passes = |f: Filter| spell_has_chosen(t, f, card, face, spell, chosen);
    match filter {
        Filter::Chosen(kind) => ChosenValue::<Small>::of_number(kind, chosen).is_some_and(|v| {
            v.is_of(
                t,
                spell.types,
                spell.defined_colors(),
                t.face_subtypes(card, face),
            )
        }),
        Filter::Not(f) => !passes(*f),
        Filter::All(fs) => fs.iter().all(|&f| passes(f)),
        Filter::AnyOf(fs) => fs.iter().any(|&f| passes(f)),
        other @ (Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Tapped
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::Keywords(_)
        | Filter::Renowned
        | Filter::GreatestOfController(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::SharesCreatureTypeWithThis
        | Filter::Targets { .. }
        | Filter::InZone(_)) => rule_change::accepts(other, spell, 0),
    }
}

/// [`Paying::activating`] for the object in `slot`: out of line, as only a game whose cards
/// make restricted mana comes here.
#[cold]
#[inline(never)]
fn abilities_of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, equip: bool) -> Paying<L> {
    let permanent = s.object(slot).on_battlefield();
    let Some(you) = s.controller_or_owner(slot) else {
        return Paying::NOTHING;
    };
    let mut abilities = 0u32;
    for (i, restriction) in t.restrictions().iter().enumerate() {
        // The game numbers the restrictions that pay for abilities first.
        if !restriction.also.pays_abilities() {
            break;
        }
        let Some(filter) = restriction.also.ability_sources() else {
            if equip && permanent {
                abilities |= 1 << i;
            }
            continue;
        };
        let any_zone = matches!(restriction.also, AlsoPays::AbilitiesOfSources(_));
        if (permanent || any_zone) && filter.matches(s, t, slot, you, &Words::NONE) {
            abilities |= 1 << i;
        }
    }
    Paying {
        spell: None,
        object: None,
        abilities,
        colors: false,
        from: None,
        tap_cost: None,
        owes: 0,
    }
}

/// A permanent's mana ability whose mana is restricted, which the solver taps only for a
/// payment its restriction accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Restricted<L: Layout = Small> {
    pub(super) slot: L::Slot,
    /// The kinds of mana it makes, a bit per [`ManaColor`].
    pub(super) kinds: u8,
    /// Its restriction, by the game's number.
    pub(crate) restriction: RestrictionId,
    /// The creature type the permanent chose as it entered, by the game's number.
    pub(super) chosen_type: u8,
    /// How much mana the ability makes: "{T}: Add {C}{C}." makes two, each of which floats
    /// as mana that remembers if the payment leaves it unspent.
    pub(super) amount: u8,
}

/// The value the permanent in `slot` chose as it entered, by its number
/// ([`ChosenValue::number`]), as a restriction to "the chosen type" reads it: a creature type
/// no card of the game names, or none chosen, is [`RememberedMana::NO_TYPE`].
pub(crate) fn chosen_type<L: Layout>(s: &State<L>, slot: L::Slot) -> u8 {
    s.chosen(slot)
        .map_or(RememberedMana::<L>::NO_TYPE, ChosenValue::number)
}

/// The restricted mana ability of the permanent in `slot`, whose derived characteristics are
/// `d`, if `player` may tap it for mana now, with its place on the face: the first of its
/// abilities `wanted` accepts.
fn restricted_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    wanted: impl Fn(&vellum_card::Ability) -> bool,
) -> Option<(AbilityIx, &'static vellum_card::Ability)> {
    if !s.definition(slot).facts(t).has_restricted_mana() || !can_tap(s, player, slot, d) {
        return None;
    }
    // Its own abilities, which `State::abilities` gives only while it has them.
    s.abilities(t, slot).find_map(|(ability, a)| match ability {
        ObjectAbility::Own(index)
            if is_tap_for_mana(a)
                && a.spend().is_some()
                // A product of several terms is planned in sequence (`super::rich`).
                && a.produces() != vellum_card::ManaSet::NONE
                && wanted(a)
                && allowed(s, t, slot, a, player, || s.words_of(slot)) =>
        {
            Some((index, a))
        }
        ObjectAbility::Own(_)
        | ObjectAbility::Granted(_)
        | ObjectAbility::Merged(..)
        | ObjectAbility::Lent(..) => None,
    })
}

/// [`restricted_ability`] for a payment: the one whose mana `paying` accepts, or the first.
#[inline]
fn paying_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    paying: &Paying<L>,
    wanted: impl Fn(&vellum_card::Ability) -> bool,
) -> Option<(AbilityIx, &'static vellum_card::Ability)> {
    if t.can(Capability::SeveralRestrictedAbilities) {
        let accepted = |a: &vellum_card::Ability| {
            wanted(a)
                && (a.spend().and_then(|r| t.restriction_id(r)))
                    .is_some_and(|id| paying.accepts(t, id, chosen_type(s, slot)))
        };
        if let Some(found) = restricted_ability(s, t, player, slot, d, accepted) {
            return Some(found);
        }
    }
    restricted_ability(s, t, player, slot, d, wanted)
}

/// The sources of restricted mana a [`Small`] payment considers. One past it is [`Full`].
pub(crate) const RESTRICTED: usize = 4;

/// The restricted source info for `slot` if `player` may tap it for restricted mana now.
#[cold]
#[inline(never)]
pub(super) fn restricted_of_slot<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    paying: &Paying<L>,
) -> Option<Restricted<L>> {
    let (_, a) = paying_ability(s, t, player, slot, d, paying, |_| true)?;
    Some(restricted_info(s, t, slot, a))
}

fn restricted_info<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &'static vellum_card::Ability,
) -> Restricted<L> {
    Restricted {
        slot,
        kinds: a.produces().colors,
        amount: a.produces().amount,
        restriction: (a.spend())
            .and_then(|r| t.restriction_id(r))
            .expect("numbered"),
        chosen_type: chosen_type(s, slot),
    }
}

/// The permanents `player` controls with a restricted mana ability they may tap now, whatever
/// it would pay for: one entry for each such ability, none in a game whose cards make no
/// restricted mana.
pub(crate) fn restricted_sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<L::Queue<Restricted<L>, RESTRICTED>, Full> {
    let mut out: L::Queue<Restricted<L>, RESTRICTED> = Default::default();
    if !t.can(Capability::RemembersMana) {
        return Ok(out);
    }
    let locked = super::sources::locked(s, t, player);
    for (slot, d) in super::sources::controlled(s, player) {
        if !s.definition(slot).facts(t).has_restricted_mana() || locked.stops(slot, d) {
            continue;
        }
        let Some((first, a)) = restricted_ability(s, t, player, slot, d, |_| true) else {
            continue;
        };
        out.push(restricted_info(s, t, slot, a))?;
        if t.can(Capability::SeveralRestrictedAbilities) {
            several_more(s, t, player, slot, d, first, &mut out)?;
        }
    }
    Ok(out)
}

/// The restricted abilities of the permanent in `slot` after the one at `first`.
#[cold]
#[inline(never)]
fn several_more<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    first: AbilityIx,
    out: &mut L::Queue<Restricted<L>, RESTRICTED>,
) -> Result<(), Full> {
    let mut seen = first;
    loop {
        let after = |a: &vellum_card::Ability| {
            (s.abilities(t, slot))
                .skip_while(|&(id, _)| id != ObjectAbility::Own(seen))
                .skip(1)
                .any(|(_, other)| std::ptr::eq(other, a))
        };
        let Some((index, a)) = restricted_ability(s, t, player, slot, d, after) else {
            return Ok(());
        };
        out.push(restricted_info(s, t, slot, a))?;
        seen = index;
    }
}

/// The mana that remembers in `player`'s pool that `paying` accepts: each entry's place in
/// the pool, its kind as a [`ManaColor`] index, and whether its restriction has a rider.
pub(crate) fn accepted_entries<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> L::Queue<(u8, u8, bool), 4> {
    let mut out: L::Queue<(u8, u8, bool), 4> = Default::default();
    if !paying.reads_restrictions(t) {
        return out;
    }
    let entries = s.player(player).remembered_mana().iter();
    for (i, mana) in (0u8..).zip(entries) {
        if paying.accepts(t, mana.restriction, mana.chosen_type)
            && !out.push_if_room((
                i,
                u8::try_from(mana.color.index()).expect("one of six mana kinds"),
                t.restriction(mana.restriction).rider.is_some(),
            ))
        {
            break;
        }
    }
    out
}

/// Whether the restricted mana ability of `permanent` makes `color`, so that tapping it for
/// that mana uses it: for a source whose unrestricted abilities make none.
pub(super) fn makes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    color: ManaColor,
    paying: &Paying<L>,
) -> Option<(AbilityIx, &'static vellum_card::Ability)> {
    if !t.can(Capability::RemembersMana) {
        return None;
    }
    let slot = permanent.slot();
    let player = s.controller(slot);
    paying_ability(s, t, player, slot, s.derived(slot), paying, |a| {
        a.produces().includes(color)
    })
}

/// Adds mana in the amount left after replacements. Each unit has its own entry in the
/// pool and remembers the ability's spending restriction and what it reads from its
/// source (see CR 106.6).
pub(super) fn add_amount<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: Permanent<L>,
    ability: &'static vellum_card::Ability,
    color: ManaColor,
    amount: u64,
) -> Result<(), Full> {
    crate::coverage::hit(ability);
    debug_assert!(
        matches!(
            ability.body(),
            Behavior::Data(
                &Effect::AddMana {
                    player: Players::You,
                    ..
                } | &Effect::AddProduct {
                    player: Players::You,
                }
            )
        ),
        "a restricted mana ability only adds mana"
    );
    let mana = RememberedMana {
        color,
        ..made_by(s, t, source.slot(), ability).expect("a restricted mana ability")
    };
    let player = s.controller(source.slot());
    add_units(s, sink, source.into(), player, mana, amount)?;
    crate::continuous::layers::refresh(s, t, sink)
}

/// What each unit of mana that `ability` of the permanent in `slot` makes remembers, whatever
/// its color: `None` for an ability whose mana is not restricted.
pub(super) fn made_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &vellum_card::Ability,
) -> Option<RememberedMana<L>> {
    let restriction = ability.spend()?;
    Some(RememberedMana {
        color: ManaColor::Colorless,
        restriction: t.restriction_id(restriction).expect("numbered"),
        chosen_type: chosen_type(s, slot),
        source: s.definition(slot).record(t).0,
    })
}

/// Adds `amount` units of `mana` to `player`'s pool, each an entry of its own.
pub(super) fn add_units<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    player: Seat,
    mana: RememberedMana<L>,
    amount: u64,
) -> Result<(), Full> {
    let source = Some(source);
    for _ in 0..amount {
        let added = s.add_remembered_mana(player, source, mana)?;
        sink.note_from(source, added);
    }
    Ok(())
}

/// Spends the mana that remembers at `index` in `player`'s pool on what `paying` is for. Its
/// rider, if it has one, becomes a rule change on the spell, for as long as the spell stays
/// on the stack (CR 106.6), whose card is the source of the mana.
pub(super) fn spend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    index: usize,
    paying: Paying<L>,
) -> Result<ManaColor, Full> {
    let mana = s.spend_remembered_mana(player, index);
    debug_assert!(
        paying.accepts(t, mana.restriction, mana.chosen_type),
        "mana spent on what its restriction refuses"
    );
    if let (Some(rider), Some(spell)) = (t.restriction(mana.restriction).rider, paying.object) {
        let id = t.rule_id(rider).expect("a rider the game numbered");
        let change = Continuous::Rule(Subject::Object(spell.into()), id);
        s.start_effect(mana.source, change, Duration::Indefinite)?;
    }
    Ok(mana.color)
}
