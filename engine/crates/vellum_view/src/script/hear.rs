//! What the engine says of its events beyond the events: what each came from, and
//! which spell or ability on the stack that is. The engine tags every event it records with
//! its cause and names a stack entry by its place ([`StackIx`]); [`Names`] follows the stack
//! through the events and gives each entry the name scripts call it by, and a seat's screen is
//! handed, beside each view, what was said of that view's events ([`Heard`]). None of it is
//! serialized: a view carries its script, and the stage reads no tag.

use vellum_engine::card::Words;
use vellum_engine::event::{Cause as Tag, Event, StackIx, Tagged};
use vellum_engine::state::{ObjectRef, StackEntry};
use vellum_engine::{GameTable, Large, Layout, Relayout, Seat, SlotId as _};

use super::Subject;
use crate::protocol::ObjectId;
use crate::protocol::{ObjectView, Side, StackItem};

/// What an event came from, as the engine's tag says it
/// ([`vellum_engine::event::Cause`]), with the spell or ability it names by the name scripts
/// give it. A seat's screen hears its players by side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cause<P = Side> {
    /// The game itself: a turn-based or state-based action.
    #[default]
    Rules,
    /// A player's own action, and the spell or ability it casts, activates, puts on the
    /// stack or pays for.
    Player { player: P, entry: Option<Subject> },
    /// The effect of the resolving spell or ability `entry`: none when the stack was not
    /// followed as it arrived.
    Effect { entry: Option<Subject> },
    /// The effect of an ability of the object in `slot` that never was on the stack, and the
    /// spell or ability whose payment it was activated in: what its mana pays for.
    Object {
        slot: ObjectId,
        entry: Option<Subject>,
    },
}

impl<P> Cause<P> {
    /// The spell or ability on the stack the cause names.
    pub fn entry(self) -> Option<Subject> {
        match self {
            Cause::Rules => None,
            Cause::Player { entry, .. } | Cause::Effect { entry } | Cause::Object { entry, .. } => {
                entry
            }
        }
    }

    /// The cause with its player as `name` names them.
    pub fn of<Q>(self, name: impl FnOnce(P) -> Q) -> Cause<Q> {
        match self {
            Cause::Rules => Cause::Rules,
            Cause::Player { player, entry } => Cause::Player {
                player: name(player),
                entry,
            },
            Cause::Effect { entry } => Cause::Effect { entry },
            Cause::Object { slot, entry } => Cause::Object { slot, entry },
        }
    }
}

impl Cause {
    /// What a step it causes names as its cause.
    pub fn subject(self) -> Option<Subject> {
        match self {
            Cause::Rules => None,
            Cause::Player { player, .. } => Some(Subject::Player { player }),
            Cause::Effect { entry } => entry,
            Cause::Object { slot, .. } => Some(Subject::Object { slot }),
        }
    }
}

/// How a resolving ability can change its source's power and toughness. The seat's
/// view supplies the actual numbers after continuous effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceStats {
    Bonus(i8, i8),
    /// How many times over its power and its toughness count: 1 for one that stays as it is.
    Times(u8, u8),
    /// Whether the source becomes a creature or stops being one.
    Creature(bool),
}

/// An ability arriving on the stack or leaving it. A spell does both as its card moves.
#[derive(Clone, Debug, PartialEq)]
pub enum Move {
    /// As it stood then: before its targets are chosen.
    Arrival {
        id: u32,
        item: StackItem,
        cause: Cause,
        /// The ability is a payoff for exploiting a creature, even if its source left.
        after_sacrifice: bool,
    },
    Departure {
        id: u32,
        cause: Cause,
        /// A change to the stats of the same permanent.
        source_stats: Option<(ObjectId, SourceStats)>,
    },
}

