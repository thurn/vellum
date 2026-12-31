//! How a script stages a view's events: which beats they are shown in and in what order, and
//! what the viewer was already looking at. Which events happen at once is the engine's word
//! ([`Heard::together`]): events of one group are one beat. What is joined beyond
//! that is presentation, each rule read from the engine's tags with the UI Conventions entry
//! or the Arena timestamp it follows, never from the order the events came in. What the seat
//! was looking at is read from its own last prompt and view.

use vellum_engine::card::Purpose;

use super::hear::{Cause, Heard};
use crate::prompt::{Lies, ShapeBody};
use crate::protocol::ObjectId;
use crate::protocol::{
    CardHandling, GameEvent, Kind, PlayerView, Side, Status, TargetRef, Why, ZoneName,
};

/// How one event is staged.
#[derive(Clone, Copy, Debug)]
pub(super) struct Told {
    /// It is shown in the beat of the event before it that shows anything.
    pub together: bool,
    /// Its cards do not travel: the viewer was already looking at them, or the hand is dealt
    /// before the game.
    pub still: bool,
}

/// How each of `view`'s events is staged, with what the engine said of them (`heard`, its
/// causes resized to the events). `looked`: the cards the seat's last view had it looking at
/// ([`looked`]); `pregame`: the view follows a table before the first turn.
pub(super) fn tell(
    view: &PlayerView,
    heard: &Heard,
    causes: &[Cause],
    looked: &[ObjectId],
    pregame: bool,
) -> Vec<Told> {
    let events = &view.events;
    // The engine's group of each event ([`Heard::together`]): its word, never guessed.
    let mut group = 0_usize;
    let groups: Vec<usize> = (0..events.len())
        .map(|i| {
            if i > 0 && !heard.together.get(i).copied().unwrap_or(false) {
                group += 1;
            }
            group
        })
        .collect();
    let mut told: Vec<Told> = Vec::with_capacity(events.len());
    let mut previous: Option<usize> = None;
    let mut split = None;
    // The banner of a prize likewise stands before what the prize does.
    let alone = |event: &GameEvent| {
        matches!(
            event,
            GameEvent::DieRolled { sides: 20, .. } | GameEvent::PrizeClaimed { .. }
        )
    };
    // A permanent that a die of any size picks out, as an Attraction with the result lit up,
    // is marked once the result has been seen, together with the others it picks out.
    let decided = |before: &GameEvent, event: &GameEvent| {
        matches!(before, GameEvent::DieRolled { .. })
            && matches!(event, GameEvent::PermanentAffected { .. })
    };
    for (i, event) in events.iter().enumerate() {
        // A d20 needs its own beat. The single die float must finish showing each roller
        // before the next result or the event that uses it can appear.
        let mut together = quiet(event)
            || previous.is_some_and(|p| {
                !alone(event)
                    && !alone(&events[p])
                    && !decided(&events[p], event)
                    && (groups[p] == groups[i] || staged(&events[p], causes[p], event, causes[i]))
            });
        if matches!(event, GameEvent::TokenSplit { .. }) {
            split.get_or_insert(i);
        } else if !quiet(event) {
            // Put the new slots in the beat that uses them, before its first action.
            if let Some(first) = split.take() {
                told[first].together = together;
                together = true;
            }
            previous = Some(i);
        }
        let still = still(events, i, looked, pregame);
        told.push(Told { together, still });
    }
    told
}

