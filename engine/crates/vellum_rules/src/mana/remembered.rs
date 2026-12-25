//! Mana that remembers ([CR 106.6]): "Some spells or abilities that produce mana restrict how
//! that mana can be spent, have an additional effect that affects the spell or ability that mana
//! is spent on, or create a delayed triggered ability (see rule 603.7a) that triggers when that
//! mana is spent. This doesn't affect the mana's type."
//!
//! Implements: CR 106.6
//!
//! A source whose mana ability makes restricted mana is a class of its own in a payment its
//! restriction accepts, and in no other ([`super::sources::Sources::of`]). Mana that remembers
//! in a pool pays only what its restriction accepts. Spent on a spell, its rider changes that
//! spell or triggers an ability ([`rider`]). Everything here is read only in a game whose cards make such mana ([`Capability::RemembersMana`]).
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_card::{ActionSet, AlsoPays, ManaRestriction, ObjectAbility, ZoneSet};

use crate::card::{Castings, Face, FaceIx, Keywords, ManaColor, Words};
use crate::continuous::ability_cost::is_raised;
use crate::continuous::rule_change::{self, Spelled};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue, Small};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::mana_memory::{REMEMBERED_MANA, RememberedMana, RestrictionId};
use vellum_kernel::reference::{Permanent, Spell};

mod reserved;
use reserved::Spared;
mod rider;
pub(crate) use rider::becomes_cast;
mod source;

use crate::state::{Casting, Derived, Pending, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, FaceFacts, GameTable, is_restricted_grant, is_tap_for_mana};

use super::sources::{allowed, can_tap};
use super::toll::{Toll, energy_of};

mod keyworded;
pub use keyworded::Keyworded;
mod limited;
pub(crate) use limited::limits_mana;
mod marked;
pub(crate) use marked::{MarksRead, mark, marks_of, marks_read};
use marked::{asked_about, counted_as_cast};
pub(super) use marked::{keep_source, spend_counted};
use snow::OfColors;
pub(super) use snow::spend_planned;
mod pool;
pub(super) use pool::{add_amount, add_units, made_by, spend};
mod snow;
mod with_x;
pub(crate) use with_x::{contains_x, may_pay};
mod spells;
use spells::spell_has_chosen;