/// What the engine said of one view's events, for the view's seat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    /// What each of the view's events came from, in their order.
    pub causes: Vec<Cause>,
    /// Whether each of the view's events happened as one event of the rules with the view's
    /// event before it, in their order: the engine's group ([`vellum_engine::event::Tag`]'s
    /// `together`). The first of a view begins a group of its own.
    pub together: Vec<bool>,
    /// The abilities that arrived on the stack and left it, in order, each with how many of
    /// the view's events came before it.
    pub moves: Vec<(usize, Move)>,
    /// The name of each entry of the view's stack, bottom first, and then of the spell or
    /// ability whose resolution asks the viewer, which their view's stack leaves out.
    pub stack: Vec<Subject>,
    /// The copies of spells put on the stack, in order, each with how many of the view's
    /// events came before its arrival there. A copy has no card, so once it has ceased to
    /// exist no view has a record of it: a copy that resolves before the view would have
    /// no record to go on the stack with.
    pub copies: Vec<(usize, Copied)>,
    /// The public face of each spell cast face down and how many visible events preceded
    /// its stack arrival. A counter can reveal the card in the same update.
    pub face_down_spells: Vec<(usize, ObjectView)>,
    /// The actual turn number for each step beginning, by its index in the view's events.
    pub step_turns: Vec<(usize, u16)>,
    /// The announced modes of each modal spell, by its cast event in the view.
    pub modes: Vec<(usize, String)>,
    /// Card faces revealed before a shuffle in the same step could rebind their slots (for
    /// example, a hand revealed for a free mulligan that immediately returns to the library).
    pub revealed: Vec<(ObjectId, String, Option<String>)>,
    /// Indices of reveals from a public look, which the revealing player sees too.
    pub public_looks: Vec<usize>,
    /// The cards thrown since the view before, all of them before any of the view's events.
    pub throws: Vec<crate::prompt::Thrown>,
}

/// A copy of a spell as it arrived on the stack
/// ([CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)): "To copy a spell,
/// activated ability, or triggered ability means to put a copy of it onto the stack".
#[derive(Clone, Debug, PartialEq)]
pub struct Copied {
    pub record: ObjectView,
    pub item: StackItem,
}

/// What [`Names`] says of one engine event: its cause with the entry named, and the entry
/// that arrives or leaves if the event is a stack's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    pub cause: Cause<Seat>,
    /// The entry a [`Event::StackArrival`] puts on the stack or a [`Event::StackDeparture`]
    /// takes off it.
    pub moved: Option<Subject>,
    /// How the departing ability would change its source if it resolves.
    pub(crate) source_stats: Option<(ObjectRef<Large>, SourceStats)>,
    /// It happened as one event of the rules with the engine event before it
    /// ([`vellum_engine::event::Tag`]'s `together`).
    pub together: bool,
    /// The text changes in force at stack arrival, ability announcement or modal cast
    /// ([`vellum_engine::event::Tag`]'s `words`).
    pub words: Words,
    /// The face and modes chosen for a cast, before resolution cleared them.
    pub modes: Option<(
        vellum_engine::LargeCardIx,
        vellum_card::FaceIx,
        vellum_card::ModePicks,
    )>,
}

/// The stack as the engine's events tell it, each entry by the name scripts give it: a
/// spell's is its card's slot, and an ability's a number from 1 that is never used again. A
/// game keeps one for both seats, so both seats' scripts call an ability the same.
#[derive(Clone, Debug, Default)]
pub struct Names {
    /// Bottom first: the entries that have arrived and not left
    /// ([`StackIx`]: a resolving one keeps its place until its departure).
    stack: Vec<Subject>,
    /// The number of the latest ability named.
    abilities: u32,
    /// Each special action the stack holds while its cost is paid, and who takes it.
    actions: Vec<(Subject, Seat)>,
    /// A departure names only a stack position. Keep the source and its change
    /// from arrival, even if a player gets priority between the two events.
    modifiers: Vec<(Subject, ObjectRef<Large>, SourceStats)>,
}

impl Names {
    fn name<L: Layout>(&mut self, entry: &StackEntry<L>) -> Subject {
        if let Some(spell) = entry.spell() {
            return Subject::Object {
                slot: ObjectId(spell.slot.num()),
            };
        }
        self.abilities += 1;
        Subject::Ability { id: self.abilities }
    }

    /// Drops the old stack at a restart while keeping ability numbers unique.
    pub fn forget_stack(&mut self) {
        self.stack.clear();
        self.actions.clear();
        self.modifiers.clear();
    }

    /// The entries by name, bottom first.
    pub fn stack(&self) -> &[Subject] {
        &self.stack
    }

