//! Replacements of a player's next draw, or of each of their draws for a time, that a resolved spell or ability started, in the Effects
//! store: "the next time they would draw a card this turn, instead they exile the top card of
//! their library" (see [CR 614.1a]): "Effects that use the word 'instead' are replacement
//! effects." Each is one entry on the player. The draw it replaces uses it up, unless it replaces
//! each draw ("until end of turn, if target player would draw a card, instead ..."): that one ends
//! with its duration.
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! Implements: none. Stores, finds and ends the effects, which the rules apply to draws.

use vellum_card::{FaceAbility, FaceIx};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::relayout::{number, slot};
use crate::state::State;

use super::{Affects, Kinds, Payload};

/// A resolved [`vellum_card::Effect::ReplaceNextDraw`]: where its card says what happens instead
/// of the draw, and who made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NextDraw<L: Layout> {
    /// The permanent whose ability made it, or the spell, as it was then. It may have left since.
    pub by: Option<ObjectRef<L>>,
    /// The player who controlled that spell or ability, "you" in the instructions.
    pub you: Seat,
    /// The face of the source card with the instruction, and its ability, or none for the face's
    /// spell.
    pub face: FaceIx,
    pub ability: Option<FaceAbility>,
    /// The instruction's place among those of its kind in that ability
    /// ([`vellum_card::Ability::next_draw_part`]).
    pub part: u8,
    /// Whether it replaces each draw until its duration ends, and not only the next one.
    pub each_draw: bool,
    /// What the instructions read of that spell or ability.
    pub reads: Reads<L>,
}

/// What the instructions of a [`NextDraw`] read of the spell or ability that made it. Keeping one of
/// the two leaves the entry its size, and no card's instructions read both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reads<L: Layout> {
    /// Its target, which the instructions may name: "this enchantment deals 2 damage to any target
    /// instead." It is a player or one object, kept as [`Affects`] keeps them.
    Target(Affects<L>),
    /// The X announced for it, or 0: "instead look at the top X cards of your library".
    X(L::Count),
}

impl<L: Layout> NextDraw<L> {
    /// The target of that spell or ability, if it had one.
    pub fn target(&self) -> Option<Affects<L>> {
        match self.reads {
            Reads::Target(target) => Some(target),
            Reads::X(_) => None,
        }
    }

    /// The X announced for that spell or ability. With a target, 0.
    pub fn x(&self) -> L::Count {
        match self.reads {
            Reads::Target(_) => L::Count::default(),
            Reads::X(x) => x,
        }
    }
}

impl<L: Layout> NextDraw<L> {
    /// The same in the layout `M`.
    pub(super) fn relayout<M: Layout>(self) -> NextDraw<M> {
        NextDraw {
            by: self.by.map(|by| ObjectRef {
                slot: slot(by.slot),
                incarnation: by.incarnation,
            }),
            you: self.you,
            face: self.face,
            ability: self.ability,
            part: self.part,
            each_draw: self.each_draw,
            reads: match self.reads {
                Reads::X(x) => Reads::X(number(x)),
                Reads::Target(Affects::Player(player)) => Reads::Target(Affects::Player(player)),
                Reads::Target(Affects::Object {
                    slot: at,
                    incarnation,
                }) => Reads::Target(Affects::Object {
                    slot: slot(at),
                    incarnation,
                }),
                // Never a target: one spell or ability names one of the above.
                Reads::Target(Affects::Set(_) | Affects::Game) => Reads::X(M::Count::default()),
            },
        }
    }
}

/// A [`NextDraw`] in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NextDrawAt<L: Layout> {
    /// The card whose spell or ability started it.
    pub source: L::Card,
    /// When it began: what tells it from another of the same source, as entries before it end.
    pub timestamp: u16,
    pub instead: NextDraw<L>,
}

impl<L: Layout> State<L> {
    /// Whether some player's next draw is replaced. One AND.
    #[inline]
    pub fn has_next_draws(&self) -> bool {
        self.effects.kinds.0 & Kinds::NEXT_DRAW != 0
    }

    /// Whether a replacement of a draw that is still in force was made by `by`.
    pub(crate) fn next_draw_by(&self, by: ObjectRef<L>) -> bool {
        self.has_next_draws()
            && (self.effects.of(Kinds::NEXT_DRAW).iter())
                .any(|e| matches!(e.payload, Payload::NextDraw(next) if next.by == Some(by)))
    }

    /// The replacements of `player`'s next draw, those of each draw among them, in the order they began.
    pub fn next_draws(&self, player: Seat) -> impl Iterator<Item = NextDrawAt<L>> + '_ {
        (self.effects.of(Kinds::NEXT_DRAW).iter()).filter_map(move |e| {
            match (e.affected, e.payload) {
                (Affects::Player(whose), Payload::NextDraw(instead)) if whose == player => {
                    Some(NextDrawAt {
                        source: e.source,
                        timestamp: e.timestamp,
                        instead,
                    })
                }
                _ => None,
            }
        })
    }

    /// Ends the replacement `used` of `player`'s next draw, as it replaces one. Another like it
    /// stays in force.
    #[cold]
    #[inline(never)]
    pub fn use_up_next_draw(&mut self, player: Seat, used: &NextDrawAt<L>) {
        let done = (self.effects).end(|e| {
            !(e.timestamp == used.timestamp
                && e.affected == Affects::Player(player)
                && matches!(e.payload, Payload::NextDraw(_)))
        });
        self.settle_ended(done);
    }
}
