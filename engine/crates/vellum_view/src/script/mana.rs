//! Mana in a script: a streak from what made it
//! into the spell or ability it pays for, or into the player's pool. A streak from the pool
//! shows mana paying for a spell or ability. What each unit pays for is the engine's word: the
//! entry its mana ability was activated to pay for (`hear.rs`).
//!
//! UI Conventions, "Mana into what it pays for": "Each tapped land glows and sends one streak
//! of its color straight to the spell on the stack ... Mana does not stop at a pool" (Arena,
//! `TbrYIs2juCw 33:32.45`).
//!
//! Firebending's mana leaves the attacking creature, not its ability, and flies as fire
//! ("Firebending", `Z7v8MeRXmR0 9:27.0`).

use super::build::Builder;
use super::hear::Cause;
use super::{Act, Stream, Subject, Tally};
use crate::protocol::{DoorSide, GameEvent, Mana, ManaPool, ObjectId, Side, StackItem};

const COLORS: [Mana; 6] = [
    Mana::White,
    Mana::Blue,
    Mana::Black,
    Mana::Red,
    Mana::Green,
    Mana::Colorless,
];

fn amount_of(pool: &mut ManaPool, color: Mana) -> &mut u64 {
    match color {
        Mana::White => &mut pool.white,
        Mana::Blue => &mut pool.blue,
        Mana::Black => &mut pool.black,
        Mana::Red => &mut pool.red,
        Mana::Green => &mut pool.green,
        Mana::Colorless => &mut pool.colorless,
    }
}

fn total(pool: ManaPool) -> u64 {
    let ManaPool {
        white,
        blue,
        black,
        red,
        green,
        colorless,
        ..
    } = pool;
    [white, blue, black, red, green, colorless]
        .into_iter()
        .fold(0, u64::saturating_add)
}

/// How much of `now`, a pool that ends its script as `end`, is known to be snow mana. The event of
/// mana being made doesn't say whether a snow permanent made it, so this is the snow mana that the
/// mana still to come can't account for: all of it at the last mana made, in the same step, and no
/// unit before it is there.
fn snow_by_now(now: ManaPool, end: ManaPool) -> u32 {
    let to_come = total(end).saturating_sub(total(now));
    let known = u64::from(end.snow).saturating_sub(to_come);
    let known = u32::try_from(known).unwrap_or(u32::MAX);
    known.max(now.snow).min(end.snow)
}