    /// Follows the stack through `events`, and says of each what it came from.
    ///
    /// The engine keeps a special action (plot, foretell or suspend) on its stack while the
    /// cost is paid, and one that a spell lets a player pay for while it is carried out, but such an action doesn't use the stack
    /// ([CR 116.1](https://yawgatog.com/resources/magic-rules/#R1161)): "Special actions are
    /// actions a player may take when they have priority that don't use the stack." So neither
    /// its arrival nor its departure is said, and what it does is its player's own act.
    pub fn follow<L: Layout>(&mut self, t: &GameTable, events: &[Tagged<L>]) -> Vec<Said> {
        let mut said = Vec::with_capacity(events.len());
        for (i, tagged) in events.iter().enumerate() {
            let arrives = match &tagged.event {
                Event::StackArrival { entry } => {
                    let name = self.name(entry);
                    self.stack.push(name);
                    if entry.ability_in(t).is_some_and(|ability| {
                        ability.is_special_action()
                            || (ability.trigger()).is_some_and(vellum_card::Trigger::is_paid_action)
                    }) {
                        self.actions.push((name, entry.controller()));
                    }
                    if let Some((source, stats)) = source_stats(t, entry) {
                        self.modifiers.push((name, source, stats));
                    }
                    Some(name)
                }
                _ => None,
            };
            let entry = tagged.tag.cause.entry().and_then(|place| {
                self.at(place)
                    .or_else(|| about_to_arrive(&events[i..], place, self.stack.len()))
            });
            let leaves = match tagged.event {
                Event::StackDeparture { entry } if entry.index() < self.stack.len() => {
                    Some(self.stack.remove(entry.index()))
                }
                _ => None,
            };
            let cause = match tagged.tag.cause {
                Tag::Rules => Cause::Rules,
                Tag::Player { player, .. } => Cause::Player { player, entry },
                Tag::Effect { .. } => match self.taker(entry) {
                    Some(player) => Cause::Player { player, entry },
                    None => Cause::Effect { entry },
                },
                Tag::Object { source, .. } => Cause::Object {
                    slot: ObjectId(source.slot.num()),
                    entry,
                },
            };
            let moved = arrives.or(leaves);
            let action = self.taker(moved).is_some();
            if action && leaves.is_some() {
                self.actions.retain(|&(action, _)| Some(action) != leaves);
            }
            let source_stats = leaves.and_then(|left| {
                let at = self.modifiers.iter().position(|m| m.0 == left)?;
                let (_, source, stats) = self.modifiers.swap_remove(at);
                Some((source, stats))
            });
            said.push(Said {
                source_stats,
                cause,
                moved: moved.filter(|_| !action),
                together: tagged.tag.together,
                words: tagged.tag.words,
                modes: tagged.tag.modes,
            });
        }
        said
    }

    /// Who takes the special action `entry`, if it is one.
    fn taker(&self, entry: Option<Subject>) -> Option<Seat> {
        let found = |&&(action, _): &&(Subject, Seat)| Some(action) == entry;
        self.actions.iter().find(found).map(|&(_, player)| player)
    }

    fn at(&self, place: StackIx) -> Option<Subject> {
        self.stack.get(place.index()).copied()
    }

    /// Makes the names those of `stack`, the engine's entries bottom first with a resolving
    /// one in its place: the entries followed keep their names, and whatever the events did
    /// not tell (a game loaded or taken back, a cast cancelled) is named anew or forgotten.
    pub fn agree<'a, L: Layout>(&mut self, stack: impl IntoIterator<Item = &'a StackEntry<L>>) {
        let mut kept = 0;
        for entry in stack {
            let spell = entry.spell().map(|s| Subject::Object {
                slot: ObjectId(s.slot.num()),
            });
            let same = match (self.stack.get(kept), spell) {
                (Some(&name), Some(spell)) => name == spell,
                (Some(Subject::Ability { .. }), None) => true,
                _ => false,
            };
            if !same {
                self.stack.truncate(kept);
                let name = self.name(entry);
                self.stack.push(name);
            }
            kept += 1;
        }
        self.stack.truncate(kept);
        let stack = &self.stack;
        self.actions.retain(|(action, _)| stack.contains(action));
        self.modifiers.retain(|m| stack.contains(&m.0));
    }
}

/// The script shows a change with the ability only if the view confirms it.
/// Prowess ([CR 702.108a]) says "this creature gets +1/+1 until end of turn."
/// A type change ([CR 613.1d]: "Type-changing effects are applied") can give a
/// permanent stats where it had none, or take them away.
///
/// [CR 702.108a]: https://yawgatog.com/resources/magic-rules/#R702108a
/// [CR 613.1d]: https://yawgatog.com/resources/magic-rules/#R6131d
fn source_stats<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<(ObjectRef<Large>, SourceStats)> {
    use vellum_card::{Behavior, Duration, Effect, Modification, Objects, Types};

    let source = entry.source()?;
    let Behavior::Data(Effect::Modify {
        objects: Objects::This,
        modifications,
        duration,
    }) = entry.ability_in(t)?.body()
    else {
        return None;
    };
    let stats = match (modifications, duration) {
        ([Modification::ModifyPt(power, toughness)], Duration::EndOfTurn) => {
            SourceStats::Bonus(*power, *toughness)
        }
        (
            &[
                Modification::MultiplyPt {
                    factor,
                    power,
                    toughness,
                },
            ],
            Duration::EndOfTurn,
        ) => {
            let times = |multiplied| if multiplied { *factor } else { 1 };
            SourceStats::Times(times(*power), times(*toughness))
        }
        _ => modifications.iter().rev().find_map(|change| match change {
            Modification::SetTypes(types) => {
                Some(SourceStats::Creature(types.contains(Types::CREATURE)))
            }
            Modification::AddTypes(types) if types.contains(Types::CREATURE) => {
                Some(SourceStats::Creature(true))
            }
            Modification::RemoveTypes(types) if types.contains(Types::CREATURE) => {
                Some(SourceStats::Creature(false))
            }
            _ => None,
        })?,
    };
    Some((source.relayout(), stats))
}

