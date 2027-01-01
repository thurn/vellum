//! Delayed trigger constructors and trigger modifiers.

use super::{Subject, Trigger, TriggerEvent};
use crate::characteristics::Types;
use crate::continuous::Duration;
use crate::effect::{Condition, Players};
use crate::filter::Filter;
use crate::ids::TurnStep;
use crate::mana::ManaCost;

impl Trigger {
    /// "Whenever ... and whenever ...", two events that trigger the same ability. Both are delayed
    /// or neither is: "when this becomes untapped or leaves the battlefield" of a delayed ability
    /// says [`Trigger::next`] on each.
    #[must_use]
    pub const fn also(self, other: &'static Trigger) -> Trigger {
        Trigger {
            alternative: Some(other),
            ..self
        }
    }

    /// This trigger, for these players.
    #[must_use]
    pub const fn whose(self, whose: Players) -> Trigger {
        Trigger { whose, ..self }
    }

    /// This trigger as a delayed one (CR 603.7), "the next time": "at the beginning of the
    /// next end step" is `Trigger::step(TurnStep::End, Players::EachPlayer).next()`.
    #[must_use]
    pub const fn next(self) -> Trigger {
        Trigger {
            delayed: true,
            ..self
        }
    }

    /// "When this creature becomes untapped or you lose control of this creature", of the source of
    /// the ability that says it: a delayed trigger that fires once (see CR 603.7b). A source that
    /// leaves the battlefield is no longer controlled, so that is losing control of it too.
    /// Coffin Queen.
    pub const NEXT_UNTAPPED_OR_LOST: Trigger =
        Trigger::BECOMES_UNTAPPED
            .also(
                &const {
                    Trigger::control_changes(Subject::This, Players::EachPlayer, Players::You)
                        .next()
                },
            )
            .next();

    /// "When you lose control of this creature", of the source of the ability that says it: a delayed
    /// trigger that fires once (see CR 603.7b), as another player gains control of the source or as it
    /// leaves the battlefield. "You" is the player who controlled the ability that made it. Krovikan
    /// Vampire.
    pub const NEXT_LOST: Trigger =
        Trigger::control_changes(Subject::This, Players::EachPlayer, Players::You).next();

    /// "When this creature leaves the battlefield or becomes untapped", of the source of the ability
    /// that says it: a delayed trigger that fires once (see CR 603.7b), whoever controls the source by
    /// then. Giant Oyster.
    pub const NEXT_UNTAPPED_OR_LEFT: Trigger = Trigger::BECOMES_UNTAPPED
        .also(&const { Trigger::LEAVES.next() })
        .next();

    /// Whether it is a delayed trigger that waits, once, for its own source to become untapped or
    /// to change control ([`Trigger::NEXT_UNTAPPED_OR_LOST`]).
    pub const fn waits_on_its_source(&self) -> bool {
        self.delayed
            && self.until.is_none()
            && matches!(self.subject, Subject::This)
            && matches!(
                self.event,
                TriggerEvent::BecomesUntapped | TriggerEvent::ControlChanges { .. }
            )
    }

    /// "When that creature dies this turn", of the creature an [`crate::Effect::Delay`] carries
    /// ([`crate::effect::build::delay_with`]), however it dies. The creature is one object, so one
    /// that left and returned is not watched (see CR 400.7), and [`crate::Objects::TriggeredOn`]
    /// is that creature as it last was, or, to an effect that moves "that card", the card it
    /// became in the graveyard. Burn Away, Graceful Reprieve.
    pub const fn carried_dies_this_turn() -> Trigger {
        Trigger::of(
            TriggerEvent::Dies,
            Subject::Carried(Filter::Types(Types::CREATURE)),
        )
        .until(Duration::EndOfTurn)
    }

    /// "When you next ... this turn". The turn limits which event can trigger the
    /// ability. The word "next" still limits it to one occurrence (CR 603.7b).
    #[must_use]
    pub const fn next_this_turn(self) -> Trigger {
        Trigger {
            this_turn: true,
            ..self.next()
        }
    }

