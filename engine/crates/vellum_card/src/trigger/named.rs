//! Triggers that many cards share, by name, and what every trigger is made from.

use super::{Act, Subject, Trigger, TriggerEvent};
use crate::ChosenKind;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

impl Trigger {
    /// "Whenever [whose] activate an ability of a source with the chosen name", a mana ability or
    /// not ([`Act::ActivatesAbility`], [`Act::ActivatesMana`]): Kai Winn, Faithless Leader's. A
    /// source is a permanent or a card in any zone, so a card cycled from a hand counts, unlike in
    /// [`Trigger::activates_any_ability_of`].
    pub const fn activates_ability_of_the_named(whose: Players) -> Trigger {
        Trigger::activates_any_ability_of(whose, Filter::Chosen(ChosenKind::CardName))
    }

    /// "Whenever [whose] activate an ability of a card in [their] graveyard", a mana ability or not
    /// ([`Act::ActivatesAbility`], [`Act::ActivatesMana`]): Neerdiv, Devious Diver's. A player
    /// activates only abilities of cards in their own graveyard ([CR 602.2]): "Only an object's
    /// controller (or its owner, if it doesn't have a controller) can activate its activated
    /// ability unless the object specifically says otherwise." The card counts by where it was as
    /// its ability was activated, so one that the cost exiled does.
    ///
    /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
    pub const fn activates_ability_of_a_graveyard_card(whose: Players) -> Trigger {
        Trigger::activates_any_ability_of(whose, Filter::InZone(Zone::Graveyard))
    }

    /// Whether this is on activating an ability of a source with the chosen name
    /// ([`Trigger::activates_ability_of_the_named`]).
    pub const fn is_of_a_named_source(&self) -> bool {
        matches!(self.event, TriggerEvent::Acts(acts) if acts.has(Act::ActivatesAbility))
            && self.subject.is_the_named()
    }

    /// Whether this is about a spell that targets only one thing, which
    /// [`crate::Objects::TriggeringSpellTarget`] can then name.
    pub const fn names_one_target(&self) -> bool {
        matches!(
            self.subject,
            Subject::A(crate::Filter::Targets { only: true, .. })
        )
    }

    /// Whether this is about damage dealt to a permanent, whose source
    /// [`crate::Objects::TriggeredDealer`] can then name beside that permanent. A delayed ability
    /// and one with a second event keep no room for it.
    pub const fn names_dealer(&self) -> bool {
        !self.delayed
            && self.alternative.is_none()
            && matches!(
                self.event,
                TriggerEvent::DealsDamage {
                    to: crate::DealtTo::Permanent(_),
                    ..
                }
            )
    }

    /// What the spell must target, for a trigger on casting "a spell that targets one or more
    /// [of them]" ([`crate::Filter::Targets`]), alone or beside what else the spell must be. The
    /// ability's "that many" ([`crate::Amount::Carried`]) is the number of different ones it
    /// targets as the ability triggers. Arcee, Acrobatic Coupe.
    pub const fn counted_targets(&self) -> Option<&crate::Recipients> {
        let Subject::A(filter) = &self.subject else {
            return None;
        };
        if self.delayed || self.alternative.is_some() || !self.event.is_cast() {
            return None;
        }
        let parts = if let crate::Filter::All(parts) = filter {
            *parts
        } else {
            core::slice::from_ref(filter)
        };
        let mut i = 0;
        while i < parts.len() {
            if let crate::Filter::Targets { what, only: false } = parts[i] {
                return Some(what);
            }
            i += 1;
        }
        None
    }

    /// Whether this is about casting a spell that targets something, in part or in whole: the
    /// ability may then name the permanents among all of that spell's targets
    /// ([`crate::Objects::Carried`], [`crate::Objects::CarriedYouControl`]).
    pub const fn reads_targets_of_a_cast(&self) -> bool {
        !self.delayed
            && self.event.is_cast()
            && match &self.subject {
                Subject::A(filter) | Subject::Another(filter) => filter.reads_spell_targets(),
                Subject::This
                | Subject::AttachedTo
                | Subject::AttackingYouOrYourPlaneswalkers
                | Subject::Carried(_)
                | Subject::ThisOr(_) => false,
            }
    }