/// What a payment is for, as mana whose restriction reads it sees it: the spell it casts, if
/// it casts one, or the permanent whose activated ability it activates.
#[derive(Clone, Copy, Debug)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each says one thing about the payment, in any combination"
)]
pub struct Paying<L: Layout = Small> {
    /// The spell's card and the face it is cast as.
    spell: Option<(L::Card, FaceIx)>,
    /// The spell on the stack, which a rider changes: none while the rules check whether a
    /// card could be cast at all.
    object: Option<Spell<L>>,
    /// For the cost of a special action, the restrictions that let their mana pay it
    /// ([`AlsoPays::SpecialActions`]). For an activated ability of a permanent, the restrictions whose
    /// [`ManaRestriction::abilities`] accept that permanent, a bit per restriction by the
    /// game's number: read as the payment starts, while the permanent is on the battlefield.
    /// The game numbers such restrictions first ([`GameTable::restriction`]).
    abilities: u32,
    /// That object, where a restriction to the sources "of the chosen type" accepts it but for the
    /// value that each such mana remembers ([`source::has_chosen`]). Only its slot, as every
    /// payment of every game copies this.
    source: Option<L::Slot>,
    /// Whether the spell reads the colors of mana spent to cast it (`Amount::ColorsSpent`), so
    /// that plans spending different colors are different choices ([`super::colors`]).
    colors: bool,
    /// The marks of the mana the spell counts, by what made it (`Amount::ManaSpentFrom`), or that a
    /// permanent it was made by asks about (`Rider::WheneverCast`), a bit each ([`marked`]).
    marks: u8,
    /// The marks of the only mana that may pay for it, a bit each, or 0 where any may: "Spend only
    /// mana produced by Treasures to cast it this way" ([`limited`]).
    only: u8,
    /// The mark of the mana that alone pays its {S} symbols, or 0 where it has none ([`snow`]).
    snow: u8,
    /// Whether that mana may be spent as though it were mana of any color, too.
    snow_any_color: bool,
    /// What it reads of the colors of the snow mana spent ([`snow::OfColors`]).
    of_colors: OfColors,
    /// How many {S} symbols a plan being paid has yet to pay ([`Paying::owing_snow`]).
    snow_owed: u32,
    /// Whether it is for the ability being activated, the top of the stack, which `marks` are read
    /// for and which remembers the mana spent ([`marked`]).
    activation: bool,
    /// Whether tapping a creature for its mana differs from tapping a land for the same mana, since
    /// the cost untaps tapped permanents ([`Paying::setting_permanents_apart`]).
    untaps: bool,
    /// The zone the spell is cast from, which a restriction may name
    /// ([`ManaRestriction::from`]): none for a payment that casts no spell, or where the spell
    /// does not remember it.
    from: Option<Zone>,
    /// A spell with a mandatory tap cost needs to distinguish sources that could pay it.
    pub(super) tap_cost: Option<(L::Slot, FaceIx, Castings)>,
    /// The life and energy the payer still pays for it once its mana is paid, which no mana
    /// ability may take ([`Paying::owing`]).
    owes: Toll,
    /// Whether it activates an exhaust ability not begun yet ([`Paying::activating_ability`]).
    pub(crate) exhausts: bool,
    /// Whether the cost paid has an {X} symbol in it ([`AlsoPays::CostsWithX`], [`with_x`]).
    contains_x: bool,
    spared: Spared<L>,
    /// The card of a spell not yet on the stack, and the options it would be cast with, which
    /// say what types it would have there ([`Paying::spelled`]).
    card_at: Option<L::Slot>,
    costs: Castings,
    /// Whether its caster has announced one or more payments of a multikicker or like cost,
    /// which `costs` has only once they are paid ([`Paying::repeating`]).
    repeats: bool,
}

impl<L: Layout> Paying<L> {
    /// A payment for no spell: an ability's cost, or one an effect asks for. Only mana whose
    /// restriction pays for everything but other spells ([`AlsoPays::Everything`]) pays it.
    pub const NOTHING: Paying<L> = Paying {
        spell: None,
        object: None,
        abilities: 0,
        source: None,
        colors: false,
        marks: 0,
        only: 0,
        snow: 0,
        snow_any_color: false,
        of_colors: OfColors::NONE,
        snow_owed: 0,
        activation: false,
        untaps: false,
        from: None,
        tap_cost: None,
        owes: Toll::NONE,
        exhausts: false,
        contains_x: false,
        spared: Spared::None,
        card_at: None,
        costs: Castings::NONE,
        repeats: false,
    };

    /// A payment for casting `face` of `card`, which is not yet on the stack.
    pub(crate) fn card(card: L::Card, face: FaceIx) -> Paying<L> {
        Paying {
            spell: Some((card, face)),
            ..Paying::NOTHING
        }
    }

    /// A payment for activating an activated ability of the object in `slot`: in a game whose
    /// cards make no restricted mana, one for nothing. Mana whose restriction lets it pay for
    /// "abilities of colorless Eldrazi" pays for no ability of an Eldrazi card in a graveyard,
    /// which is no permanent, where mana for "an ability of an Ally source" pays for an Ally
    /// card's in any zone.
    #[inline]
    pub fn activating(s: &State<L>, t: &GameTable, slot: L::Slot, ability: Keyworded) -> Paying<L> {
        if !t.can(Capability::RemembersMana) {
            return Paying::NOTHING;
        }
        abilities_of(s, t, slot, ability)
    }