/// Whether `event`, of the cause `by`, is shown in the beat of `previous`, of the cause
/// `was`, though the rules did not do the two at once: what the stage shows as one.
fn staged(previous: &GameEvent, was: Cause, event: &GameEvent, by: Cause) -> bool {
    use GameEvent::{Draw, Reveal, Tap, ZoneChange};
    let one = was.entry().is_some() && was.entry() == by.entry();
    match (previous, event) {
        // The sources of one payment turn together, each paid for apart where the player
        // picks them: "Mana leaves as its source begins to turn, several into one spell
        // together" (UI Conventions, "streak"). So do those of a special action, such as
        // unlocking a door, which no stack entry stands for.
        (Tap { .. }, Tap { .. }) => (one || was == by) && matches!(by, Cause::Player { .. }),
        // One effect's or free mulligan's revealed cards lie in the pile together (UI Conventions,
        // "Cards revealed"; Arena, `I3Te0m1bBFw 22:08.8`).
        (Reveal { player: p1, .. }, Reveal { player: p2, .. }) => was == by && (one || p1 == p2),
        // Consecutive draws from the same resolving spell or ability (such as each player drawing
        // seven, or alternating draws from a shared library) stagger in one beat so they deal out
        // in a single burst (Arena, `UrGalw_f35w 17:43.5`, `XYkigNjhINU 31:39.0`), and cards put
        // onto the battlefield from hidden choices by one resolving spell or ability enter in one
        // beat (Arena, `AhTcvQ-lQQQ 29:10.6`).
        (Draw { .. }, Draw { .. })
        | (
            ZoneChange {
                from: ZoneName::Hand,
                to: ZoneName::Battlefield,
                reason: Why::HiddenPick,
                ..
            },
            ZoneChange {
                from: ZoneName::Hand,
                to: ZoneName::Battlefield,
                reason: Why::HiddenPick,
                ..
            },
        ) => was == by && one,
        // A countered spell leaves before the spell that countered it, which goes in the
        // same beat (UI Conventions, "A countered spell", by-kxyq; Arena,
        // `I3Te0m1bBFw 39:50.0`): the countered spell's move is the counterspell's effect,
        // and the counterspell's is the end of its own resolution.
        (
            ZoneChange {
                from: ZoneName::Stack,
                reason: Why::Counter,
                ..
            },
            ZoneChange {
                from: ZoneName::Stack,
                reason: Why::Resolve,
                ..
            },
        ) => one,
        _ => false,
    }
}

/// Whether event `i`'s cards do not travel.
fn still(events: &[GameEvent], i: usize, looked: &[ObjectId], pregame: bool) -> bool {
    match events[i] {
        GameEvent::ZoneChange {
            slot,
            from: ZoneName::Library,
            to: ZoneName::Graveyard,
            ..
        } => looked.contains(&slot),
        GameEvent::Draw { .. } => pregame,
        // A mulligan's hand goes back to be shuffled.
        GameEvent::ZoneChange {
            from: ZoneName::Hand,
            to: ZoneName::Library,
            ..
        } => {
            pregame
                && matches!(
                    events[i..].iter().find(|e| !to_library(e)),
                    Some(GameEvent::LibraryShuffled { .. })
                )
        }
        _ => false,
    }
}

/// Whether `view` has its seat in the middle of casting a spell, activating an ability or
/// paying as one resolves, with the mana it makes going into what is on top of the stack
/// (`making` in `ManaFlow.tsx`): a cost chooser can follow the payment, before any event
/// announces the spell.
pub(super) fn making(view: &PlayerView) -> bool {
    matches!(
        &view.status,
        Status::Deciding { decision }
            if (decision.kind == Kind::ManaPayment
                && !decision.prompt.is(Purpose::Waterbend))
                || (decision.cancellable && decision.kind != Kind::Priority)
    )
}

fn to_library(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::ZoneChange {
            from: ZoneName::Hand,
            to: ZoneName::Library,
            ..
        }
    )
}

/// Whether `event` shows nothing of its own: it is no end of a beat.
fn quiet(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::Mana { .. }
            | GameEvent::ResolutionPayment { .. }
            | GameEvent::TokenSplit { .. }
            | GameEvent::TokensCreated { .. }
            | GameEvent::Lose { .. }
            | GameEvent::LeftGame { .. }
            | GameEvent::Win { .. }
    )
}

