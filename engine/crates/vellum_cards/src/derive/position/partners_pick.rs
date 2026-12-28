//! The choice of a starting permanent among the props, every card and a card's own tokens.

use vellum_card::words::Words;
use vellum_card::{
    CardDef, Comparison, CounterKind, Face, FaceIx, Filter, Node, Seat, Stat, StatValue, Subtype,
    Types, Zone,
};
use vellum_scenario::Permanent;

use super::super::is_permanent;
use super::{matches, printed};
use crate::derive::candidates::{Candidates, Question, Reading};
use crate::{CARDS, props};

/// What a permanent must be when the scenario starts.
#[derive(Clone, Copy)]
pub(super) struct Wanted {
    /// The filter it meets.
    pub meets: Option<Filter>,
    /// The filter it is known to miss.
    pub misses: Option<Filter>,
    /// Exactly the card types it has.
    pub types: Option<Types>,
    /// Who controls it.
    pub seat: Seat,
    /// Where it is.
    pub zone: Zone,
}

impl Wanted {
    pub fn accepts(&self, permanent: Permanent, face: &Face) -> bool {
        let applies = |filter: Filter| {
            matches(filter, self.seat, &|part| {
                printed(part, permanent, face, self.zone)
            })
        };
        self.types.is_none_or(|types| face.types == types)
            && self.meets.is_none_or(|f| applies(f) == Some(true))
            && self.misses.is_none_or(|f| applies(f) == Some(false))
    }

    /// What [`Wanted::accepts`] asks, of the cards of `pool`.
    fn question(&self, pool: &Candidates, tapped: bool) -> Question {
        let ask = |filter| ask(pool, filter, self.seat, self.zone, tapped);
        let mut parts = Vec::new();
        if let Some(types) = self.types {
            let others = ask(Filter::Types(Types(!types.0)));
            parts.push(Question::Not(Box::new(others)));
            parts.extend(
                (0..u16::BITS)
                    .map(|bit| Types(1 << bit))
                    .filter(|&one| types.contains(one))
                    .map(|one| ask(Filter::Types(one))),
            );
        }
        parts.extend(self.meets.map(ask));
        parts.extend(self.misses.map(|f| Question::Not(Box::new(ask(f)))));
        Question::All(parts)
    }
}

/// What [`matches`] answers with [`printed`], of the cards of `pool`.
pub(in crate::derive) fn ask(
    pool: &Candidates,
    filter: Filter,
    seat: Seat,
    zone: Zone,
    tapped: bool,
) -> Question {
    let alike = |part| {
        matches!(part, Filter::Whose(_) | Filter::Owned(_)).then(|| matches(part, seat, &|_| None))
    };
    let reading = Reading {
        zone,
        tapped,
        alike: &alike,
        unknown_is_no: false,
    };
    pool.ask(filter, reading)
}

/// The cards a position may start with on the battlefield, but the Auras, which need something
/// to enchant: those with the fewest abilities first, then the cheapest, then by name.
fn simplest_permanents() -> &'static Candidates {
    static SIMPLEST: std::sync::OnceLock<Candidates> = std::sync::OnceLock::new();
    SIMPLEST.get_or_init(|| {
        let mut cards: Vec<_> = crate::derive::partner_cards()
            .iter()
            .chain(CARDS.from_store())
            .copied()
            .filter(|card| starts_alone(card.face(FaceIx::FRONT)))
            .collect();
        cards.sort_by_key(|card| {
            let face = card.face(FaceIx::FRONT);
            (face.abilities.len(), face.cost.mana_value(), card.name)
        });
        Candidates::new(cards)
    })
}

/// Whether a permanent with this face can start on the battlefield attached to nothing.
fn starts_alone(face: &Face) -> bool {
    is_permanent(face) && !face.subtypes.read(&Words::NONE).contains(Subtype::Aura)
}

/// A minimum power that every match must meet, in a filter concerned with printed
/// characteristics and control. Adding counters can meet the minimum without changing those.
fn minimum_power(filter: Filter) -> Option<i8> {
    match filter {
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::AtLeast,
            value: StatValue::Number(power),
        } => Some(power),
        Filter::All(parts) => parts
            .iter()
            .try_fold(None, |minimum, &part| match part {
                Filter::Types(_) | Filter::Whose(_) | Filter::InZone(_) => Some(minimum),
                _ => Some(minimum.max(Some(minimum_power(part)?))),
            })
            .flatten(),
        _ => None,
    }
}

/// Start a creature prop with enough counters when the pool has no printed match.
fn raised_power(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    wanted: Wanted,
) -> Option<(Permanent, &'static Face)> {
    if wanted.zone != Zone::Battlefield || wanted.misses.is_some() {
        return None;
    }
    let minimum = minimum_power(wanted.meets?)?;
    props::ALL.iter().find_map(|prop| {
        let card = CARDS.get(prop.card)?;
        let face = card.face(FaceIx::FRONT);
        let power = face.power?;
        if !face.types.contains(Types::CREATURE)
            || power >= minimum
            || card.name == source.name
            || used(card.name)
        {
            return None;
        }
        let permanent =
            Permanent::new(card.name).counters(CounterKind::PlusOne, minimum.abs_diff(power));
        wanted.accepts(permanent, face).then_some((permanent, face))
    })
}

/// The plainest permanent that `matches` accepts, tapped if it must be and `can_tap` lets it,
/// and whose name neither is `source`'s nor `used` refuses. It reads every card when none fits,
/// so a search that [`Wanted`] can describe goes through [`pick_printed`].
pub(super) fn pick(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    matches: impl Fn(&(Permanent, &Face)) -> bool,
) -> Option<(Permanent, &'static Face)> {
    pick_among(source, used, can_tap, &matches, || {
        (simplest_permanents().cards().iter())
            .find_map(|card| eligible(source, used, can_tap, &matches, card, false))
    })
}

