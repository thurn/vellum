//! Casting prohibitions that can depend on the proposed mana value of a spell.
//!
//! Implements: none. Reads rules already in force (see CR 601.3).

use std::cell::Cell;
use vellum_card::{Comparison, Stat, StatValue};
use vellum_kernel::filter::parity_holds;

use vellum_card::{Amount, Governed, RuleChange, Types, When};

use crate::card::{Face, Words};
use crate::filter::Filter;
use crate::ids::Seat;
use crate::layout::{Layout, UnsignedNumber as _};
use crate::state::{Count, RuleId, RuleKind, Rules, State, TurnFlag};
use crate::table::{Capability, GameTable};

use super::{Spelled, accepts_through, any_accepts, spells_of, unignored};

/// The scratch state of a cast probe. The land count and capacity marker share one cell
/// so building an ordinary priority decision initializes one field.
pub(crate) struct CastProbe(Cell<i64>);

impl CastProbe {
    const UNCOUNTED: i64 = -1;
    const INCOMPLETE: i64 = -2;

    pub(crate) const fn new() -> Self {
        Self(Cell::new(Self::UNCOUNTED))
    }

    pub(crate) fn mark_incomplete(&self) {
        self.0.set(Self::INCOMPLETE);
    }

    pub(crate) fn incomplete(&self) -> bool {
        self.0.get() == Self::INCOMPLETE
    }

    fn lands<L: Layout>(&self, s: &State<L>, player: Seat) -> u64 {
        let cached = self.0.get();
        if cached >= 0 {
            return cached.cast_unsigned();
        }

        let count = permanents_of(s, player, Types::LAND).min(i64::MAX.cast_unsigned());
        if cached == Self::UNCOUNTED {
            self.0.set(count.cast_signed());
        }
        count
    }
}

/// How many permanents with one of `types` `player` controls.
fn permanents_of<L: Layout>(s: &State<L>, player: Seat, types: Types) -> u64 {
    s.permanents_with_derived()
        .filter(|(_, d)| d.controller == player && d.types.intersects(types))
        .map(|(slot, _)| s.multiplicity(slot))
        .fold(0, u64::saturating_add)
}

/// Whether the free cost that the rule change `id` gives the spells `spells` accepts is one for
/// `face` of the card in `slot`, cast by `player`. A limit by the permanents they control counts
/// them as the cast is offered, and reads the mana value with X as 0, as it is for a spell cast
/// without paying its mana cost.
#[inline]
pub(crate) fn accepts_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (id, spells): (RuleId, &Filter),
    (slot, face): (L::Slot, &Face),
) -> bool {
    let spelled = Spelled::proposed(s, t, player, slot, face);
    let spelled = spelled.as_ref();
    // Asked of every card in hand at each priority, so without a set made for the one rule.
    if !s.changes_text() {
        return accepts_free_through(s, player, spells, (face, spelled), &Words::NONE);
    }
    any_accepts(s, t, player, Rules::NONE.with(id), &|_, words| {
        accepts_free_through(s, player, spells, (face, spelled), words)
    })
}

/// [`accepts_free`], with the filter read through `words`.
#[inline]
fn accepts_free_through<L: Layout>(
    s: &State<L>,
    player: Seat,
    spells: &Filter,
    (face, spelled): (&Face, Option<&Spelled>),
    words: &Words,
) -> bool {
    if let Filter::All(filters) = *spells {
        // At each priority the game can check every card in hand. Use the simple type checks
        // in `accepts` to reject a spell before reading its mana cost.
        // Test the types here, before the call for any other filter: they reject most cards.
        (filters.iter()).all(|&filter| {
            if let Filter::Types(types) = filter {
                spelled
                    .map_or(face.types, |spell| spell.types)
                    .intersects(types)
            } else {
                accepts_through(filter, face, spelled, 0, words)
            }
        })
    } else if let Some(types) = spells.mana_value_at_most_casters() {
        within_count(s, player, types, face)
    } else {
        accepts_through(*spells, face, spelled, 0, words)
    }
}

/// Only a rule that compares mana value with how many permanents of some types the caster controls
/// needs a battlefield scan.
#[cold]
#[inline(never)]
fn within_count<L: Layout>(s: &State<L>, player: Seat, types: Types, face: &Face) -> bool {
    face.cost.mana_value_with_x(0) <= permanents_of(s, player, types)
}

