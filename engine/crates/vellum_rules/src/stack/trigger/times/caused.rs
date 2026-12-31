//! What made an ability trigger ([`Caused`]), which an effect that has it trigger an additional
//! time, or that keeps it from triggering, may ask.
//!
//! Implements: none. The trigger module declares the rules of occurrences and additional times.

use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Trigger, TriggerEvent};
use crate::continuous::layers::entering::entered;
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Entry, MatchedEvent, Recipient};
use crate::state::{LastKnown, ObjectRef, RuleKind, State, Zone};
use crate::table::GameTable;
use vellum_card::{Filter, Governed, TriggerCause, Types};

/// What made an ability trigger, as far as an effect that has it trigger again may ask
/// ([`TriggerCause`]).
#[derive(Clone, Copy, Debug)]
pub(in super::super) enum Caused<L: Layout> {
    /// None of the others.
    Otherwise,
    /// These permanents entered the battlefield at once: one, or for "one or more" all that the
    /// ability is about.
    Entering(Bitboard<L::Slot>),
    /// These permanents, still on the battlefield, are about to leave it at once: one, or for "one
    /// or more" all that the ability is about. Those in `dying` go to a graveyard.
    Leaving {
        dying: Bitboard<L::Slot>,
        away: Bitboard<L::Slot>,
    },
    /// These objects went from the battlefield to a graveyard at once, where they are now.
    Died(Bitboard<L::Slot>),
    /// This player declared creatures they control as attackers (see CR 508.1a).
    Attacking(Seat),
    /// This player gained life.
    GainedLife(Seat),
    /// A player drew a card, or several one after another.
    Drew,
    /// The player `by` cast this spell, or put it on the stack as a copy of one.
    Spell { spell: L::Slot, by: Seat },
    /// A player moved their venture marker into a room of their dungeon (see CR 309.4c).
    Room,
    /// Damage was dealt: the sources in `hitting` dealt combat damage to a player (see CR 510.2),
    /// and the permanents in `dealt` were dealt damage by any source.
    Damage {
        hitting: Bitboard<L::Slot>,
        dealt: Bitboard<L::Slot>,
    },
    /// A face-down permanent turned face up (see CR 708.8).
    TurnedUp,
    /// These cards, still in a graveyard, are about to enter the battlefield at once, showing
    /// `face` and under the control of `under`, or of their owners. One effect puts them all
    /// there, so they share both.
    Arriving {
        cards: Bitboard<L::Slot>,
        face: FaceIx,
        under: Option<Seat>,
    },
}

impl<L: Layout> Caused<L> {
    /// What caused `trigger` to trigger on `e`. A land played enters too, but "whenever a player
    /// plays a land" is caused by the playing.
    #[inline]
    pub(in super::super) fn by(s: &State<L>, trigger: &Trigger, e: &MatchedEvent<L>) -> Self {
        if let MatchedEvent::Enters { object, .. } = *e
            && trigger.event != TriggerEvent::PlaysLand
            && s.is_current(object)
        {
            Caused::Entering(Bitboard::single(object.slot))
        } else if let MatchedEvent::LeavesGraveyard {
            object,
            to: Zone::Battlefield,
            face,
            under,
            ..
        } = *e
        {
            Caused::Otherwise.arriving(object.slot, face, under)
        } else if let MatchedEvent::PutIntoGraveyard { object, from, .. } = *e {
            Caused::arrived(object.slot, from)
        } else if let MatchedEvent::Attack { player, .. } = *e {
            // Only a declaration is this event (see CR 508.4), and only creatures are declared.
            Caused::Attacking(player)
        } else if let MatchedEvent::LifeGained { player, .. } = *e {
            Caused::GainedLife(player)
        } else if let MatchedEvent::Draw { .. } = *e {
            Caused::Drew
        } else if let MatchedEvent::Cast {
            spell, controller, ..
        }
        | MatchedEvent::Copied {
            spell, controller, ..
        } = *e
        {
            Caused::spell(s, spell, controller)
        } else if let MatchedEvent::PutOntoStack {
            spell: Some(spell),
            controller,
            ..
        } = *e
        {
            // A spell is put onto the stack by being cast or as a copy, and an ability is no spell.
            Caused::spell(s, spell, controller)
        } else if let MatchedEvent::Played { object, player, .. } = *e {
            // A card played is a land played or a spell cast (see CR 701.18b).
            Caused::spell(
                s,
                object,
                player.unwrap_or_else(|| s.controller(object.slot)),
            )
        } else if let MatchedEvent::TurnedFaceUp { .. } = *e {
            Caused::TurnedUp
        } else if let Some(caused) = Caused::damage(e) {
            caused
        } else {
            Caused::Otherwise
        }
    }

