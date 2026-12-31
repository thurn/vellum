//! The rollout policy's answers to a catalog question ([`DecisionKind::ChooseObject`] with
//! [`Opt::Number`] options, one per value): the words of a text-changing effect, a card name,
//! a card name of a kind, a planeswalker type, the card type whose permanents a resolving spell
//! destroys, and the card type that the player untaps in their untap step. Each other catalog question (a color, a creature type, a basic land type, another card type)
//! takes its first value. A player a permanent or a resolution chooses
//! ([`Purpose::ChoosePlayer`]) is the first opponent in turn order, never the chooser, whom
//! option 0 would often be (Stuffy Doll dealing damage to its own controller). Of several
//! opponents, one who controls something the question is about comes first, as the one whose
//! permanents a card is to be thrown at does ([`most_valuable`]).
//!
//! [`DecisionKind::ChooseObject`]: vellum_engine::DecisionKind::ChooseObject

use std::cmp::Reverse;

use crate::bounded::Quantity as _;

use vellum_engine::card::{
    ChosenKind, Effect, FaceIx, Filter, Objects, Purpose, Quantities, Subtypes, TextWord,
};
use vellum_engine::chosen::{ANOTHER, CARD_TYPES, ChosenValue};
use vellum_engine::{
    Candidates, Decision, Layout, Opt, PlayerSet, Seat, SlotId, TurnStep, Zone, ZoneKey,
};

use super::policy::Policy;
use super::{Candidate, LIBRARY_LOW};

/// What a catalog decision's options are scored by, worked out once for the decision.
pub(super) enum Catalog {
    /// The word to replace: a basic land type the object's text names
    /// ([`named_subtypes`]).
    ReplaceWord(Subtypes),
    /// The new word: on the player's own objects, the word whose permanents both players
    /// control most, so that a condition such as "unless defending player controls an Island"
    /// or "when you control no Islands" holds; on the opponent's, the word with the fewest
    /// permanents, so that such a condition fails. The counts are [`presence`]'s.
    NewWord {
        ours: bool,
        present: [[i32; 2]; TextWord::COUNT as usize],
    },
    /// The creature type a text change replaces or the one it puts there
    /// ([`replaced_creature_type`], [`new_creature_type`]), by its number.
    CreatureType(u16),
    /// The card name ([`card_name`]), by its number.
    CardName(u16),
    /// The planeswalker type ([`planeswalker_type`]), by its number.
    PlaneswalkerType(u16),
    /// A card type, each with its score: how many more of its permanents the opponents control than
    /// the chooser where a resolving spell destroys them ([`destroyed_types`]), and how many of the
    /// chooser's own permanents of it are tapped where they untap those ([`untapping_types`]).
    ByType([i32; CARD_TYPES.len()]),
    /// A player to choose: one of these, the chooser's opponents, whom every seat can see.
    Opponent(PlayerSet),
}

impl Catalog {
    /// What decision `d` is scored by, or `None` when it is not one of the questions this
    /// module answers.
    pub(super) fn of<L: Layout>(p: &Policy<'_, L>, d: &Decision<L>) -> Option<Catalog> {
        Some(match d.prompt.purpose {
            Purpose::ReplaceWord => Catalog::ReplaceWord(named_subtypes(p, d)),
            Purpose::NewWord => Catalog::NewWord {
                ours: (L::Slot::all())
                    .filter(|&slot| d.about.contains(slot))
                    .all(|slot| p.ours(slot)),
                present: presence(p),
            },
            Purpose::ReplaceCreatureType => {
                Catalog::CreatureType(on_page(d, replaced_creature_type(p, d).into()))
            }
            Purpose::NewCreatureType => Catalog::CreatureType(new_creature_type(p, d).into()),
            Purpose::CardName => Catalog::CardName(on_page(d, card_name(p))),
            Purpose::CardNameOfKind => Catalog::CardName(hand_name(p, d)),
            Purpose::PlaneswalkerType => Catalog::PlaneswalkerType(planeswalker_type(p).into()),
            Purpose::CardType => {
                Catalog::ByType(destroyed_types(p).or_else(|| untapping_types(p))?)
            }
            // Whose life total a player gets: the most for the decider or a teammate and the
            // least for an opponent.
            Purpose::ChoosePlayer if d.prompt.count > 0 => {
                Catalog::Opponent(life_total(p, d).map_or(PlayerSet::NOBODY, PlayerSet::only))
            }
            Purpose::ChoosePlayer => {
                let opponents = p.enemies();
                let several = opponents.sole().is_none() && !d.about.is_empty();
                let one = several.then(|| most_valuable(p, d, opponents)).flatten();
                Catalog::Opponent(one.map_or(opponents, PlayerSet::only))
            }
            _ => return None,
        })
    }