/// The prohibition for a particular proposed X (see [CR 202.3e]): "X is treated as the
/// number chosen for it while the object is on the stack." The face's mana cost supplies
/// its mana value (see [CR 202.3]), including when the player pays an alternative cost.
///
/// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
#[inline]
pub(crate) fn prohibits_cast_at_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face): (L::Slot, &Face),
    x: u64,
    probe: &CastProbe,
) -> bool {
    prohibits_cast_valued(s, t, player, (slot, face), face, x, probe)
}

/// [`prohibits_cast_at_x`] for a spell whose mana value is that of the mana cost of `valued`
/// rather than of the face being cast: the front face of one cast transformed. `slot` holds the
/// card, which is judged as the spell it would be ([`Spelled::proposed`]).
#[inline(never)]
pub(super) fn prohibits_cast_valued<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face): (L::Slot, &Face),
    valued: &Face,
    x: u64,
    probe: &CastProbe,
) -> bool {
    let rules = s.rules_for(player).common(t.rules_of(RuleKind::CantCast));
    let rules = unignored(s, t, player, rules);
    if rules.is_empty() {
        return false;
    }
    if !rules.common(t.rules_of_every_spell()).is_empty() {
        return true;
    }
    let lands = || probe.lands(s, player);
    let spelled = Spelled::proposed(s, t, player, slot, face);
    let spelled = spelled.as_ref();
    let colors = spelled.map_or_else(|| face.defined_colors(), |spell| spell.colors);
    let stops = |id, words: &Words| {
        let rule = t.rule(id);
        // See CR 102.1: "The active player is the player whose turn it is."
        if rule.when == When::OnlyOnOwnTurn && s.turn().active() == player {
            return false;
        }
        if let Governed::SpellCap { spells, limit } = rule.what {
            // See CR 601.3: a rule can prohibit beginning to cast the spell.
            // See CR 601.2i: spells already cast this turn count even if countered or cast
            // before the cap entered.
            accepts_through(spells, face, spelled, 0, words)
                && if spells == Filter::Any {
                    s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, player)
                        .to_u32_saturating()
                        >= u32::from(limit)
                } else if matches!(
                    spells,
                    Filter::Not(&Filter::Types(types)) if types == Types::CREATURE
                ) && limit <= 1
                {
                    limit == 0 || s.turn_flagged(TurnFlag::NoncreatureSpellCast, player)
                } else {
                    s.casts_matching(t, &spells, player).to_u32_saturating() >= u32::from(limit)
                }
        } else if let Governed::MoreSpellsThisTurn(_) = rule.what {
            // See CR 601.3: each effect that started the rule keeps the total it allows.
            let cast = spells_cast(s, t, player);
            s.started_rules_each(player, rules)
                .any(|(of, total)| of == id && cast >= total)
        } else if keeps_a_number(rule) {
            // See CR 601.3: each effect that started the rule stops its own mana value.
            let value = valued.cost.mana_value_with_x(x);
            s.started_rules_each(player, rules)
                .any(|(of, by)| of == id && u64::from(by) == value)
        } else if spells_of(rule).is_of_chosen_mana_value() {
            let value = valued.cost.mana_value_with_x(x);
            accepts_but_for_the_number(spells_of(rule), face, spelled, words)
                && numbers_chosen(s, t, player, Rules::NONE.with(id))
                    .any(|(_, number)| u64::from(number) == value)
        } else if spells_of(rule).is_of_chosen_color() {
            !colors.is_empty()
                && accepts_but_for_the_color(spells_of(rule), face, spelled, words)
                && colors_chosen(s, t, player, Rules::NONE.with(id))
                    .any(|(_, chosen)| colors.intersects(chosen))
        } else if spells_of(rule).is_of_chosen_card_type() {
            accepts_but_for_the_type(spells_of(rule), face, spelled, words)
                && types_chosen(s, t, player, Rules::NONE.with(id)).any(|(_, chosen)| {
                    spelled
                        .map_or(face.types, |spell| spell.types)
                        .intersects(chosen)
                })
        } else if spells_of(rule).is_of_last_spells_color() {
            // See CR 601.3: the spell is judged before it is announced, so the last one is still
            // the one cast before it.
            colors.intersects(s.last_spell_colors(t))
                && accepts_but_for_the_color(spells_of(rule), face, spelled, words)
        } else {
            prohibits_face(spells_of(rule), (face, spelled), valued, x, &lands, words)
        }
    };
    any_accepts(s, t, player, rules, &stops)
}