    /// The damage of `e`, if it is damage that was dealt: one source's to one recipient, what a
    /// recipient was dealt or a source dealt in all, or the combat damage of several sources to
    /// players.
    fn damage(e: &MatchedEvent<L>) -> Option<Self> {
        let none = Bitboard::EMPTY;
        let single = Bitboard::single;
        let (hitting, dealt) = if let MatchedEvent::Damage {
            source, to, combat, ..
        }
        | MatchedEvent::DealtDamage {
            source, to, combat, ..
        } = *e
        {
            match to {
                Recipient::Player(_) if combat => (single(source.slot), none),
                Recipient::Player(_) => return None,
                Recipient::Permanent(object) => (none, single(object.slot)),
            }
        } else if let MatchedEvent::DealtTotal {
            source,
            combat,
            hit_player,
            permanents,
            ..
        } = *e
        {
            let hits = combat && hit_player;
            (if hits { single(source.slot) } else { none }, permanents)
        } else if let MatchedEvent::CombatDamageBatch {
            battle: false,
            sources,
            ..
        }
        | MatchedEvent::CombatDamageToPlayersTogether { sources } = *e
        {
            (sources, none)
        } else if let MatchedEvent::ExcessDamage { object, .. } = *e {
            (none, single(object.slot))
        } else {
            return None;
        };
        Some(Caused::Damage { hitting, dealt })
    }

    /// The player `by` casting or copying `spell`, or if it is no spell on the stack, such as a
    /// land that was played, nothing that a rule change asks about.
    fn spell(s: &State<L>, spell: ObjectRef<L>, by: Seat) -> Self {
        if s.is_current(spell) && s.object(spell.slot).zone() == Zone::Stack {
            Caused::Spell {
                spell: spell.slot,
                by,
            }
        } else {
            Caused::Otherwise
        }
    }

    /// What caused `trigger`, one that looks back in time, to trigger on the permanent `left`
    /// going to `to`. "Whenever you sacrifice a creature" is caused by the sacrifice and not by
    /// the creature dying (The Masamune's ruling).
    #[inline]
    pub(in super::super) fn leaving(trigger: &Trigger, left: ObjectRef<L>, to: Zone) -> Self {
        Caused::leaving_together(trigger, std::iter::once((left.slot, to)))
    }

    /// The permanent in `slot`, still on the battlefield, going to a graveyard.
    pub(in super::super) fn dying(slot: L::Slot) -> Self {
        Caused::Leaving {
            dying: Bitboard::single(slot),
            away: Bitboard::EMPTY,
        }
    }

    /// [`Caused::leaving`] for all the permanents `trigger` is about that leave at once, each with
    /// the zone it goes to.
    pub(in super::super) fn leaving_together(
        trigger: &Trigger,
        left: impl Iterator<Item = (L::Slot, Zone)>,
    ) -> Self {
        if trigger.event.is_done_to_a_permanent() {
            return Caused::Otherwise;
        }
        let (mut dying, mut away) = (Bitboard::EMPTY, Bitboard::EMPTY);
        for (slot, to) in left {
            if to == Zone::Graveyard {
                dying.insert(slot);
            } else {
                away.insert(slot);
            }
        }
        Caused::Leaving { dying, away }
    }