    /// The score of option `c`.
    pub(super) fn score<L: Layout>(&self, c: Candidate<L>) -> Option<i32> {
        if let Catalog::Opponent(opponents) = *self {
            let Some(Opt::Player(seat)) = c.option() else {
                return None;
            };
            return Some(i32::from(opponents.contains(seat)));
        }
        let Some(Opt::Number(n)) = c.option() else {
            return None;
        };
        let n = vellum_engine::UnsignedNumber::to_u16_saturating(n);
        Some(match *self {
            Catalog::ReplaceWord(named) => match TextWord::of_number(u8::try_from(n).ok()?)? {
                TextWord::LandType(subtype) => i32::from(named.contains(subtype)),
                TextWord::Color(_) => 0,
            },
            Catalog::NewWord { ours, present } => {
                let [mine, theirs] = *present.get(usize::from(n))?;
                if ours {
                    100i32
                        .saturating_mul(mine.min(theirs))
                        .saturating_add(mine)
                        .saturating_add(theirs)
                } else {
                    -mine.saturating_add(theirs)
                }
            }
            Catalog::CardName(best)
            | Catalog::PlaneswalkerType(best)
            | Catalog::CreatureType(best) => i32::from(n == best),
            Catalog::ByType(score) => *score.get(usize::from(n))?,
            Catalog::Opponent(_) => return None,
        })
    }
}

/// The one of `opponents` who controls the most valuable of the objects `d` is about, if any
/// of them controls one.
#[cold]
#[inline(never)]
fn most_valuable<L: Layout>(
    p: &Policy<'_, L>,
    d: &Decision<L>,
    opponents: PlayerSet,
) -> Option<Seat> {
    let theirs = |slot| opponents.contains(p.obs.controller(slot));
    let listed = d.about.filter(theirs);
    // Of equals, the first.
    let (_, Reverse(slot)) = listed.max(|slot| (p.value(slot), Reverse(slot)))?;
    Some(p.obs.controller(slot))
}

/// Of the players whose life totals are offered, the one with the most life where the decider
/// or a teammate gets it, and with the least where an opponent does.
#[cold]
#[inline(never)]
fn life_total<L: Layout>(p: &Policy<'_, L>, d: &Decision<L>) -> Option<Seat> {
    let to = usize::from(d.prompt.count - 1);
    let ours = p.friends.any(|friend| friend.index() == to);
    let offered =
        (0..d.len()).filter_map(
            |i| match d.candidates.option(vellum_engine::Choice::at(i))? {
                Opt::Player(seat) => Some(seat),
                _ => None,
            },
        );
    let life = |seat: &Seat| p.obs.player(*seat).life().quantity();
    if ours {
        offered.max_by_key(life)
    } else {
        offered.min_by_key(life)
    }
}

/// How many permanents `holder` controls have the subtype numbered `n`, each token of a stack
/// counted.
fn controlled_of_subtype<L: Layout>(p: &Policy<'_, L>, holder: Seat, n: u8) -> u64 {
    (p.obs.battlefield().iter())
        .filter(|&&slot| {
            p.obs.controller(slot) == holder && p.obs.derived(slot).subtypes.has_numbered(n)
        })
        .map(|&slot| p.obs.shown().multiplicity(slot))
        .fold(0, u64::saturating_add)
}

/// The number of the planeswalker type to choose: the one that most planeswalkers the player
/// controls have, and among equals the one that most cards of the player's deck list have. With
/// neither, no type the game names is worth choosing ([`ANOTHER`]).
#[cold]
#[inline(never)]
fn planeswalker_type<L: Layout>(p: &Policy<'_, L>) -> u8 {
    let mut best = ((0, 0), ANOTHER);
    for (n, _) in p.t.subtypes().planeswalker_types() {
        let controlled = controlled_of_subtype(p, p.me, n);
        let in_deck = (p.t.deck::<L::Card>(p.me))
            .filter(|&card| p.t.face_subtypes(card, FaceIx::FRONT).has_numbered(n))
            .count();
        if (controlled, in_deck) > best.0 {
            best = ((controlled, in_deck), n);
        }
    }
    best.1
}

/// The number of the creature type to replace: the first that the text of an object `d` is about
/// names. With none, no change is worth making ([`ANOTHER`]).
#[cold]
#[inline(never)]
fn replaced_creature_type<L: Layout>(p: &Policy<'_, L>, d: &Decision<L>) -> u8 {
    let named = named_subtypes(p, d);
    (p.t.subtypes().creature_types())
        .find_map(|(n, subtype)| named.contains(subtype).then_some(n))
        .unwrap_or(ANOTHER)
}