/// The number that each permanent making one of `rules` for `player` chose as it entered. A
/// rule change is numbered once for the game, so two permanents that make the same one can stop
/// two mana values.
fn numbers_chosen<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    rules: Rules,
) -> impl Iterator<Item = (RuleId, u32)> + 'a {
    s.chosen_numbers().flat_map(move |(maker, number)| {
        super::named::made_for(s, t, rules, player, maker).map(move |id| (id, number.into()))
    })
}

/// Whether the spell `face` would be passes what `filter` asks beside its mana value
/// ([`Filter::is_of_chosen_mana_value`]): "noncreature".
fn accepts_but_for_the_number(
    filter: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    words: &Words,
) -> bool {
    if let Filter::All(filters) = filter {
        (filters.iter()).all(|&filter| accepts_but_for_the_number(filter, face, spelled, words))
    } else {
        filter.is_of_chosen_mana_value() || accepts_through(filter, face, spelled, 0, words)
    }
}

/// The colors that each permanent making one of `rules` for `player` chose as it entered. A
/// rule change is numbered once for the game, so two permanents that make the same one can stop
/// two colors.
fn colors_chosen<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    rules: Rules,
) -> impl Iterator<Item = (RuleId, vellum_card::Colors)> + 'a {
    s.chosen_colors().flat_map(move |(maker, colors)| {
        super::named::made_for(s, t, rules, player, maker).map(move |id| (id, colors))
    })
}

/// The card type that each permanent making one of `rules` for `player` chose as it entered. A
/// rule change is numbered once for the game, so two permanents that make the same one can stop
/// two card types.
fn types_chosen<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    rules: Rules,
) -> impl Iterator<Item = (RuleId, Types)> + 'a {
    s.chosen_card_types().flat_map(move |(maker, types)| {
        super::named::made_for(s, t, rules, player, maker).map(move |id| (id, types))
    })
}

/// Whether the spell `face` would be passes what `filter` asks beside the chosen card type
/// ([`Filter::is_of_chosen_card_type`]).
fn accepts_but_for_the_type(
    filter: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    words: &Words,
) -> bool {
    if let Filter::All(filters) = filter {
        (filters.iter()).all(|&filter| accepts_but_for_the_type(filter, face, spelled, words))
    } else {
        filter.is_of_chosen_card_type() || accepts_through(filter, face, spelled, 0, words)
    }
}

/// Whether the spell `face` would be passes what `filter` asks beside the chosen color
/// ([`Filter::is_of_chosen_color`]) or the last spell's ([`Filter::is_of_last_spells_color`]).
fn accepts_but_for_the_color(
    filter: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    words: &Words,
) -> bool {
    if let Filter::All(filters) = filter {
        (filters.iter()).all(|&filter| accepts_but_for_the_color(filter, face, spelled, words))
    } else {
        filter.is_of_chosen_color()
            || filter.is_of_last_spells_color()
            || accepts_through(filter, face, spelled, 0, words)
    }
}

/// How many spells `player` has cast this turn, countered ones too (see CR 601.2i).
fn spells_cast<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u32 {
    s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, player)
        .to_u32_saturating()
}

/// The spells `player` may have cast this turn once `more` further ones are, counted now: what
/// an effect that says "you can cast only [more] more spells this turn" keeps
/// ([`Governed::MoreSpellsThisTurn`]).
#[cold]
#[inline(never)]
pub(crate) fn total_after<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, more: u8) -> u32 {
    spells_cast(s, t, player).saturating_add(more.into())
}

/// Whether `rule` stops spells of the one mana value each effect that started it kept.
fn keeps_a_number(rule: &RuleChange) -> bool {
    matches!(rule.what, Governed::CastSpells(filter) if filter.is_mana_value_of_that_spell())
}