/// The order a view's events are scripted in: the order they came in, but that two kinds of
/// event move up within their beat (`told`, [`tell`]) to the like event they belong with, so
/// that the stage plays them as one.
///
/// The combat damage a creature deals back to the creature that strikes it follows that
/// strike: combat damage is dealt at one time whatever order its events come in
/// ([CR 510.2](https://yawgatog.com/resources/magic-rules/#R5102): "all combat damage that's
/// been assigned is dealt simultaneously"), its events one group, and the two blows of one
/// fight are shown as one (UI Conventions, "strike": "Two creatures that strike each other
/// meet half way, at one time"; `ui/src/stage/tracks.ts`, `meets`).
///
/// So do the two noncombat damage events of a fight, which the engine deals as one group
/// ([CR 701.14a](https://yawgatog.com/resources/magic-rules/#R70114a): "Each of those
/// creatures deals damage equal to its power to the other creature"): Arena shows the first
/// creature lunging at the other and both damage marks landing at once (`kvVLJ_cS_KE 1:57.3`).
///
/// A permanent tapped for mana follows the one tapped before it in its beat, ahead of the
/// mana that one made: the sources of one payment turn together, and no streak of mana,
/// which leaves a moment after its source turns, holds the next source back (UI Conventions,
/// "streak": "Mana leaves as its source begins to turn").
pub(super) fn order(events: &[GameEvent], told: &[Told]) -> Vec<usize> {
    let blow = |i: usize| match events[i] {
        GameEvent::Damage {
            source,
            to: TargetRef::Object { slot },
            combat,
            ..
        } => Some((source, slot, combat)),
        _ => None,
    };
    let mana = |i: usize| matches!(events[i], GameEvent::Mana { .. });
    let tap = |i: usize| matches!(events[i], GameEvent::Tap { .. });
    let mut order: Vec<usize> = Vec::with_capacity(events.len());
    for i in 0..events.len() {
        // Where the beat it joins begins: only a beat's own events are moved past.
        let Some(beat) = order
            .iter()
            .rposition(|&j| !told[j].together)
            .filter(|_| told[i].together)
        else {
            order.push(i);
            continue;
        };
        // The strike it answers, in its beat and unanswered yet.
        let answered = blow(i).and_then(|(source, to, combat)| {
            (beat..order.len()).rev().find(|&at| {
                blow(order[at]) == Some((to, source, combat))
                    && order
                        .get(at + 1)
                        .is_none_or(|&next| blow(next) != Some((source, to, combat)))
            })
        });
        // The tap before it in its beat, with only mana since.
        let tapped = tap(i)
            .then(|| order.iter().rposition(|&j| !mana(j)))
            .flatten()
            .filter(|&at| at >= beat && tap(order[at]) && at + 1 < order.len());
        match answered.or(tapped) {
            Some(at) => order.insert(at + 1, i),
            None => order.push(i),
        }
    }
    order
}

/// A player's energy badge waits for the streak from the stack. When one effect
/// gives counters to several recipients at once (UI Conventions, "Proliferate"),
/// let the streak lead all their badges. Only cross adjacent counter updates
/// from that effect in this beat. An energy payment keeps its original place.
pub(super) fn energy_before_counts(beat: &mut [super::Step]) {
    use super::{Act, Stream, Subject, Tally};

    for i in 1..beat.len() {
        if !matches!(
            beat[i].act,
            Act::Streak {
                stream: Stream::Energy,
                to: Subject::Player { .. },
                ..
            }
        ) {
            continue;
        }
        let mut first = i;
        while first > 0
            && beat[first - 1].cause == beat[i].cause
            && matches!(
                beat[first - 1].act,
                Act::Count {
                    tally: Tally::Counters { .. }
                        | Tally::NamedCounters { .. }
                        | Tally::PlayerCounters { .. }
                }
            )
        {
            first -= 1;
        }
        beat[first..=i].rotate_right(1);
    }
}

