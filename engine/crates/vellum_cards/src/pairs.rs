//! Turn-three scenarios in which one card reads a characteristic of the other.
//! Index readers and faces separately. A draw scores the faces for just one reader,
//! so even a filter as broad as "creature" needs no list of card pairs.

use std::cell::RefCell;
use std::sync::LazyLock;

use vellum_card::definition::Shape;
use vellum_card::{
    AbilityKind, CardDef, Face, FaceIx, Filter, Governed, Modification, Protection, Seat, Subject,
    Subtype, TriggerEvent, Types, Words, Zone,
};
use vellum_engine::TurnStep;
use vellum_engine::rng::SplitMix64;
use vellum_scenario::{Action, P0, P1, Permanent, PlayerSetup, Scenario};

use crate::generate::{Pool, Script, TURN, leak, play, triggers_before_main};
use crate::{CARDS, derive, names};

static INDEX: LazyLock<Index> = LazyLock::new(Index::new);

/// Try exactly the requested seeds. A seed with no legal opening on the pair is absent.
pub fn scenarios(count: usize, seed: u64) -> Vec<Scenario> {
    (0..count)
        .filter_map(|i| INDEX.one(seed.wrapping_add(i as u64)))
        .collect()
}

#[derive(Clone, Copy)]
struct Card {
    def: &'static CardDef,
    ix: FaceIx,
}

impl Card {
    fn face(self) -> &'static Face {
        self.def.face(self.ix)
    }

    fn spell(self) -> bool {
        self.face().is_instant_or_sorcery()
            || (self.ix == FaceIx::BACK && self.def.shape.can_cast_back())
    }

    fn can_start(self) -> bool {
        !triggers_before_main(self.face())
            && !self
                .face()
                .subtypes
                .read(&Words::NONE)
                .contains(Subtype::Aura)
    }

    fn casts(self, action: Action) -> bool {
        matches!(action, Action::Cast { card, face, .. } if card == self.def.name && face == self.ix)
    }
}

#[derive(Clone, Copy)]
struct Reader {
    card: Card,
    filter: Filter,
    spell: bool,
    can_play: bool,
}

struct Index {
    readers: Pool<Reader>,
    partners: Pool<Card>,
}

impl Index {
    fn new() -> Self {
        let mut readers = Pool::default();
        let mut partners = Pool::default();
        for def in CARDS.cards() {
            if def.shape == Shape::Melded || def.front().types.contains(Types::DUNGEON) {
                continue;
            }
            let mut copy = 0;
            for (i, ix) in def.printed_face_ixs().enumerate() {
                let card = Card { def, ix };
                partners.insert(def.name, i as u64, card);
                if !card.spell() && !card.can_start() {
                    continue;
                }
                let can_play =
                    card.spell()
                        || card.face().abilities.iter().any(|a| {
                            matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana)
                        });
                for filter in filters(card.face()) {
                    let spell = reads_spell(card.face(), filter);
                    readers.insert(
                        def.name,
                        copy,
                        Reader {
                            card,
                            filter,
                            spell,
                            can_play,
                        },
                    );
                    copy += 1;
                }
            }
        }
        Self { readers, partners }
    }

    fn draw(&self, rng: &mut SplitMix64, miss: bool) -> Option<Pair> {
        // Some filters have no printed partner, such as an attacking creature.
        // Try at most three readers so a draw stays linear in the card count.
        // Once a pair is drawn, the seed stands or falls on its opening play.
        (0..3).find_map(|_| {
            let reader = self.readers.draw(rng);
            let side = if rng.below(2) == 0 { P0 } else { P1 };
            self.partners
                .choose(rng, |partner| reader.pair(partner, side, miss))
        })
    }

    fn one(&self, seed: u64) -> Option<Scenario> {
        let mut rng = SplitMix64::new(seed);
        let pair = self.draw(&mut rng, seed.is_multiple_of(4))?;
        play(
            rng,
            &pair.setup(seed),
            Script::Pair(&|actions| pair.first(actions)),
        )
    }
}