impl Builder<'_> {
    /// Mana is made: it streaks from `source` into what it pays for, or counts in its
    /// player's pool. It pays for the spell or ability its mana ability was activated in the
    /// payment of
    /// ([CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a): "A player may
    /// activate an activated mana ability whenever they have priority, whenever they are
    /// casting a spell or activating an ability that requires a mana payment, or whenever a
    /// rule or effect asks for a mana payment"), if the table shows that; mana an effect adds,
    /// or a mana ability activated with nothing to pay, stays in the pool.
    pub(super) fn mana(
        &mut self,
        said: Cause,
        (player, source): (Side, Option<ObjectId>),
        color: Mana,
        amount: u64,
    ) {
        // A source that was made and sacrificed for its mana between two views, such as an
        // Eldrazi Spawn token, is on the table in neither view, so a step naming it as its
        // cause would break the rule that a cause is on the table or leaves in its beat.
        let cause = said.subject().filter(|cause| match *cause {
            Subject::Object { slot } => {
                self.table.objects.contains_key(&slot) || self.leaving(slot)
            }
            _ => true,
        });
        // A source sacrificed for its mana has no place left on the table: its streak leaves
        // where it lay while it is going from there in the open beat, and comes from nowhere
        // otherwise.
        let burning = self.firebender(said);
        let from = if burning.is_some() {
            burning
        } else if matches!(said, Cause::Effect { .. }) {
            said.entry().filter(|&entry| self.stacked(entry))
        } else {
            None
        }
        .or_else(|| {
            source
                .filter(|slot| self.table.objects.contains_key(slot) || self.leaving(*slot))
                .map(|slot| Subject::Object { slot })
        });
        let stream = Stream::Mana {
            color,
            fire: burning.is_some(),
        };
        let to = match said {
            Cause::Object { entry, .. } => entry
                .filter(|&entry| self.stacked(entry))
                .or_else(|| self.unlocking.map(|(slot, _)| Subject::Object { slot })),
            _ => None,
        };
        // If this source made more than the spell or ability could use, show the surplus
        // going into the pool. The view tells us how much of this color is still there.
        let mut end = self.after.player(player).mana;
        let mut mana = self.table.player(player).mana;
        let now = amount_of(&mut mana, color);
        let left = amount_of(&mut end, color).saturating_sub(*now);
        let pooled = left.min(amount);
        if let Some(to) = to
            && amount > pooled
        {
            self.streak(from, to, stream, amount - pooled, cause);
        }
        if pooled > 0 {
            self.streak(from, Subject::Player { player }, stream, pooled, cause);
            *now += pooled;
            mana.snow = snow_by_now(mana, self.after.player(player).mana);
            // Show the gold count as the fireball lands, even if another trigger resolves
            // before the next view. CR 702.189a: "Until end of combat, you don’t lose this
            // mana as steps and phases end."
            if burning.is_some() {
                mana.kept = end.kept;
            }
            let tally = Tally::Pool { player, mana };
            self.emit(Act::Count { tally }, cause);
        }
    }

    /// What a resolving firebending ability's fire leaves: its creature where the table still
    /// shows it, and otherwise the ability itself. `None` for any other mana.
    fn firebender(&self, said: Cause) -> Option<Subject> {
        let Cause::Effect { entry: Some(entry) } = said else {
            return None;
        };
        self.table.stack.iter().find_map(|on| {
            let StackItem::Ability {
                firebending: true,
                source,
                ..
            } = on.item
            else {
                return None;
            };
            (on.subject() == entry).then(|| {
                let creature = source
                    .filter(|slot| self.table.objects.contains_key(slot))
                    .map(|slot| Subject::Object { slot });
                creature.unwrap_or(entry)
            })
        })
    }

    /// Whether the open beat takes the object in `slot` from sight where it lay.
    fn leaving(&self, slot: ObjectId) -> bool {
        let gone = Subject::Object { slot };
        self.open
            && self.beats.last().is_some_and(|beat| {
                beat.iter()
                    .any(|step| matches!(step.act, Act::Vanish { subject, .. } if subject == gone))
            })
    }

    fn streak(
        &mut self,
        from: Option<Subject>,
        to: Subject,
        stream: Stream,
        amount: u64,
        cause: Option<Subject>,
    ) {
        let door = self
            .unlocking
            .and_then(|(slot, door)| (to == Subject::Object { slot }).then_some(door));
        self.emit(
            Act::Streak {
                from,
                to,
                stream,
                amount,
                object: None,
                door,
            },
            cause,
        );
    }

    /// What `player`'s pool has lost by the view's end went into `to`: a streak of each
    /// color from the player, and the pool's count.
    pub(super) fn drain(&mut self, player: Side, to: Subject, cause: Option<Subject>) {
        let mut end = self.after.player(player).mana;
        let mut mana = self.table.player(player).mana;
        let from = Some(Subject::Player { player });
        let mut spent = false;
        for color in COLORS {
            let (now, end) = (amount_of(&mut mana, color), *amount_of(&mut end, color));
            if let Some(paid) = now.checked_sub(end).filter(|&paid| paid > 0) {
                *now = end;
                spent = true;
                let stream = Stream::Mana { color, fire: false };
                self.streak(from, to, stream, paid, cause);
            }
        }
        if spent {
            mana.snow = mana.snow.min(end.snow);
            let tally = Tally::Pool { player, mana };
            self.emit(Act::Count { tally }, cause);
        }
    }

    /// Whether what `player`'s pool lost since the view before goes into what they now pay
    /// for: the first of theirs in a script, with no step ending in it to empty the pool
    /// ([CR 500.5](https://yawgatog.com/resources/magic-rules/#R5005): "As a step or phase
    /// ends ... any unspent mana left in a player's mana pool empties"). The engine has no
    /// event for mana spent.
    pub(super) fn drains(&mut self, player: Side) -> bool {
        let drains = !self.empties && !self.drained.contains(&player);
        if drains {
            self.drained.push(player);
        }
        drains
    }

    /// The door that the mana of event `i` unlocks: the first one that a player unlocks later in
    /// the same step of the turn. Unlocking is a special action, so no stack entry says what the
    /// mana is for ([CR 116.2m](https://yawgatog.com/resources/magic-rules/#R1162m): "A player
    /// can take this action any time they have priority and the stack is empty during a main
    /// phase of their turn.").
    pub(super) fn paid_door(&self, i: usize) -> Option<(ObjectId, DoorSide)> {
        (self.events.iter().zip(&self.causes))
            .skip(i + 1)
            .take_while(|(event, _)| !matches!(event, GameEvent::StepBegins { .. }))
            .find_map(|(event, by)| match (event, by) {
                (
                    &GameEvent::DoorChanged {
                        slot,
                        door,
                        unlocked: true,
                    },
                    Cause::Player { .. },
                ) => Some((slot, door)),
                _ => None,
            })
    }

    /// What a player spent from their pool to unlock a door goes into its half.
    pub(super) fn pay_for_door(
        &mut self,
        said: Cause,
        (slot, door): (ObjectId, DoorSide),
        unlocked: bool,
    ) {
        if let (true, Cause::Player { player, .. }) = (unlocked, said)
            && self.drains(player)
        {
            self.unlocking = Some((slot, door));
            self.drain(player, Subject::Object { slot }, said.subject());
        }
        self.unlocking = None;
    }
}

#[cfg(test)]
mod tests {
    use super::snow_by_now;
    use crate::protocol::ManaPool;

    /// An Island and a Snow-Covered Island are tapped for mana: the snow mana is counted with the
    /// last {U}, not in a step of its own after it.
    #[test]
    fn snow_mana_is_counted_with_the_mana_that_makes_it_certain() {
        let pool = |blue, snow| ManaPool {
            blue,
            snow,
            ..ManaPool::default()
        };
        assert_eq!(snow_by_now(pool(1, 0), pool(2, 1)), 0);
        assert_eq!(snow_by_now(pool(2, 0), pool(2, 1)), 1);
        assert_eq!(snow_by_now(pool(1, 0), pool(2, 2)), 1);
        assert_eq!(snow_by_now(pool(1, 0), pool(1, 0)), 0);
    }
}