/// The spell whose card the first of `events` moves to the stack, to the place `place` just
/// above its top: the one cause that names an entry ahead of its arrival
/// ([CR 601.2a](https://yawgatog.com/resources/magic-rules/#R6012a): "a player first moves
/// that card (or that copy of a card) from where it is to the stack. It becomes the topmost
/// object on the stack.").
fn about_to_arrive<L: Layout>(events: &[Tagged<L>], place: StackIx, top: usize) -> Option<Subject> {
    if place.index() != top {
        return None;
    }
    events[1..].iter().find_map(|later| match &later.event {
        Event::StackArrival { entry } => Some(entry.spell().map(|s| Subject::Object {
            slot: ObjectId(s.slot.num()),
        })),
        _ => None,
    })?
}

#[cfg(test)]
mod tests {
    use vellum_card::{Ability, CardDef, Cost, Face};
    use vellum_engine::card::{FaceAbility, FaceIx};
    use vellum_engine::state::{AbilityRef, StackItem};
    use vellum_engine::{CardTable, Format};

    use super::*;

    fn ability() -> StackEntry {
        StackEntry::new(StackItem::Activated {
            of: AbilityRef {
                source: None,
                card: vellum_engine::CardIx::default(),
                face: FaceIx::default(),
                ability: FaceAbility::own(0),
                controller: Seat::default().into(),
            },
            modes: vellum_card::ModePicks::default(),
            paid: None,
        })
    }

    fn tagged(event: Event, cause: Tag) -> Tagged {
        let together = false;
        let words = Words::NONE;
        let tag = vellum_engine::event::Tag {
            cause,
            together,
            words,
            modes: None,
        };
        Tagged { event, tag }
    }

    const A1: Subject = Subject::Ability { id: 1 };
    const A2: Subject = Subject::Ability { id: 2 };
    const A3: Subject = Subject::Ability { id: 3 };

    /// A cause's place is read in the stack as it stands at its event: the entries above one
    /// that leaves fall by a place, and the one resolving is named until it has left.
    #[test]
    fn a_place_names_the_entry_there_as_its_event_happens() {
        static CARD: CardDef = vellum_card::definition::card(
            "Test Source",
            &[Face {
                abilities: &[Ability::activated(Cost::NONE)],
                ..Face::EMPTY
            }],
        );
        static CARDS: CardTable = CardTable::new(&[&CARD]);
        let deck: &[(u8, &str)] = &[(10, CARD.name)];
        let table = GameTable::new(Format::constructed(), &CARDS, [deck, deck]).unwrap();
        let mut names = Names::default();
        let arrives = |cause| {
            let entry = ability();
            tagged(Event::StackArrival { entry }, cause)
        };
        let effect = |place| Tag::Effect {
            entry: StackIx(place),
        };
        let leaves = |place, cause| {
            let entry = StackIx(place);
            tagged(Event::StackDeparture { entry }, cause)
        };
        let said = names.follow(
            &table,
            &[
                arrives(Tag::Rules),
                arrives(Tag::Rules),
                // The lower one leaves from under the upper, which takes its place.
                leaves(0, effect(1)),
                leaves(0, effect(0)),
            ],
        );
        let told: Vec<_> = said.iter().map(|s| (s.cause.entry(), s.moved)).collect();
        assert_eq!(
            told,
            [
                (None, Some(A1)),
                (None, Some(A2)),
                (Some(A2), Some(A1)),
                (Some(A2), Some(A2)),
            ]
        );
        assert!(names.stack().is_empty());
    }

    /// What the events did not tell is taken from the engine's stack: an entry gone with no
    /// departure is forgotten, and one there with no arrival gets a number never used before.
    #[test]
    fn names_agree_with_a_stack_the_events_did_not_tell() {
        let mut names = Names::default();
        let stack = [ability(), ability()];
        names.agree(&stack);
        assert_eq!(names.stack(), [A1, A2]);
        // The same stack again changes nothing; a cast taken back leaves the first alone.
        names.agree(&stack);
        names.agree(&stack[..1]);
        assert_eq!(names.stack(), [A1]);
        names.agree(&stack);
        assert_eq!(names.stack(), [A1, A3]);
    }
}