/// Walk a single face so that a reader's other face cannot supply the filter.
fn filters(face: &'static Face) -> Vec<Filter> {
    let single = CardDef {
        name: face.name,
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    };
    let mut filters = derive::whole_filters(&single);
    filters.retain(|&f| characteristic(f));
    // Protection::From already contributes its filter to the walk. Color words
    // in protection are a separate part of the vocabulary.
    let collected = RefCell::new(filters);
    let protection = |quality: Protection| {
        if let (Protection::ColorWords(words), _) = quality.sparing() {
            let filter = Filter::ColorWords(words);
            let mut filters = collected.borrow_mut();
            if !filters.contains(&filter) {
                filters.push(filter);
            }
        }
    };
    let modifications = |changes: &[Modification]| {
        for &change in changes {
            if let Modification::AddProtection(quality) = change {
                protection(quality);
            }
        }
    };
    for ability in face.abilities.iter().chain(face.grants) {
        if let Some(Governed::PlayerProtection(quality)) = ability.rule().map(|r| r.what) {
            protection(quality);
        }
        if let Some(layer) = ability.layer() {
            modifications(layer.modifications);
        }
        for effect in ability.data_effects() {
            effect.any(&|part| {
                modifications(part.modifications());
                false
            });
        }
    }
    collected.into_inner()
}

fn characteristic(filter: Filter) -> bool {
    match filter {
        Filter::All(parts) | Filter::AnyOf(parts) => parts.iter().copied().any(characteristic),
        Filter::Not(part) => characteristic(*part),
        Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::Historic
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Stat { .. }
        | Filter::Keywords(_)
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..) => true,
        _ => false,
    }
}

fn reads_spell(face: &Face, filter: Filter) -> bool {
    Subject::A(filter).names_spells()
        || face.abilities.iter().chain(face.grants).any(|ability| {
            derive::instructions(ability).any(|(_, targets)| {
                targets
                    .iter()
                    .any(|t| t.filter == filter && t.kind.spells())
            }) || ability.trigger().is_some_and(|t| {
                matches!(
                    t.event,
                    TriggerEvent::Casts
                        | TriggerEvent::CastsFrom(_)
                        | TriggerEvent::CastsOrCopies
                        | TriggerEvent::Copies
                ) && matches!(t.subject, Subject::A(f) | Subject::Another(f) if f == filter)
            }) || ability.rule().is_some_and(|rule| match rule.what {
                Governed::CastSpells(spells)
                | Governed::SpellCap { spells, .. }
                | Governed::SpellCosts { spells, .. }
                | Governed::AlternativeCost { spells, .. }
                | Governed::KeyedCost { spells, .. }
                | Governed::CastFreeOnceEachTurn { spells, .. }
                | Governed::LifeForManaValueOnce { spells, .. }
                | Governed::CollectEvidenceInstead { spells, .. }
                | Governed::GrantPayment { spells, .. }
                | Governed::GrantFirstCastAbility { spells, .. }
                | Governed::GrantFirstCastKeyword { spells, .. } => spells == filter,
                _ => false,
            })
        })
}

#[derive(Clone, Copy)]
struct Pair {
    reader: Reader,
    partner: Card,
    seat: Seat,
    hand: bool,
}