    /// Each event that can trigger the ability, with its subject and player in text order.
    pub fn events(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |trigger| trigger.alternative)
    }

    /// The condition of a state trigger ([`TriggerEvent::State`], see CR 603.8).
    pub const fn state_condition(&self) -> Option<&'static crate::Condition> {
        if let TriggerEvent::State(condition) = self.event {
            Some(condition)
        } else {
            None
        }
    }

    /// "When this enters."
    pub const ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::This);
    /// "When this enters untapped."
    pub const ENTERS_UNTAPPED: Trigger = Trigger::of(TriggerEvent::EntersUntapped, Subject::This);
    /// "When you cast this spell", which works on the stack ([`crate::Ability::on_the_stack`]).
    pub const CAST: Trigger = Trigger::of(TriggerEvent::Casts, Subject::This);
    /// "When this dies."
    pub const DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::This);
    /// "When the creature it haunts dies" ([`TriggerEvent::HauntedCreatureDies`]).
    pub const HAUNTED_CREATURE_DIES: Trigger =
        Trigger::of(TriggerEvent::HauntedCreatureDies, Subject::A(Filter::Any));
    /// "When this leaves the battlefield."
    pub const LEAVES: Trigger = Trigger::of(TriggerEvent::Leaves, Subject::This);
    /// "When you lose control of this" (see [CR 603.10d]): once when another player gains control
    /// of it, which [`Trigger::control_changes`] says, and once when it leaves the battlefield. The
    /// ability looks back in time, so "you" is the player who lost control. A permanent that phases
    /// out isn't lost. Duplicity.
    ///
    /// [CR 603.10d]: https://yawgatog.com/resources/magic-rules/#R60310d
    pub const LOSES_CONTROL: Trigger =
        Trigger::control_changes(Subject::This, Players::EachPlayer, Players::You)
            .also(&Trigger::LEAVES);
    /// "Whenever you gain life" ([`TriggerEvent::GainsLife`]): Ajani's Pridemate's and
    /// Heliod, Sun-Crowned's.
    pub const YOU_GAIN_LIFE: Trigger = Trigger::gains_life(Players::You);
    /// "Whenever this attacks."
    pub const ATTACKS: Trigger = Trigger::of(TriggerEvent::Attacks, Subject::This);
    /// "Whenever this attacks a battle."
    pub const ATTACKS_A_BATTLE: Trigger = Trigger::of(TriggerEvent::AttacksBattle, Subject::This);

    /// Whether it triggers on one creature's attack ("attacks", "attacks alone", "and at least
    /// two other creatures attack"), on its becoming blocked or on its not being blocked, and so
    /// records the player that creature attacks, which [`Players::DefendingPlayer`] names in its
    /// effect, targets and condition ([CR 508.5a]): "If a spell or ability could apply to
    /// multiple attacking creatures, the appropriate defending player is individually determined
    /// for each of those attacking creatures." The creature may be any: Leeching Sliver's
    /// "Whenever a Sliver you control attacks", Swamp Mosquito's "Whenever this creature attacks
    /// and isn't blocked". An ability with another event beside it records no such player for
    /// that event.
    ///
    /// [CR 508.5a]: https://yawgatog.com/resources/magic-rules/#R5085a
    pub const fn records_defending_player(&self) -> bool {
        matches!(
            self.event,
            TriggerEvent::Attacks
                | TriggerEvent::AttacksBattle
                | TriggerEvent::AttacksWith(_)
                | TriggerEvent::AttacksWithOther(_)
                | TriggerEvent::AttacksWithAtLeast(..)
                | TriggerEvent::BecomesBlocked { by: None }
                | TriggerEvent::BecomesBlockedByAtLeast(_)
                | TriggerEvent::AttacksAndIsntBlocked
        ) && !self.batched
            && !self.delayed
            && match self.alternative {
                None => true,
                Some(other) => other.records_defending_player(),
            }
    }

    /// Whether it triggers on its creature dealing combat damage to a player, or to a player,
    /// planeswalker or battle, so that its ability may say "defending player": the player that
    /// creature is attacking as it deals the damage ([CR 508.5]), who may not be the player dealt
    /// it. An ability that says so carries that player in place of the player dealt the damage, so
    /// it can't also name [`Players::ThatPlayer`]. Storm the Citadel.
    ///
    /// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
    pub const fn finds_defending_player(&self) -> bool {
        matches!(
            self.event,
            TriggerEvent::DealsDamage {
                dealing: super::Dealing::Combat,
                to: super::DealtTo::Player
                    | super::DealtTo::PlayerOrPlaneswalker
                    | super::DealtTo::PlayerOrBattle,
                ..
            }
        ) && matches!(self.subject, Subject::This)
            && !self.batched
            && !self.delayed
            && self.alternative.is_none()
    }
    /// "Whenever this blocks."
    pub const BLOCKS: Trigger = Trigger::of(TriggerEvent::Blocks { what: None }, Subject::This);
    /// "Whenever this creature becomes blocked."
    pub const BECOMES_BLOCKED: Trigger =
        Trigger::of(TriggerEvent::BecomesBlocked { by: None }, Subject::This);
    /// "Whenever this creature blocks or becomes blocked."
    pub const BLOCKS_OR_BECOMES_BLOCKED: Trigger = Trigger::of(
        TriggerEvent::BlocksOrBecomesBlocked { by: None },
        Subject::This,
    );
    /// "Whenever this creature attacks and isn't blocked."
    pub const ATTACKS_AND_ISNT_BLOCKED: Trigger =
        Trigger::of(TriggerEvent::AttacksAndIsntBlocked, Subject::This);
    /// "Whenever this creature attacks a player and isn't blocked": not a planeswalker or a battle.
    /// Every player a creature can attack is an opponent of its controller. Master of Cruelties.
    pub const ATTACKS_A_PLAYER_AND_ISNT_BLOCKED: Trigger =
        Trigger::ATTACKS_AND_ISNT_BLOCKED.whose(Players::EachOpponent);
    /// "When this becomes the target of a spell or ability."
    pub const BECOMES_TARGET: Trigger = Trigger::of(TriggerEvent::BecomesTarget, Subject::This);
    /// "Whenever this becomes the target of a spell."
    pub const BECOMES_TARGET_OF_SPELL: Trigger =
        Trigger::of(TriggerEvent::BecomesTargetOfSpell, Subject::This);
    /// "Whenever this becomes the target of a spell or ability."
    pub const BECOMES_TARGET_OF_SPELL_OR_ABILITY: Trigger =
        Trigger::of(TriggerEvent::BecomesTargetOfSpellOrAbility, Subject::This);
    /// "Whenever you become the target of a spell or ability"
    /// ([`TriggerEvent::YouBecomeTargetOfSpellOrAbility`]). With [`Trigger::also`] it is "whenever you
    /// or another permanent you control becomes the target of a spell or ability".
    pub const YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY: Trigger = Trigger::of(
        TriggerEvent::YouBecomeTargetOfSpellOrAbility,
        Subject::A(Filter::Any),
    );
    /// "Whenever you become the target of a spell" ([`TriggerEvent::YouBecomeTargetOfSpell`]).
    pub const YOU_BECOME_TARGET_OF_SPELL: Trigger = Trigger::of(
        TriggerEvent::YouBecomeTargetOfSpell,
        Subject::A(Filter::Any),
    );
    /// "Whenever a spell or ability is put onto the stack" ([`TriggerEvent::PutOntoStack`]), Grip of
    /// Chaos's. Its effect names that spell or ability as [`crate::Objects::TriggeredOn`].
    pub const PUT_ONTO_STACK: Trigger =
        Trigger::of(TriggerEvent::PutOntoStack, Subject::A(Filter::Any));
    /// "Whenever a player chooses one or more targets" ([`TriggerEvent::ChoosesTargets`]), Psychic
    /// Battle's. Its effect names the spell or ability as [`crate::Objects::TriggeredOn`].
    pub const CHOOSES_TARGETS: Trigger =
        Trigger::of(TriggerEvent::ChoosesTargets, Subject::A(Filter::Any));
    /// "Whenever a permanent entering causes a triggered ability to trigger"
    /// ([`TriggerEvent::AbilityTriggers`]), Strict Proctor's. Its effect names that ability as
    /// [`crate::Objects::TriggeredOn`].
    pub const ENTERING_CAUSES_A_TRIGGER: Trigger = Trigger::of(
        TriggerEvent::AbilityTriggers {
            cause: super::Cause::Entering,
        },
        Subject::A(Filter::Any),
    );

    /// "Whenever [a permanent `entering` accepts] entering causes a triggered ability of that
    /// permanent to trigger" ([`TriggerEvent::AbilityTriggers`]), whether or not the permanent is
    /// still there as that ability is put on the stack. Its effect names the ability as
    /// [`crate::Objects::TriggeredOn`]. Aboleth Spawn.
    pub const fn own_entry_causes_a_trigger(entering: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::AbilityTriggers {
                cause: super::Cause::OwnEntry,
            },
            Subject::A(entering),
        )
    }
    /// "Whenever this creature mutates."
    pub const MUTATES: Trigger = Trigger::of(TriggerEvent::Mutates, Subject::This);
    /// "When you reveal this card this way" ([`TriggerEvent::Miracle`]).
    pub const MIRACLE: Trigger = Trigger::of(TriggerEvent::Miracle, Subject::This);
    pub const TURNED_FACE_UP: Trigger = Trigger::of(TriggerEvent::TurnedFaceUp, Subject::This);
    /// "Whenever this becomes tapped."
    pub const BECOMES_TAPPED: Trigger = Trigger::becomes_tapped(Subject::This);
    /// "Whenever this becomes untapped."
    pub const BECOMES_UNTAPPED: Trigger = Trigger::becomes_untapped(Subject::This);
    /// "When this becomes monstrous."
    pub const BECOMES_MONSTROUS: Trigger =
        Trigger::of(TriggerEvent::BecomesMonstrous, Subject::This);
    /// "When this becomes renowned" ([CR 702.112b]): "Once a permanent becomes renowned, it stays
    /// renowned until it leaves the battlefield." So this triggers once for one that stays there
    /// ([CR 603.2e]): "Some trigger events use the word “becomes” (for example, “becomes attached”
    /// or “becomes blocked”). These trigger only at the time the named event happens—they don’t
    /// trigger if that state already exists or retrigger if it persists." Relic Seeker.
    ///
    /// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
    /// [CR 702.112b]: https://yawgatog.com/resources/magic-rules/#R702112b
    pub const BECOMES_RENOWNED: Trigger = Trigger::of(TriggerEvent::BecomesRenowned, Subject::This);
    /// "Whenever this creature evolves" ([`TriggerEvent::Evolves`]). Renegade Krasis.
    pub const EVOLVES: Trigger = Trigger::of(TriggerEvent::Evolves, Subject::This);
    /// "When this card becomes plotted."
    pub const BECOMES_PLOTTED: Trigger = Trigger::of(TriggerEvent::BecomesPlotted, Subject::This);

    /// "Visit — " ([CR 702.159a]): "Whenever you roll to visit your Attractions, if the result is
    /// equal to a number that is lit up on this Attraction". See [`crate::visit`].
    ///
    /// [CR 702.159a]: https://yawgatog.com/resources/magic-rules/#R702159a
    pub const VISITED: Trigger = Trigger::of(TriggerEvent::Visited, Subject::This);

    /// The trigger of a reflexive triggered ability, "when [something happens] this way",
    /// which an [`crate::Effect::Reflexive`] of its face names and makes trigger (CR 603.12).
    /// It is delayed: no object has it printed, and it waits for no event.
    pub const REFLEXIVE: Trigger =
        Trigger::of(TriggerEvent::Reflexive, Subject::A(Filter::Any)).next();

    /// "At the beginning of the [step] of enchanted creature's controller, ... that creature": the
    /// ability keeps what its source is attached to as it triggers, which the effect names as
    /// [`crate::Objects::TriggeredOn`], so the Aura may move before it resolves. Aggression's.
    pub const fn step_of_the_host(step: crate::TurnStep) -> Trigger {
        Trigger::of(TriggerEvent::Step(step), Subject::AttachedTo)
            .whose(Players::ControllerOf(crate::Objects::AttachedTo))
    }

    /// `event` happening to `subject`, whoever the player.
    pub const fn of(event: TriggerEvent, subject: Subject) -> Trigger {
        Trigger {
            event,
            alternative: None,
            subject,
            whose: Players::EachPlayer,
            batched: false,
            delayed: false,
            next_turn: false,
            exact_turn: false,
            this_turn: false,
            that_phase: false,
            cast_number: None,
            until: None,
            chosen_name: false,
            chosen_type: false,
            or_you: false,
            cancel_cost: None,
        }
    }

    /// "When lore put on this Saga crosses any chapter from `first` through `last`."
    pub(crate) const fn chapters(first: u8, last: u8) -> Trigger {
        Trigger::of(TriggerEvent::Chapter { first, last }, Subject::This)
    }

    /// Whether this is `event` happening to the object the ability is on, as
    /// [`Trigger::ENTERS`] is of [`TriggerEvent::Enters`].
    #[inline]
    pub fn is_this(&self, event: TriggerEvent) -> bool {
        matches!(self.subject, Subject::This) && self.event == event
    }
}