    /// A payment of the cost of a special action, such as a door's unlock cost or a cost to
    /// turn a permanent face up (see CR 116.2): in a game whose cards make no restricted mana,
    /// one for nothing. `action` holds each description the action answers to, any of which lets
    /// the mana pay: a creature turned face up is also a permanent turned face up.
    #[inline]
    pub(crate) fn taking(t: &GameTable, action: ActionSet) -> Paying<L> {
        if !t.can(Capability::RemembersMana) {
            return Paying::NOTHING;
        }
        let accepts = (t.restrictions().iter().enumerate())
            .take_while(|(_, restriction)| restriction.also.pays_abilities())
            .filter(|(_, restriction)| {
                matches!(restriction.also, AlsoPays::SpecialActions(set) if set.intersects(action))
            });
        Paying {
            abilities: accepts.fold(0, |bits, (i, _)| bits | 1 << i),
            ..Paying::NOTHING
        }
    }

    /// A payment for casting the card in `slot` as its face `face`, not yet on the stack: in a
    /// game whose cards make no restricted mana, one for nothing, which reads nothing.
    #[inline]
    #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
    pub fn casting(s: &State<L>, t: &GameTable, slot: L::Slot, face: FaceIx) -> Paying<L> {
        let spared = if t.can(Capability::CardOutlet) {
            Spared::casting(s, t, slot, face)
        } else if t.can(Capability::RemembersMana) {
            Spared::Card(slot)
        } else {
            Spared::None
        };
        // The permanent whose sacrifice settles the spell's X is sacrificed after its mana.
        let paid = (t.can(Capability::XTargets))
            .then(|| crate::casting::spell_paid(s, t, slot))
            .flatten();
        let spared = paid.map_or(spared, |paid| Spared::Moved(paid, paid));
        if !t.can_either(Capability::RemembersMana, Capability::MarksMana) {
            return Paying {
                spared,
                ..Paying::NOTHING
            };
        }
        let (card, face) = s.copiable(slot).turned(t, face).record(t);
        let marks = marks_read(t, card, face)
            | asked_about(s, t, (card, face), None)
            | counted_as_cast(s, t, (card, face), None);
        Paying {
            marks,
            of_colors: OfColors::of(t, marks, &|| t.def(card).face(face).defined_colors()),
            from: Some(s.object(slot).zone()),
            contains_x: contains_x(t, t.def(card).face(face), Castings::NONE, false),
            spared,
            card_at: Some(slot),
            ..Paying::card(card, face)
        }
        .for_snow_costs(t, t.def(card).face(face))
    }

    /// The same payment by a player who then pays `life` more life for it, as "As an additional
    /// cost to cast this spell, pay 3 life." says. Mana abilities are activated before costs are
    /// paid (see CR 601.2g), and life is paid only from a life total at least as large (see
    /// CR 119.4), so one that takes life leaves that much.
    #[inline]
    pub(crate) fn owing(self, life: u16) -> Self {
        let owes = Toll { life, ..self.owes };
        Paying { owes, ..self }
    }

    /// The same payment by a player who then pays `owes` for it: life, as [`Paying::owing`] says,
    /// and energy, as "{2}, {T}, Pay {E}{E}" does.
    #[inline]
    pub(crate) fn owing_all(self, owes: Toll) -> Self {
        Paying { owes, ..self }
    }

    /// The same payment, for activating `ability`, before that begins. An exhaust ability has
    /// begun to be activated by the time mana abilities are activated to pay for it (see
    /// CR 602.2a), so an effect that lets exhaust abilities be activated again lets none of those
    /// (see CR 702.177b): "only if you haven't begun to activate an exhaust ability this turn."
    #[inline]
    pub(crate) fn activating_ability(self, ability: &vellum_card::Ability) -> Self {
        self.exhausting(ability.limit() == vellum_card::Limit::Exhaust)
            .for_ability(ability)
    }

    /// The same payment, which begins to activate an exhaust ability if `exhausts`.
    #[inline]
    pub(crate) fn exhausting(self, exhausts: bool) -> Self {
        Paying { exhausts, ..self }
    }