    /// "Whenever ... while ...". This is part of the event, so unlike an intervening
    /// "if" it need not hold again when the ability resolves (CR 603.4).
    #[must_use]
    pub const fn while_(&'static self, condition: &'static Condition) -> crate::Ability {
        crate::Ability::triggered(self).triggers_while(condition)
    }

    /// This trigger as a delayed one with a stated duration
    /// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)): "A delayed
    /// triggered ability will trigger only once—the next time its trigger event occurs—unless
    /// it has a stated duration, such as “this turn.”" It triggers every time its event
    /// happens until `duration` ends: "until your next turn, whenever a creature attacks you
    /// or a planeswalker you control" is
    /// `Trigger::of(TriggerEvent::Attacks, Subject::AttackingYouOrYourPlaneswalkers)
    /// .until(Duration::UntilYourNextTurn)`, made by [`crate::Effect::GrantTrigger`].
    #[must_use]
    pub const fn until(self, duration: Duration) -> Trigger {
        Trigger {
            delayed: true,
            until: Some(duration),
            ..self
        }
    }

    /// "Whenever a creature with the chosen name ... this turn", a trigger with a stated
    /// duration ([`Trigger::until`]) whose subject must also have the card name an
    /// [`crate::Effect::ChooseValue`] earlier in the same resolution chose. The ability keeps
    /// that name as [`crate::Effect::GrantTrigger`] makes it, so a later choice changes
    /// nothing ([CR 201.2a](https://yawgatog.com/resources/magic-rules/#R2012a)): "Two or more
    /// objects have the same name if they have at least one name in common". The Clone Saga's
    /// third chapter uses it. The definition check takes it only of damage dealt to a player or
    /// to anything, whose object is the source of the damage.
    #[must_use]
    pub const fn with_the_chosen_name(self) -> Trigger {
        Trigger {
            chosen_name: true,
            ..self
        }
    }

    /// "When you next cast a creature spell of that type this turn": a delayed trigger on casting
    /// ([`Trigger::next_this_turn`]) whose spell must also have the creature type that an
    /// instruction earlier in the same resolution chose or noted
    /// ([`crate::ChoiceEffect::NoteUnnotedCreatureType`]). The ability keeps that type as
    /// [`crate::Effect::Delay`] makes it, so a later choice changes nothing.
    ///
    /// Or "until end of turn, whenever you activate an ability of a planeswalker of that type": a
    /// trigger on activating until end of turn ([`Trigger::until`]), whose permanent must have the
    /// planeswalker type an [`crate::Effect::ChooseValue`] chose earlier in the resolution, which
    /// [`crate::Effect::GrantTrigger`] keeps in the same way. Leori, Sparktouched Hunter.
    #[must_use]
    pub const fn of_the_chosen_type(self) -> Trigger {
        Trigger {
            chosen_type: true,
            ..self
        }
    }

    /// "Whenever you and/or at least one [subject] becomes the target of a spell or ability"
    /// ([`Trigger::or_you`]).
    #[must_use]
    pub const fn or_you(self) -> Trigger {
        Trigger {
            or_you: true,
            ..self
        }
    }

    /// This delayed trigger "unless that player or that planeswalker's controller pays [cost] before
    /// that step": while the ability waits, the player it is about, or the controller of the
    /// permanent it is about, may pay `cost` whenever they have priority to stop it from triggering.
    /// That is a special action, which doesn't use the stack ([CR 116.2c]). Once the ability has
    /// triggered it can't be stopped. Its [`crate::Effect::Delay`] carries that player or
    /// permanent. Quenchable Fire.
    ///
    /// [CR 116.2c]: https://yawgatog.com/resources/magic-rules/#R1162c
    #[must_use]
    pub const fn cancelable_by(self, cost: ManaCost) -> Trigger {
        Trigger {
            cancel_cost: Some(cost),
            ..self
        }
    }