/// [`pick_printed`], or else a creature prop with the counters that give it the wanted power.
pub(super) fn pick_wanted(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    wanted: Wanted,
) -> Option<(Permanent, &'static Face)> {
    pick_printed(source, used, can_tap, wanted).or_else(|| raised_power(source, used, wanted))
}

/// [`pick`] for what `wanted` says, reading only the cards that meet it.
pub(super) fn pick_printed(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    wanted: Wanted,
) -> Option<(Permanent, &'static Face)> {
    let accepts = |&(permanent, face): &(Permanent, &Face)| wanted.accepts(permanent, face);
    let can_tap = can_tap
        && (wanted.meets.into_iter())
            .chain(wanted.misses)
            .any(reads_tapped);
    let ask = |tapped| wanted.question(simplest_permanents(), tapped);
    pick_asked(source, used, can_tap, &accepts, &ask)
}

/// [`pick`] for a near-miss permanent: matches `miss` while missing every filter in `others`
/// in `zone`.
pub(super) fn pick_near_miss(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    miss: Filter,
    others: &[Filter],
    seat: Seat,
    zone: Zone,
) -> Option<(Permanent, &'static Face)> {
    let accepts = |&(permanent, face): &(Permanent, &Face)| {
        matches(miss, seat, &|part| printed(part, permanent, face, zone)) == Some(true)
            && !others.iter().any(|&other| {
                matches(other, seat, &|part| printed(part, permanent, face, zone)) != Some(false)
            })
    };
    let can_tap = can_tap && (reads_tapped(miss) || others.iter().copied().any(reads_tapped));
    let question = |tapped| {
        let ask = |filter| ask(simplest_permanents(), filter, seat, zone, tapped);
        let missed = others.iter().map(|&f| Question::Not(Box::new(ask(f))));
        Question::All(std::iter::once(ask(miss)).chain(missed).collect())
    };
    pick_asked(source, used, can_tap, &accepts, &question)
}

/// Whether `filter` can tell a tapped permanent from an untapped one.
fn reads_tapped(filter: Filter) -> bool {
    let mut found = false;
    filter.walk(&mut |node| found |= matches!(node, Node::Filter(Filter::Tapped)));
    found
}

/// [`pick`] among the cards that answer "yes" to what `question` asks of them, tapped or not.
/// It asks exactly what `accepts` does.
fn pick_asked(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    accepts: &impl Fn(&(Permanent, &Face)) -> bool,
    question: &dyn Fn(bool) -> Question,
) -> Option<(Permanent, &'static Face)> {
    pick_among(source, used, can_tap, accepts, || {
        let asked = if can_tap {
            Question::AnyOf(vec![question(false), question(true)])
        } else {
            question(false)
        };
        simplest_permanents()
            .accepted(asked)
            .filter(|card| card.name != source.name && !used(card.name))
            .find_map(|card| as_permanent(card, false, can_tap, accepts))
    })
}

/// `card` as a permanent that `matches` accepts, unless it is `source` or `used` refuses it.
fn eligible(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    matches: &impl Fn(&(Permanent, &Face)) -> bool,
    card: &'static CardDef,
    token: bool,
) -> Option<(Permanent, &'static Face)> {
    // The names are compared last: a scan of every card meets few that match.
    as_permanent(card, token, can_tap, matches)
        .filter(|_| card.name != source.name && !used(card.name))
}

/// `card` as a permanent that `matches` accepts, tapped if it must be and `can_tap` lets it.
fn as_permanent(
    card: &'static CardDef,
    token: bool,
    can_tap: bool,
    matches: &impl Fn(&(Permanent, &Face)) -> bool,
) -> Option<(Permanent, &'static Face)> {
    let face = card.face(FaceIx::FRONT);
    let permanent = if token {
        Permanent::token(card.name)
    } else {
        Permanent::new(card.name)
    };
    [Some(permanent), can_tap.then_some(permanent.tapped())]
        .into_iter()
        .flatten()
        .find(|&permanent| matches(&(permanent, face)))
        .map(|permanent| (permanent, face))
}

/// The first permanent that `matches` accepts among the props, then what `simplest` finds in
/// [`simplest_permanents`], then the tokens `source` creates.
fn pick_among(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    matches: &impl Fn(&(Permanent, &Face)) -> bool,
    simplest: impl FnOnce() -> Option<(Permanent, &'static Face)>,
) -> Option<(Permanent, &'static Face)> {
    let eligible =
        |card: &'static CardDef, token: bool| eligible(source, used, can_tap, matches, card, token);
    let alone = |card: &&'static CardDef| starts_alone(card.face(FaceIx::FRONT));
    // A prop can stand for any characteristic its contract fixes. A printed-only
    // characteristic, such as a supertype, falls back to the definition below.
    // A trait that only appears on a token the card creates falls back to `source.tokens`.
    props::ALL
        .iter()
        .filter_map(|prop| CARDS.get(prop.card))
        .filter(alone)
        .find_map(|card| eligible(card, false))
        .or_else(simplest)
        .or_else(|| {
            source
                .tokens
                .iter()
                .copied()
                .filter(alone)
                .filter_map(|token| eligible(token, true))
                .min_by_key(|(permanent, face)| {
                    (face.abilities.len(), face.cost.mana_value(), permanent.card)
                })
        })
}