    /// The life the payer still pays for it once its mana is paid.
    #[inline]
    pub(crate) fn owes(self) -> u16 {
        self.owes.life
    }

    /// The life and energy the payer still pays for it once its mana is paid.
    #[inline]
    pub(crate) fn owes_all(self) -> Toll {
        self.owes
    }

    /// The most energy the mana abilities `player` activates for this payment may take.
    #[cold]
    #[inline(never)]
    pub(super) fn energy_for_mana(self, s: &State<L>, t: &GameTable, player: Seat) -> u64 {
        energy_of(s, t, player).saturating_sub(self.owes.energy.into())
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
        u64::try_from(life - i64::from(self.owes.life)).unwrap_or(0)
    }

    /// A payment for the spell or ability on the stack, a spell cast `free` of its mana cost
    /// ([`vellum_kernel::pending::Casting::free`]) or not.
    #[inline]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell being paid for"
    )]
    pub(crate) fn entry(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        free: bool,
    ) -> Paying<L> {
        let mut paying = Self::spending(s, t, entry, free)
            .owing_all(crate::casting::owed::after_mana(s, t, entry));
        if t.can(Capability::CardOutlet)
            && let StackItem::Spell {
                object, card, face, ..
            } = entry.item
            && t.def(card).face(face).keywords.contains(Keywords::DELVE)
        {
            paying.spared = Spared::All(object.slot);
        }
        paying.untaps = reserved::untaps(t, entry);
        if t.can(Capability::PricedMana)
            && let StackItem::Activated { paid, .. } = entry.item
            && let Some(source) = entry.object()
            && let Some(ability) = entry.ability_in(t)
        {
            let granted = paid.map(|granter| granter.slot);
            paying = crate::casting::spare_moved(paying, t, source.slot, ability, granted);
        }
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
    fn spending(s: &State<L>, t: &GameTable, entry: &StackEntry<L>, free: bool) -> Paying<L> {
        if !t.can_either(Capability::RemembersMana, Capability::MarksMana) {
            return Paying::colors_of(t, entry, Paying::NOTHING);
        }
        let paying = match entry.item {
            StackItem::Spell { card, face, .. } => {
                let object = entry.spell().and_then(|spell| s.spell(spell));
                let cast = object.zip(entry.controller().into());
                let marks = marks_read(t, card, face)
                    | asked_about(s, t, (card, face), cast)
                    | counted_as_cast(s, t, (card, face), cast);
                Paying {
                    object,
                    marks,
                    of_colors: OfColors::of_spell(s, t, marks, object),
                    // Kept for every spell in a game with a restriction that asks for it.
                    from: object.and_then(|spell| s.cast_from(spell.slot())),
                    ..Paying::card(card, face)
                }
            }
            StackItem::Activated { of, .. } => (of.source)
                .filter(|&source| s.is_current(source))
                .map_or(Paying::NOTHING, |source| {
                    let keyworded = entry.ability_in(t).map_or(Keyworded::No, Keyworded::of);
                    abilities_of(s, t, source.slot, keyworded)
                }),
            StackItem::Triggered { .. } => Paying::NOTHING,
        };
        let snow_any_color = t.can(Capability::MarksMana)
            && (paying.object).is_some_and(|spell| s.paid_with_snow_as_any_color(spell.into()));
        let paying = paying.spending_snow_as_any_color(t, snow_any_color);
        let repeats = matches!(s.pending(), Pending::Casting(c) if !c.replicates.is_zero());
        let paying = paying.for_entry(t, entry, free).repeating(repeats);
        Paying::colors_of(t, entry, paying)
    }

    /// [`Paying::entry`] for the spell or ability that `c` is casting. The pending cast can be
    /// behind `c`, which has its latest choices: the number of multikicker payments among them.
    #[inline]
    pub(crate) fn of_cast(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        c: &Casting<L>,
    ) -> Paying<L> {
        let paying = Paying::entry(s, t, entry, c.free());
        Paying {
            repeats: paying.repeats || !c.replicates.is_zero(),
            ..paying
        }
    }

    /// The same payment, by a caster who has announced one or more payments of a cost that may
    /// be paid any number of times, such as a multikicker cost, if `repeats`.
    #[inline]
    pub(crate) fn repeating(self, repeats: bool) -> Self {
        Paying { repeats, ..self }
    }

    /// Whether restricted mana may pay any of it: a spell, an ability of a permanent some
    /// restriction accepts, or anything at all where some restriction lets its mana pay for
    /// everything but other spells ([`AlsoPays::Everything`]), in a game whose cards make such
    /// mana. One AND in any other game.
    #[inline]
    pub(crate) fn reads_restrictions(&self, t: &GameTable) -> bool {
        t.can(Capability::RemembersMana)
            && (self.spell.is_some()
                || self.abilities != 0
                || self.contains_x
                || pays_everything(t))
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
        s: &State<L>,
        t: &GameTable,
        restriction: RestrictionId,
        chosen_type: u8,
    ) -> bool {
        if self.contains_x && t.restriction(restriction).also == AlsoPays::CostsWithX {
            return true;
        }
        let Some((card, face)) = self.spell else {
            let bit = restriction.index() < 32 && self.abilities & (1 << restriction.index()) != 0;
            let also = t.restriction(restriction).also;
            return (bit
                && (self.source)
                    .is_none_or(|source| source::has_chosen(s, t, also, source, chosen_type)))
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
        if restriction.cast.reads_chosen() {
            let spelled = self.spelled(s, t, spell);
            return spell_has_chosen(
                t,
                restriction.cast,
                card,
                face,
                spell,
                spelled.as_ref(),
                chosen_type,
            );
        }
        let spelled = self.spelled(s, t, spell);
        rule_change::accepts_spelled(restriction.cast, spell, spelled.as_ref(), 0)
    }

    /// The types of the spell paid for, where they may differ from those of its face `spell`
    /// ([`Spelled::of`]). The player only matters to a card not yet on the stack, which is cast
    /// by its owner, or on their own turn from a graveyard that all share.
    #[inline]
    fn spelled<'t>(&self, s: &State<L>, t: &'t GameTable, spell: &Face) -> Option<Spelled<'t>> {
        let slot = self.object.map(Spell::slot).or(self.card_at)?;
        let player = (s.controller_or_owner(slot)).unwrap_or_else(|| s.turn().active());
        Spelled::paid_for(s, t, player, slot, spell, (self.costs, self.repeats))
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
        .is_some_and(|r| r.also.pays_everything())
}