    /// Adds the card in `slot`, about to leave its graveyard for the battlefield, where it shows
    /// `face` under the control of `under`, or of its owner. Leaving and entering are one event,
    /// so an ability that triggers on the leaving was caused by the entering too
    /// ([CR 603.2d]): "An ability may state that a triggered ability triggers additional
    /// times."
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    pub(in super::super) fn arriving(
        self,
        slot: L::Slot,
        face: FaceIx,
        under: Option<Seat>,
    ) -> Self {
        let (mut cards, under) = match self {
            Caused::Arriving {
                cards,
                under: earlier,
                ..
            } => (cards, earlier.or(under)),
            Caused::Otherwise
            | Caused::Entering(_)
            | Caused::Leaving { .. }
            | Caused::Died(_)
            | Caused::Attacking(_)
            | Caused::GainedLife(_)
            | Caused::Drew
            | Caused::Spell { .. }
            | Caused::Room
            | Caused::Damage { .. }
            | Caused::TurnedUp => (Bitboard::EMPTY, under),
        };
        cards.insert(slot);
        Caused::Arriving { cards, face, under }
    }

    /// Whether `filter` accepts one of `cards` as it would exist on the battlefield, as said by
    /// the permanent `maker` that `you` control. A copy too large to build fails the move
    /// itself, so it matches nothing here.
    #[cold]
    #[inline(never)]
    fn would_enter(
        s: &State<L>,
        t: &GameTable,
        (cards, face, under): (Bitboard<L::Slot>, FaceIx, Option<Seat>),
        filter: &'static Filter,
        maker: L::Slot,
        you: Seat,
    ) -> bool {
        let words = s.words_of(maker);
        cards.any(|slot| {
            let entry = Entry {
                face,
                controller: under,
                ..Entry::default()
            };
            entered(s, t, slot, entry, None, |copy| {
                filter.matches(copy, t, slot, you, &words)
            })
            .unwrap_or(false)
        })
    }

    /// What the object in `slot`, which came to its graveyard from `from`, has caused.
    #[inline]
    pub(in super::super) fn arrived(slot: L::Slot, from: Zone) -> Self {
        if from == Zone::Battlefield {
            Caused::Died(Bitboard::single(slot))
        } else {
            Caused::Otherwise
        }
    }

    /// What the permanent whose card is in `slot` was just before it went to the graveyard, which is
    /// kept in a game that asks ([`super::super::look_back::match_look_back`]).
    fn as_it_died(s: &State<L>, slot: L::Slot) -> Option<&LastKnown<L>> {
        let object = s.object_ref(slot);
        s.last_known_rows().iter().find(|row| {
            row.object().slot == object.slot
                && row.object().incarnation.wrapping_add(1) == object.incarnation
        })
    }

    /// Whether it is a creature dying, by what the permanent is just before it leaves or was
    /// then.
    fn is_a_creature_dying(self, s: &State<L>) -> bool {
        match self {
            Caused::Leaving { dying, .. } => {
                dying.any(|slot| s.derived(slot).types.contains(Types::CREATURE))
            }
            Caused::Died(cards) => cards.any(|slot| {
                Caused::as_it_died(s, slot)
                    .is_some_and(|row| row.derived.types.contains(Types::CREATURE))
            }),
            Caused::Entering(_)
            | Caused::Attacking(_)
            | Caused::GainedLife(_)
            | Caused::Drew
            | Caused::Spell { .. }
            | Caused::Room
            | Caused::Damage { .. }
            | Caused::TurnedUp
            | Caused::Arriving { .. }
            | Caused::Otherwise => false,
        }
    }