/// The values of X at which `face`, which has {X}, has a mana value that an effect stops
/// `player` casting (see CR 202.3e), in no order. Each rules out one value, so a larger X may
/// still be chosen.
fn barred_xs<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    face: &Face,
) -> impl Iterator<Item = u64> + 'a {
    let rules = s.rules_for(player).common(t.rules_of(RuleKind::CantCast));
    let base = face.cost.mana_value_with_x(0);
    let per = u64::from(face.cost.x);
    let barred = move |(_, by): (RuleId, u32)| {
        let over = u64::from(by).checked_sub(base)?;
        (over.checked_rem(per) == Some(0)).then(|| over / per)
    };
    let stops = |id, words: &Words| {
        matches!(t.rule(id).what, Governed::CastSpells(filter)
            if filter.is_of_chosen_mana_value() && accepts_but_for_the_number(filter, face, None, words))
    };
    let of_the_number = (rules.iter())
        .filter(|&id| any_accepts(s, t, player, Rules::NONE.with(id), &stops))
        .fold(Rules::NONE, Rules::with);
    (s.started_rules_each(player, rules))
        .filter(|&(id, _)| keeps_a_number(t.rule(id)))
        .chain(numbers_chosen(s, t, player, of_the_number))
        .filter_map(barred)
}

/// Whether a rule stops `player` casting `face`, which has {X}, with every even X, and with every
/// odd X. "Spells with even mana values" are those with every second X where the cost has one {X}
/// or three, and those with every X or with none where it has two, since {X}{X} adds twice the
/// number chosen (see CR 202.3e).
fn barred_parities<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, face: &Face) -> [bool; 2] {
    let mut barred = [false; 2];
    for id in s
        .rules_for(player)
        .common(t.rules_of(RuleKind::CantCast))
        .iter()
    {
        if let Governed::CastSpells(filter) = t.rule(id).what
            && filter.has_mana_value_parity()
        {
            // The filter compares nothing else with a number, so any two values of X in a row
            // answer for all of them.
            for (barred, x) in barred.iter_mut().zip(0..) {
                let stops =
                    |_, words: &Words| prohibits_face(filter, (face, None), face, x, &|| 0, words);
                *barred |= any_accepts(s, t, player, Rules::NONE.with(id), &stops);
            }
        }
    }
    barred
}

/// The least X from `least` whose mana value no lower limit, no effect's number and no odd or
/// even rule stops, or one still to refuse where every X is stopped.
#[cold]
#[inline(never)]
pub(crate) fn least_allowed_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    least: u64,
) -> u64 {
    let mut x = past_lower_limits(s, t, player, face, least);
    let parities = barred_parities(s, t, player, face);
    if parities == [true; 2] {
        return x;
    }
    while parities[usize::from(x % 2 == 1)]
        || barred_xs(s, t, player, face).any(|barred| barred == x)
    {
        x += 1;
    }
    x
}

/// The least X from `least` whose mana value is past every lower limit on the spells `player` may
/// cast, as "can't cast spells with mana value 3 or less" is. A rule that stops the largest X a
/// cast can announce stops every X here and raises nothing.
///
/// See [CR 202.3e](https://yawgatog.com/resources/magic-rules/#R2023e): "X is treated as the number
/// chosen for it while the object is on the stack."
fn past_lower_limits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    least: u64,
) -> u64 {
    let mut x = least;
    for id in s
        .rules_for(player)
        .common(t.rules_of(RuleKind::CantCast))
        .iter()
    {
        if let Governed::CastSpells(filter) = t.rule(id).what
            && filter.has_mana_value_floor()
        {
            let stops = |x| {
                let stops =
                    |_, words: &Words| prohibits_face(filter, (face, None), face, x, &|| 0, words);
                any_accepts(s, t, player, Rules::NONE.with(id), &stops)
            };
            // A larger X only takes the mana value further past a lower limit.
            if !stops(u64::from(u8::MAX)) {
                while stops(x) {
                    x += 1;
                }
            }
        }
    }
    x
}

/// [`least_allowed_x`] of the least X a cast announces, in a game where an effect can rule out
/// values of it. Past the values a byte holds, the X given is still one to refuse.
#[inline]
pub(crate) fn raised_least_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    least: u8,
) -> u8 {
    if face.cost.x == 0 || !t.can(Capability::DynamicCastLimit) {
        return least;
    }
    u8::try_from(least_allowed_x(s, t, player, face, least.into())).unwrap_or(u8::MAX)
}