/// [`Paying::activating`] for the object in `slot`: out of line, as only a game whose cards
/// make restricted mana comes here.
#[cold]
#[inline(never)]
fn abilities_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: Keyworded,
) -> Paying<L> {
    let permanent = s.object(slot).on_battlefield();
    let Some(you) = s.controller_or_owner(slot) else {
        return Paying::NOTHING;
    };
    let mut abilities = 0u32;
    let mut source = None;
    for (i, restriction) in t.restrictions().iter().enumerate() {
        // The game numbers the restrictions that pay for abilities first.
        if !restriction.also.pays_abilities() {
            break;
        }
        let Some(filter) = restriction.also.ability_sources() else {
            if permanent && ability.paid_by(restriction.also) {
                abilities |= 1 << i;
            }
            continue;
        };
        let any_zone = matches!(restriction.also, AlsoPays::AbilitiesOfSources(_));
        if !permanent && !any_zone {
            continue;
        }
        if filter.reads_chosen() {
            if source::may_have_chosen(s, t, *filter, slot, you) {
                abilities |= 1 << i;
                source = Some(slot);
            }
        } else if filter.matches(s, t, slot, you, &Words::NONE) {
            abilities |= 1 << i;
        }
    }
    Paying {
        abilities,
        source,
        ..Paying::NOTHING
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

/// Whether the permanent in `slot` may have a mana ability whose mana is restricted: one its face
/// prints, or one a continuous effect grants it (see CR 613.1f).
#[expect(
    clippy::inline_always,
    reason = "scans of mana sources ask this of every permanent, and a call costs more than it does"
)]
#[inline(always)]
pub(super) fn may_have_restricted<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has_restricted(s, t, slot, s.definition(slot).facts(t))
}