    /// "Until end of turn, you may pay [cost] any time you could cast an instant. If you do,
    /// [effect]" ([CR 116.2c]): what a resolving spell or ability leaves its controller, who may take
    /// the action any number of times until `duration` ends. It is a special action, so it doesn't
    /// use the stack and nothing can respond to it. It is no triggered ability, though it is
    /// written and kept as a delayed one: [`crate::effect::build::delay_with`] makes it, and it
    /// is about that permanent or player ([`crate::effect::build::carried_target`]). Once the
    /// permanent has left, the action would do nothing and is no longer offered. Its effect asks
    /// no question. Guardian Angel.
    ///
    /// [CR 116.2c]: https://yawgatog.com/resources/magic-rules/#R1162c
    pub const fn paid_action(cost: ManaCost, duration: Duration) -> Trigger {
        Trigger {
            cancel_cost: Some(cost),
            ..Trigger::of(TriggerEvent::PaidAction, Subject::A(Filter::Any)).until(duration)
        }
    }

    /// Whether this is a [`Trigger::paid_action`].
    #[must_use]
    pub const fn is_paid_action(&self) -> bool {
        matches!(self.event, TriggerEvent::PaidAction)
    }

    /// "At the beginning of the next turn's [step]", even if this turn has another such step.
    pub const fn next_turn_step(step: TurnStep) -> Trigger {
        Trigger {
            next_turn: true,
            ..Trigger::step(step, Players::EachPlayer).next()
        }
    }

    /// "Whenever this creature becomes blocked by a creature of that color this turn": as
    /// [`Trigger::of_the_chosen_type`], but the value that the resolution making the delayed
    /// ability chose is a color, which the ability keeps and each blocker is read for. Zombie Boa.
    #[must_use]
    pub const fn of_the_chosen_color(self) -> Trigger {
        self.of_the_chosen_type()
    }

    /// "At the beginning of the [step] on your next turn": a delayed ability that waits through
    /// the rest of this turn, though it is its controller's, and every other player's turn. It
    /// ends unused if that turn never reaches the step ([CR 603.7b]): "A delayed triggered
    /// ability will trigger only once—the next time its trigger event occurs". Kav Landseeker's.
    ///
    /// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
    pub const fn your_next_turn_step(step: TurnStep) -> Trigger {
        Trigger {
            next_turn: true,
            ..Trigger::step(step, Players::You).next()
        }
    }

    /// "At the beginning of that combat": a delayed ability of the combat phase that the
    /// instruction just before its [`crate::Effect::Delay`] added
    /// ([`crate::TurnEffect::AdditionalPhases`], [`crate::TurnEffect::PhasesAfterSecondMain`]), the first of
    /// the phases it added. Another combat of
    /// the turn never triggers it, and it ends unused if that one is skipped ([CR 603.7b]): "A
    /// delayed triggered ability will trigger only once—the next time its trigger event occurs".
    /// Nothing is created where no combat was added. Moraug, Fury of Akoum.
    ///
    /// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
    pub const fn beginning_of_that_combat() -> Trigger {
        Trigger {
            that_phase: true,
            ..Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer).next_this_turn()
        }
    }

    /// "At the beginning of that turn's [step]": a delayed ability scheduled with an
    /// extra turn, expiring with it if that step never begins (CR 603.7b and CR 614.10a).
    pub const fn during_extra_turn(step: TurnStep) -> Trigger {
        Trigger {
            delayed: true,
            exact_turn: true,
            ..Trigger::step(step, Players::EachPlayer)
        }
    }

    /// "At the beginning of that turn's [step]", of the next turn that the player the ability
    /// carries takes: a delayed ability that [`crate::effect::build::delay_in_their_next_turn`]
    /// makes. It ends with that turn if the step never begins, and a turn the player skips is not
    /// taken, so it waits for the one after it ([CR 603.7b]): "A delayed triggered ability will
    /// trigger only once—the next time its trigger event occurs". Oracle en-Vec.
    ///
    /// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
    pub const fn during_their_next_turn(step: TurnStep) -> Trigger {
        Trigger {
            delayed: true,
            exact_turn: true,
            ..Trigger::step(step, Players::ThatPlayer)
        }
    }

    /// Whether this waits for a step of the next turn of the player it carries
    /// ([`Trigger::during_their_next_turn`]).
    pub const fn waits_for_their_turn(&self) -> bool {
        self.delayed && self.exact_turn && matches!(self.whose, Players::ThatPlayer)
    }
}