impl Reader {
    fn pair(self, partner: Card, side: Seat, miss: bool) -> Option<Pair> {
        if self.card.def.name == partner.def.name {
            return None;
        }
        let hand = self.spell || partner.spell();
        if hand && partner.face().types.contains(Types::LAND) {
            return None;
        }
        // With only a static or triggered reader, casting the partner is the only
        // way to start. A permanent already on the battlefield cannot do that.
        if !hand && (!self.can_play || !partner.can_start()) {
            return None;
        }
        let permanent = if hand {
            Permanent::new(partner.def.name)
        } else {
            derive::permanent(partner.def, partner.ix)
        };
        let zone = if hand { Zone::Stack } else { Zone::Battlefield };
        let printed = |part| match part {
            Filter::WithCounter(kind) => Some(
                permanent
                    .counters
                    .is_some_and(|c| kind.is_none_or(|k| c.kind == k)),
            ),
            Filter::CountersAtLeast(kind, n) => Some(
                permanent
                    .counters
                    .is_some_and(|c| c.kind == kind && c.count >= n),
            ),
            _ => derive::printed(part, permanent, partner.face(), zone),
        };
        let accepts = |&seat: &Seat| {
            let result = derive::matches(self.filter, seat, &printed);
            if miss {
                result == Some(false) && misses_one(self.filter, seat, &printed, true)
            } else {
                result == Some(true)
            }
        };
        let seat = if hand {
            accepts(&P0).then_some(P0)?
        } else {
            [side, if side == P0 { P1 } else { P0 }]
                .into_iter()
                .find(accepts)?
        };
        Some(Pair {
            reader: self,
            partner,
            seat,
            hand,
        })
    }
}

/// A near miss can be made to match by changing one characteristic test. All
/// other conjuncts must already hold, including constraints on the controller.
fn misses_one(
    filter: Filter,
    seat: Seat,
    printed: &impl Fn(Filter) -> Option<bool>,
    want: bool,
) -> bool {
    match filter {
        Filter::Not(part) => misses_one(*part, seat, printed, !want),
        Filter::All(parts) | Filter::AnyOf(parts) => {
            if matches!(filter, Filter::All(_)) == want {
                let mut failed = parts
                    .iter()
                    .filter(|&&f| derive::matches(f, seat, printed) != Some(want));
                failed
                    .next()
                    .is_some_and(|&f| failed.next().is_none() && misses_one(f, seat, printed, want))
            } else {
                parts.iter().any(|&f| misses_one(f, seat, printed, want))
            }
        }
        _ => characteristic(filter) && printed(filter) == Some(!want),
    }
}

impl Pair {
    fn first(self, actions: &[Action]) -> Option<Action> {
        actions.iter().copied().find(|&a| self.hand && self.partner.casts(a))
            .or_else(|| actions.iter().copied().find(|&a| {
                self.reader.card.casts(a) || matches!(a, Action::Activate { card, .. } if card == self.reader.card.def.name)
            }))
    }

    fn setup(self, seed: u64) -> Scenario {
        let mut setup = Scenario::new(String::leak(format!("Pair {seed}")))
            .seed(seed)
            .at(TURN, P0, TurnStep::PrecombatMain);
        let mut hand = Vec::new();
        let mut boards = [Vec::new(), Vec::new()];
        let reader = self.reader.card;
        let mut lands = derive::lands_for(reader.def, reader.ix, reader.spell());
        if self.hand {
            // Only one opening play needs paying for. Keep enough of each
            // land for either choice without duplicating the basic lands.
            let other = derive::lands_for(self.partner.def, self.partner.ix, true);
            for (i, &land) in other.iter().enumerate() {
                if lands.iter().filter(|&&l| l == land).count()
                    < other[..=i].iter().filter(|&&l| l == land).count()
                {
                    lands.push(land);
                }
            }
        }
        for (card, seat, held) in [
            (reader, P0, reader.spell()),
            (self.partner, self.seat, self.hand),
        ] {
            if held {
                hand.push(card.def.name);
            } else {
                boards[seat.index()].push(derive::permanent(card.def, card.ix));
            }
        }
        for (player, board) in setup.setup.players.iter_mut().zip(boards) {
            *player = PlayerSetup {
                permanents: leak(board),
                library: &[names::ISLAND; 8],
                ..PlayerSetup::NEW
            };
        }
        setup.setup.players[0].hand = leak(hand);
        setup.setup.players[0].battlefield = leak(lands);
        setup
    }
}

#[cfg(test)]
mod tests;