/// The values of X that rules stop beside the upper limits: single ones, which an effect's number
/// names, and every even or every odd one.
pub(crate) struct BarredXs {
    single: Vec<u64>,
    /// Whether every even X is stopped, and every odd X.
    parities: [bool; 2],
}

impl BarredXs {
    pub(crate) const NONE: BarredXs = BarredXs {
        single: Vec::new(),
        parities: [false; 2],
    };

    pub(crate) const fn is_empty(&self) -> bool {
        self.single.is_empty() && !self.parities[0] && !self.parities[1]
    }

    pub(crate) fn contains(&self, x: u64) -> bool {
        self.stops_parity_of(x) || self.single.contains(&x)
    }

    /// Whether every X that is odd, or even, as `x` is, is stopped.
    pub(crate) const fn stops_parity_of(&self, x: u64) -> bool {
        self.parities[(x % 2) as usize]
    }

    /// The single values stopped.
    pub(crate) fn single(&self) -> &[u64] {
        &self.single
    }

    /// How far apart the values of X are that a search goes through: 2 where every second one is
    /// stopped.
    pub(crate) const fn stride(&self) -> u8 {
        if self.parities[0] == self.parities[1] {
            1
        } else {
            2
        }
    }

    /// The greatest X from `least` to `x` that is not stopped.
    pub(crate) fn allowed_up_to(&self, x: u64, least: u64) -> Option<u64> {
        if self.parities == [true; 2] {
            return None;
        }
        (least..=x).rev().find(|&x| !self.contains(x))
    }
}

/// The X values that rules stop `player` choosing for `face`, beside the upper limits.
#[cold]
#[inline(never)]
pub(crate) fn prohibited_x_values<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> BarredXs {
    if face.cost.x == 0 {
        return BarredXs::NONE;
    }
    BarredXs {
        single: barred_xs(s, t, player, face).collect(),
        parities: barred_parities(s, t, player, face),
    }
}

/// A cast restriction combines the characteristics of `face`, as `spelled` changes them, with the proposed mana value,
/// that of the mana cost of `valued` (see CR 712.6b). Of these limits the upper one, a lower one and
/// an odd or even mana value read the proposed X: a larger X can only cross an upper limit or get
/// past a lower one ([`past_lower_limits`]), and [`barred_parities`] finds the others.
fn prohibits_face(
    filter: Filter,
    (face, spelled): (&Face, Option<&Spelled>),
    valued: &Face,
    x: u64,
    lands: &dyn Fn() -> u64,
    words: &Words,
) -> bool {
    if let Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::MoreThan,
        value: StatValue::Amount(amount),
    } = filter
    {
        let limit = if let Amount::Fixed(n) = amount {
            u64::from(*n)
        } else {
            debug_assert!(amount.counts_casters_lands());
            lands()
        };
        valued.cost.mana_value_with_x(x) > limit
    } else if let Filter::Stat {
        stat: Stat::ManaValue,
        cmp: cmp @ (Comparison::AtMost | Comparison::LessThan),
        value: StatValue::Number(n),
    } = filter
    {
        let value = valued.cost.mana_value_with_x(x).cast_signed();
        cmp.holds_wide(value, n.into())
    } else if let Filter::Stat {
        stat: Stat::ManaValue,
        cmp,
        value: value @ (StatValue::Odd | StatValue::Even),
    } = filter
    {
        // 0 is even. The cast to a signed number keeps whether a number is odd.
        parity_holds(valued.cost.mana_value_with_x(x).cast_signed(), cmp, value)
    } else if let Filter::All(filters) = filter {
        filters
            .iter()
            .all(|&filter| prohibits_face(filter, (face, spelled), valued, x, lands, words))
    } else if let Filter::AnyOf(filters) = filter {
        filters
            .iter()
            .any(|&filter| prohibits_face(filter, (face, spelled), valued, x, lands, words))
    } else if let Filter::Not(&filter) = filter {
        // Under a "not", every other comparison reads an X of 0, as one on its own does.
        !prohibits_face(filter, (face, spelled), valued, 0, lands, words)
    } else if let Filter::Stat {
        stat: Stat::ManaValue,
        ..
    } = filter
    {
        accepts_through(filter, valued, None, 0, words)
    } else {
        accepts_through(filter, face, spelled, 0, words)
    }
}