    /// Whether it is a permanent that `filter` accepts entering or leaving the battlefield, as
    /// said by the permanent `maker` that `you` control: the one that enters as it is now, and the
    /// one that leaves as it is or was just before (see CR 603.10a).
    pub(super) fn moves_a(
        self,
        s: &State<L>,
        t: &GameTable,
        filter: &'static Filter,
        maker: L::Slot,
        you: Seat,
    ) -> bool {
        let words = s.words_of(maker);
        let now = |slot| filter.matches(s, t, slot, you, &words);
        match self {
            Caused::Entering(entered) => entered.any(now),
            Caused::Arriving { cards, face, under } => {
                Self::would_enter(s, t, (cards, face, under), filter, maker, you)
            }
            Caused::Leaving { dying, away } => (dying | away).any(now),
            Caused::Died(cards) => cards.any(|slot| {
                Caused::as_it_died(s, slot).is_some_and(|row| {
                    let source = (slot, row);
                    crate::departed::departed_matches(s, t, *filter, source, you, &words)
                })
            }),
            Caused::Attacking(_)
            | Caused::GainedLife(_)
            | Caused::Drew
            | Caused::Spell { .. }
            | Caused::Room
            | Caused::Damage { .. }
            | Caused::TurnedUp
            | Caused::Otherwise => false,
        }
    }

    /// Whether some effect in force has an ability trigger again because of a permanent leaving
    /// the battlefield as this one does ([`Governed::asks_of_leaving`]), whoever's ability it is.
    pub(in super::super) fn is_asked_about(self, s: &State<L>, t: &GameTable) -> bool {
        makers(s, t, RuleKind::TriggersAgain).any(|(maker, id, you)| {
            let what = t.rule(id).what;
            what.asks_of_leaving()
                && matches!(what, Governed::TriggersAgain { cause, .. }
                    if self.is(s, t, cause, maker, you))
        })
    }

    /// Whether `cause` accepts it, as said by the permanent `maker` that `you` control.
    pub(super) fn is(
        self,
        s: &State<L>,
        t: &GameTable,
        cause: TriggerCause,
        maker: L::Slot,
        you: Seat,
    ) -> bool {
        match (cause, self) {
            (TriggerCause::Any, _)
            | (TriggerCause::CreatureAttacking, Caused::Attacking(_))
            | (TriggerCause::CardDrawn, Caused::Drew)
            | (TriggerCause::TurningFaceUp, Caused::TurnedUp) => true,
            (TriggerCause::PermanentEntering(filter), Caused::Entering(entered)) => {
                entered.any(|slot| filter.matches(s, t, slot, you, &s.words_of(maker)))
            }
            (TriggerCause::PermanentEntering(filter), Caused::Arriving { cards, face, under }) => {
                Self::would_enter(s, t, (cards, face, under), filter, maker, you)
            }
            (TriggerCause::PermanentEnteringOrLeaving(filter), caused) => {
                caused.moves_a(s, t, filter, maker, you)
            }
            (TriggerCause::CreatureDying, caused) => caused.is_a_creature_dying(s),
            (TriggerCause::YouGainLife, Caused::GainedLife(player))
            | (TriggerCause::ControlledCreatureAttacking, Caused::Attacking(player)) => {
                player == you
            }
            (TriggerCause::CastOrCopySpell(filter), Caused::Spell { spell, by }) => {
                by == you && filter.matches(s, t, spell, you, &s.words_of(maker))
            }
            (TriggerCause::YourCreatureHitsPlayer, Caused::Damage { hitting, .. }) => {
                hitting.any(|slot| is_creature_of(s, t, slot, you))
            }
            // State-based actions come after the triggers, so a creature dealt lethal damage is
            // still there (see CR 704.3).
            (TriggerCause::DamageToYourCreature, Caused::Damage { dealt, .. }) => {
                dealt.any(|slot| s.object(slot).on_battlefield() && is_creature_of(s, t, slot, you))
            }
            (
                TriggerCause::PermanentEntering(_)
                | TriggerCause::CreatureAttacking
                | TriggerCause::YouGainLife
                | TriggerCause::CardDrawn
                | TriggerCause::CastOrCopySpell(_)
                | TriggerCause::YourCreatureHitsPlayer
                | TriggerCause::DamageToYourCreature
                | TriggerCause::ControlledCreatureAttacking
                | TriggerCause::TurningFaceUp,
                _,
            ) => false,
        }
    }
}

/// Whether the permanent in `slot` is a creature that `you` control.
fn is_creature_of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, you: Seat) -> bool {
    s.controller(slot) == you && s.types(t, slot).contains(Types::CREATURE)
}