/// [`may_have_restricted`] for a caller that has read `facts`, those of the face of the permanent
/// in `slot`.
#[expect(
    clippy::inline_always,
    reason = "scans of mana sources ask this of every permanent, and a call costs more than it does"
)]
#[inline(always)]
pub(super) fn has_restricted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    facts: FaceFacts,
) -> bool {
    facts.has_restricted_mana() || is_granted_restricted(s, t, slot)
}

/// Whether a continuous effect grants the permanent in `slot` a restricted mana ability: never,
/// after one test, in a game with no card that grants one.
#[inline]
pub(super) fn is_granted_restricted<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.can(Capability::GrantsRestrictedMana) && has_restricted_grant(s, t, slot)
}

/// Whether the permanent in `slot` has a restricted mana ability for {T} beside one that
/// sacrifices it, one of the two granted: a Treasure granted restricted mana, or a creature with
/// restricted mana of its own that returned as a Treasure. Sacrificing it is then an option of
/// its own, so that choosing a color never sacrifices what only had to be tapped.
#[inline]
pub(super) fn restricted_beside_sacrifice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    is_granted_restricted(s, t, slot)
        || (super::sources::is_granted_alternative(s, t, slot)
            && s.definition(slot).facts(t).has_restricted_mana())
}

#[cold]
#[inline(never)]
fn has_restricted_grant<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.abilities(t, slot)
        .any(|(ability, a)| matches!(ability, ObjectAbility::Granted(_)) && is_restricted_grant(a))
}

/// The restricted mana ability of the permanent in `slot`, whose derived characteristics are
/// `d`, if `player` may tap it for mana now, with which of its abilities it is: the first of its
/// own and granted abilities that `wanted` accepts.
fn restricted_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    wanted: &dyn Fn(ObjectAbility, &vellum_card::Ability) -> bool,
) -> Option<(ObjectAbility, &'static vellum_card::Ability)> {
    if !may_have_restricted(s, t, slot) || !can_tap(s, t, player, slot, d) {
        return None;
    }
    // Its own abilities, which `State::abilities` gives only while it has them.
    s.abilities(t, slot).find_map(|(ability, a)| match ability {
        ObjectAbility::Own(_) | ObjectAbility::Granted(_)
            if is_tap_for_mana(a)
                && a.spend().is_some()
                // A product of several terms is planned in sequence (`super::rich`).
                && a.produces() != vellum_card::ManaSet::NONE
                && wanted(ability, a)
                // One that a static ability gives a price is planned in sequence too.
                && !is_raised(s, t, player, slot, a)
                && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability)) =>
        {
            Some((ability, a))
        }
        ObjectAbility::Own(_)
        | ObjectAbility::Granted(_)
        | ObjectAbility::Merged(..)
        | ObjectAbility::Lent(..)
        | ObjectAbility::CardGrant(_) => None,
    })
}