/// The number of the creature type to put in a text: for an object of the
/// player's team, the one that most permanents its controller has have, so that they count
/// together. For an opponent's, one that no card
/// of the game names, so that they don't ([`ANOTHER`]).
#[cold]
#[inline(never)]
fn new_creature_type<L: Layout>(p: &Policy<'_, L>, d: &Decision<L>) -> u8 {
    let mut holder = p.me;
    for slot in L::Slot::all().filter(|&slot| d.about.contains(slot)) {
        if !p.ours(slot) {
            return ANOTHER;
        }
        holder = p.obs.controller(slot);
    }
    let offered = |n: u8| {
        (d.candidates.options()).any(|option| {
            matches!(option, Opt::Number(m) if vellum_engine::UnsignedNumber::to_u8_saturating(m) == n)
        })
    };
    let mut best = (0, ANOTHER);
    for (n, _) in p.t.subtypes().creature_types().filter(|&(n, _)| offered(n)) {
        let controlled = controlled_of_subtype(p, holder, n);
        if controlled > best.0 {
            best = (controlled, n);
        }
    }
    best.1
}

/// The subtypes the text of an object `d` is about names: those it has and those a
/// rule of it asks about ([`vellum_engine::card::CardDef::subtypes`]), as "unless defending
/// player controls an Island" names Island.
fn named_subtypes<L: Layout>(p: &Policy<'_, L>, d: &Decision<L>) -> Subtypes {
    let mut named = Subtypes::default();
    for slot in L::Slot::all().filter(|&slot| d.about.contains(slot)) {
        if let Some(card) = p.obs.card(slot) {
            p.t.def(card).subtypes(&mut |s| named = named.union(s));
        }
    }
    named
}

/// For each of the ten text words ([`TextWord::of_number`]), how many permanents of that color
/// or basic land type the player's team controls, then how many the opponents do.
fn presence<L: Layout>(p: &Policy<'_, L>) -> [[i32; 2]; TextWord::COUNT as usize] {
    let mut counts = [[0i32; 2]; TextWord::COUNT as usize];
    for &slot in p.obs.battlefield() {
        let derived = p.obs.derived(slot);
        let side = usize::from(!p.ours(slot));
        let mult = i32::try_from(p.obs.shown().multiplicity(slot)).unwrap_or(i32::MAX);
        for (n, count) in (0..TextWord::COUNT).zip(&mut counts) {
            let has = match TextWord::of_number(n) {
                Some(TextWord::Color(color)) => derived.colors.intersects(color),
                Some(TextWord::LandType(subtype)) => {
                    derived.subtypes.contains(p.t.subtypes(), subtype)
                }
                None => false,
            };
            if has {
                count[side] = count[side].saturating_add(mult);
            }
        }
    }
    counts
}

/// The scores of [`Catalog::ByType`], or `None` unless what is resolving destroys all
/// permanents of the chosen card type.
#[cold]
#[inline(never)]
fn destroyed_types<L: Layout>(p: &Policy<'_, L>) -> Option<[i32; CARD_TYPES.len()]> {
    let destroys = |effect: &Effect| {
        matches!(
            effect,
            Effect::Destroy {
                objects: Objects::All {
                    filter: Filter::Chosen(ChosenKind::CardType),
                    ..
                },
                ..
            }
        )
    };
    let ability = p.obs.resolving_ability(p.t)?;
    if !ability.data_effects().any(|effect| effect.any(&destroys)) {
        return None;
    }
    let mut swing = [0i32; CARD_TYPES.len()];
    for &slot in p.obs.battlefield() {
        let types = p.obs.derived(slot).types;
        let mult = i32::try_from(p.obs.shown().multiplicity(slot)).unwrap_or(i32::MAX);
        let mult = if p.ours(slot) { -mult } else { mult };
        for (&(card_type, _), score) in CARD_TYPES.iter().zip(&mut swing) {
            if types.intersects(card_type) {
                *score = score.saturating_add(mult);
            }
        }
    }
    Some(swing)
}

/// How many tapped permanents of each card type the player controls, if the question is asked in
/// their untap step, where only permanents of the type they choose untap: the more of a type are
/// tapped, the more choosing it untaps.
#[cold]
#[inline(never)]
fn untapping_types<L: Layout>(p: &Policy<'_, L>) -> Option<[i32; CARD_TYPES.len()]> {
    let s = p.obs.shown();
    if s.turn().step() != TurnStep::Untap || !s.stack().is_empty() {
        return None;
    }
    let mut tapped = [0i32; CARD_TYPES.len()];
    for &slot in p.obs.battlefield() {
        if p.obs.controller(slot) != p.me || !s.object(slot).is_tapped() {
            continue;
        }
        let types = p.obs.derived(slot).types;
        let many = i32::try_from(s.multiplicity(slot)).unwrap_or(i32::MAX);
        for (&(card_type, _), score) in CARD_TYPES.iter().zip(&mut tapped) {
            if types.intersects(card_type) {
                *score = score.saturating_add(many);
            }
        }
    }
    Some(tapped)
}