/// Whether the noncombat damage event `i` is one half of a fight: the same effect has the
/// creature it damages deal noncombat damage back to its source
/// ([CR 701.14a](https://yawgatog.com/resources/magic-rules/#R70114a): "Each of those
/// creatures deals damage equal to its power to the other creature").
pub(super) fn fight_half(events: &[GameEvent], causes: &[Cause], i: usize) -> bool {
    let GameEvent::Damage {
        source,
        to: TargetRef::Object { slot },
        combat: false,
        ..
    } = events[i]
    else {
        return false;
    };
    events.iter().enumerate().any(|(j, event)| {
        j != i
            && causes.get(j) == causes.get(i)
            && matches!(*event, GameEvent::Damage {
                source: back,
                to: TargetRef::Object { slot: at },
                combat: false,
                ..
            } if back == slot && at == source)
    })
}

/// Cards a choice shows without lifting them beside the opponent's library. A looked-at
/// card sent to the graveyard appears there when the choice closes (`iRr-GeSF0lI 21:23.9`).
/// An opponent's lifted card instead travels from where it was held.
pub(super) fn looked(view: &PlayerView) -> Vec<ObjectId> {
    let top = |player: Side, count: u16| {
        // In a shared-deck game both players' own libraries are empty: the one library is
        // `view.shared`'s.
        let library = match (&view.shared, player) {
            (Some(shared), _) => &shared.library,
            (None, _) => &view.players.at(player).library,
        };
        library
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect()
    };
    if let Status::Deciding { decision } = &view.status {
        let prompt = &decision.prompt;
        // When surveil closes, the chosen cards fly from the library to the graveyard
        // even for the chooser (1y3mXeCC8tw 2:51.0, 5UHzpVvUkfI 43:27.1).
        if prompt.is(Purpose::Surveil) {
            return Vec::new();
        }
        // A choice between two piles shows every card of both, and either may be empty.
        if let ShapeBody::Mode { piles, .. } = &prompt.body
            && !piles.is_empty()
        {
            return piles.iter().flat_map(|pile| &pile.cards).copied().collect();
        }
        return match (prompt.from, prompt.count) {
            // The top of a library, looked at.
            (
                Some(Lies {
                    player,
                    zone: ZoneName::Library,
                }),
                Some(count),
            ) => top(player, count),
            // A yes or no that sends a card somewhere shows that card.
            _ if matches!(
                prompt.body,
                ShapeBody::YesNo {
                    places: Some(_),
                    ..
                }
            ) =>
            {
                prompt.about.clone()
            }
            _ => Vec::new(),
        };
    }
    match view.handling {
        Some(CardHandling::Library {
            side,
            count: Some(count),
            scry: None | Some(false),
        }) => top(side, count),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Cause, GameEvent, Heard, Side, TargetRef, Told, order, tell};
    use crate::protocol::ObjectId;

    #[test]
    fn a_group_of_d20s_shows_each_result_before_its_outcome() {
        let mut view = vellum_protocol::testing::ViewBuilder::new().build();
        let roll = |player, result| GameEvent::DieRolled {
            player,
            sides: 20,
            result,
            natural: None,
            result_row: None,
            source: Some(ObjectId(1)),
        };
        view.events = vec![
            roll(Side::YOU, 8),
            roll(Side::OPPONENT, 15),
            GameEvent::LifeGain {
                player: Side::OPPONENT,
                amount: 2,
            },
        ];
        let heard = Heard {
            together: vec![false, true, true],
            ..Heard::default()
        };
        let beats = tell(
            &view,
            &heard,
            &[Cause::Effect { entry: None }; 3],
            &[],
            false,
        );
        assert_eq!(
            beats.iter().map(|beat| beat.together).collect::<Vec<_>>(),
            [false, false, false]
        );
    }

    /// Beats of the given lengths, in order.
    fn beats(lengths: &[usize]) -> Vec<Told> {
        let told = |together| Told {
            together,
            still: false,
        };
        let beat = |n: usize| (0..n).map(move |at| told(at > 0));
        lengths.iter().flat_map(|&n| beat(n)).collect()
    }

    fn blow(source: u16, slot: u16) -> GameEvent {
        let to = TargetRef::Object {
            slot: ObjectId(slot),
        };
        GameEvent::Damage {
            source: ObjectId(source),
            to,
            amount: 1,
            combat: true,
        }
    }

    /// The blow a blocker deals back follows the strike it answers, whatever was dealt
    /// between them: an attacker's at a player, or the same attacker's at a second blocker.
    #[test]
    fn a_fights_two_blows_are_scripted_together() {
        let player = TargetRef::Player {
            player: Side::OPPONENT,
        };
        let at_player = GameEvent::Damage {
            source: ObjectId(2),
            to: player,
            amount: 1,
            combat: true,
        };
        let events = [blow(1, 9), at_player, blow(3, 8), blow(9, 1), blow(8, 3)];
        assert_eq!(order(&events, &beats(&[5])), [0, 3, 1, 2, 4]);
        // One attacker, two blockers: each blocker answers the strike at itself.
        let events = [blow(1, 8), blow(1, 9), blow(8, 1), blow(9, 1)];
        assert_eq!(order(&events, &beats(&[4])), [0, 2, 1, 3]);
        // A fight's noncombat damage pairs the same way, never with a combat blow.
        let fight = |source: u16, slot: u16| match blow(source, slot) {
            GameEvent::Damage {
                source, to, amount, ..
            } => GameEvent::Damage {
                source,
                to,
                amount,
                combat: false,
            },
            _ => unreachable!(),
        };
        let events = [fight(1, 8), blow(3, 9), fight(8, 1), blow(8, 3)];
        assert_eq!(order(&events, &beats(&[4])), [0, 2, 1, 3]);
    }

    /// The lands of one payment tap before any of their mana leaves; a permanent tapped in a
    /// beat of its own keeps its place.
    #[test]
    fn a_payments_sources_tap_together() {
        let tap = |slot| GameEvent::Tap {
            slot: ObjectId(slot),
        };
        let mana = |slot| GameEvent::Mana {
            player: Side::YOU,
            source: Some(ObjectId(slot)),
            color: crate::protocol::Mana::White,
            amount: 1,
        };
        let events = [tap(1), mana(1), tap(2), mana(2), tap(3), mana(3)];
        assert_eq!(order(&events, &beats(&[6])), [0, 2, 4, 1, 3, 5]);
        let events = [tap(1), mana(1), tap(2), mana(2)];
        assert_eq!(order(&events, &beats(&[2, 2])), [0, 1, 2, 3]);
    }

    /// Only a beat's blows are paired: a later combat's answer none of an earlier one's.
    #[test]
    fn only_one_combat_damages_blows_are_paired() {
        let burn = GameEvent::Damage {
            source: ObjectId(9),
            to: TargetRef::Object { slot: ObjectId(1) },
            amount: 1,
            combat: false,
        };
        let events = [blow(1, 9), blow(2, 8), burn.clone(), blow(9, 1)];
        assert_eq!(order(&events, &beats(&[2, 1, 1])), [0, 1, 2, 3]);
    }

    /// Consecutive draws from the same resolving spell or ability — including alternating draws
    /// between players from a shared library — join one beat; draws from different causes stay
    /// in separate beats.
    #[test]
    fn consecutive_draws_from_one_effect_join_one_beat() {
        use super::super::hear::Cause;
        use super::staged;
        use crate::script::Subject;

        let draw = |player| GameEvent::Draw {
            player,
            cards: 1,
            slots: None,
        };
        let effect = |slot| Cause::Effect {
            entry: Some(Subject::Object {
                slot: ObjectId(slot),
            }),
        };

        assert!(staged(
            &draw(Side::YOU),
            effect(1),
            &draw(Side::OPPONENT),
            effect(1),
        ));
        assert!(staged(
            &draw(Side::OPPONENT),
            effect(1),
            &draw(Side::YOU),
            effect(1),
        ));
        assert!(!staged(
            &draw(Side::YOU),
            effect(1),
            &draw(Side::OPPONENT),
            effect(2),
        ));
        assert!(!staged(
            &draw(Side::YOU),
            Cause::Rules,
            &draw(Side::OPPONENT),
            Cause::Rules,
        ));
    }
}