/// The kinds of restricted mana `player` may tap the permanent in `slot` for now, with any of its
/// abilities, as they float mana at priority.
pub(super) fn restricted_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
) -> u8 {
    let kinds = std::cell::Cell::new(0);
    // Accepts none, so that every ability is asked.
    let none = restricted_ability(s, t, player, slot, d, &|_, a| {
        kinds.set(kinds.get() | a.produces().colors);
        false
    });
    debug_assert!(none.is_none(), "no ability was accepted");
    kinds.get()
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
    wanted: &dyn Fn(&vellum_card::Ability) -> bool,
) -> Option<(ObjectAbility, &'static vellum_card::Ability)> {
    if t.can(Capability::SeveralRestrictedAbilities) {
        let accepted = |_: ObjectAbility, a: &vellum_card::Ability| {
            wanted(a)
                && (a.spend().and_then(|r| t.restriction_id(r)))
                    .is_some_and(|id| paying.accepts(s, t, id, chosen_type(s, slot)))
        };
        if let Some(found) = restricted_ability(s, t, player, slot, d, &accepted) {
            return Some(found);
        }
    }
    restricted_ability(s, t, player, slot, d, &|_, a| wanted(a))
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
    let (_, a) = paying_ability(s, t, player, slot, d, paying, &|_| true)?;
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
        if !may_have_restricted(s, t, slot) || locked.stops(slot, d) {
            continue;
        }
        let Some((first, a)) = restricted_ability(s, t, player, slot, d, &|_, _| true) else {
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
    first: ObjectAbility,
    out: &mut L::Queue<Restricted<L>, RESTRICTED>,
) -> Result<(), Full> {
    let mut seen = first;
    loop {
        let after = |ability: ObjectAbility, _: &vellum_card::Ability| {
            (s.abilities(t, slot))
                .skip_while(|&(id, _)| id != seen)
                .skip(1)
                .any(|(later, _)| later == ability)
        };
        let Some((ability, a)) = restricted_ability(s, t, player, slot, d, &after) else {
            return Ok(());
        };
        out.push(restricted_info(s, t, slot, a))?;
        seen = ability;
    }
}

/// The most mana that remembers one payment spends from a pool: a bit each in a plan's set
/// (`mana::solver::RememberedSet`). A pool holds more only after a player floats that much by
/// hand, and the rest stays for the next payment.
const MOST_ACCEPTED: usize = 32;

/// The mana that remembers in `player`'s pool that `paying` accepts: each entry's place in
/// the pool, its kind as a [`ManaColor`] index, and whether its restriction has a rider.
pub(crate) fn accepted_entries<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> L::Queue<(u8, u8, bool), REMEMBERED_MANA> {
    let mut out: L::Queue<(u8, u8, bool), REMEMBERED_MANA> = Default::default();
    if !paying.reads_restrictions(t) {
        return out;
    }
    let entries = s.player(player).remembered_mana().iter();
    for (i, mana) in (0u8..).zip(entries) {
        if out.len() == MOST_ACCEPTED {
            break;
        }
        if (paying.only == 0 || mana.marks & paying.only != 0)
            && paying.accepts(s, t, mana.restriction, mana.chosen_type)
            && !out.push_if_room((
                i,
                u8::try_from(mana.color.index()).expect("one of six mana kinds"),
                paying.rides(s, t, mana.restriction),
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
) -> Option<(ObjectAbility, &'static vellum_card::Ability)> {
    if !t.can(Capability::RemembersMana) {
        return None;
    }
    let slot = permanent.slot();
    let player = s.controller(slot);
    paying_ability(s, t, player, slot, s.derived(slot), paying, &|a| {
        a.produces().includes(color)
    })
}

/// Whether a source with a mana ability that sacrifices it taps for `color` with a restricted mana
/// ability instead ([`restricted_beside_sacrifice`]), as a Treasure under Mm'menon, the Right Hand
/// does for {U}: at priority, or toward a payment that accepts that mana. The sacrifice is then
/// an option of its own ([`super::sources::is_alternative`]).
pub(super) fn taps_beside_sacrifice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    color: ManaColor,
    paying: Option<&Paying<L>>,
) -> bool {
    restricted_beside_sacrifice(s, t, slot)
        && restricted_ability(s, t, s.controller(slot), slot, s.derived(slot), &|_, a| {
            a.produces().includes(color)
                && paying.is_none_or(|paying| {
                    (a.spend().and_then(|r| t.restriction_id(r)))
                        .is_some_and(|id| paying.accepts(s, t, id, chosen_type(s, slot)))
                })
        })
        .is_some()
}