/// The number of the card name to choose: the card on top of a library when the player knows
/// it, the library of the opponent who threatens most first ([`Policy::leader`]), else the
/// card the library's deck list has most copies of that the player has not seen leave it. A name no card of the game has ([`ANOTHER`]) is never
/// the answer while one does.
fn card_name<L: Layout>(p: &Policy<'_, L>) -> u16 {
    let obs = p.obs;
    let owners = obs.zone_owners(Zone::Library);
    let opponent = p.leader();
    let owner = if owners.contains(opponent) {
        opponent
    } else {
        owners.sole().unwrap_or(p.me)
    };
    let number = |card: L::Card| ChosenValue::<L>::Name(Some(p.t.name_index(card))).number();
    for seat in [owner, p.me] {
        if let Some(&top) = obs.library(seat).last()
            && obs.knows(top)
            && let Some(card) = obs.card(top)
        {
            return number(card);
        }
    }
    // A card seen outside the library came from the deck list counted: in a shared-deck game
    // every card did, otherwise the cards the library's owner owns. A deck has few distinct
    // cards, so each is counted by a pass over the deck and the slots, with nothing allocated.
    let seen = |card: L::Card| {
        L::Slot::all()
            .filter(|&slot| {
                let o = obs.object(slot);
                // A token is no card of a deck, however many share its slot.
                !o.is_token()
                    && o.zone() != Zone::Library
                    && (obs.shares_zones() || o.owner() == Some(owner))
                    && obs.card(slot) == Some(card)
            })
            .count()
    };
    let deck = || p.t.deck::<L::Card>(owner);
    let mut best = (0, ANOTHER.into());
    for (i, card) in deck().enumerate() {
        // Each distinct card once, at its first copy.
        if deck().take(i).any(|c| c == card) {
            continue;
        }
        let left = deck()
            .filter(|&c| c == card)
            .count()
            .saturating_sub(seen(card));
        if left > best.0 {
            best = (left, number(card));
        }
    }
    best.1
}

/// When the leading opponent is close to winning with an empty library, name
/// their payoff if it could be in hand. Otherwise prefer a known card on this
/// page, then a known card on a later page, then the first option.
#[cold]
#[inline(never)]
fn hand_name<L: Layout>(p: &Policy<'_, L>, d: &Decision<L>) -> u16 {
    let offered = || {
        d.candidates.options().filter_map(|opt| match opt {
            Opt::Number(n) => Some(vellum_engine::UnsignedNumber::to_u16_saturating(n)),
            _ => None,
        })
    };
    let first = offered().next().unwrap_or(ANOTHER.into());
    let opponent = p.leader();
    let hand = p.obs.zone(ZoneKey::Of(opponent, Zone::Hand));
    // The deck list and library size are public. A single name can take
    // every copy before the opponent untaps. Only guess if there is a card
    // we have not seen or we know the payoff is in hand.
    if p.rules.goals
        && p.t.win_goal(opponent).contains(Quantities::OWN_LIBRARY)
        && p.obs.library(opponent).len() <= LIBRARY_LOW
    {
        let deck = || p.t.deck::<L::Card>(opponent);
        for card in deck().filter(|&card| p.values.get(card).library_win_on_entry) {
            let name = ChosenValue::<L>::Name(Some(p.t.name_index(card))).number();
            if !offered().any(|n| n == name) && !offers_later(d, name) {
                continue;
            }
            if !L::Slot::all().any(|slot| {
                hand.contains(slot) && p.obs.card(slot).is_none_or(|known| known == card)
            }) {
                continue;
            }
            let elsewhere = L::Slot::all()
                .filter(|&slot| {
                    !hand.contains(slot)
                        && p.obs.card(slot) == Some(card)
                        && !p.obs.object(slot).is_token()
                        && p.obs.object(slot).owner() == Some(opponent)
                })
                .count();
            if elsewhere < deck().filter(|&c| c == card).count() {
                return on_page(d, name);
            }
        }
    }
    let known = L::Slot::all()
        .filter(|&slot| hand.contains(slot) && p.obs.knows(slot))
        .filter_map(|slot| p.obs.card(slot))
        .map(|card| ChosenValue::<L>::Name(Some(p.t.name_index(card))).number());
    let mut later = false;
    for name in known {
        if name != u16::from(ANOTHER) && offered().any(|n| n == name) {
            return name;
        }
        later |= offers_later(d, name);
    }
    if later { ANOTHER.into() } else { first }
}

/// The preferred name or the option that opens the next page toward it.
fn on_page<L: Layout>(d: &Decision<L>, name: u16) -> u16 {
    if offers_later(d, name) {
        ANOTHER.into()
    } else {
        name
    }
}

fn offers_later<L: Layout>(d: &Decision<L>, name: u16) -> bool {
    matches!(&d.candidates, Candidates::Catalog(page) if page.offers_later(name))
}
