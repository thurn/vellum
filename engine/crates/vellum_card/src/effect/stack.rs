//! [`StackEffect`]: the instructions about a spell or ability on the stack that read more than
//! an [`crate::Objects`] can say, reached through [`crate::Effect::OnStack`].

use crate::Ability;
use crate::Types;
use crate::counter::CounterKind;
use crate::effect::build::{permanents, return_to_hand};
use crate::effect::{Amount, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::TurnStep;
use crate::mana::ManaCost;
use crate::trigger::Trigger;

/// An instruction about a spell or ability on the stack: ward, changing the targets of a spell
/// or ability, gaining control of a spell, giving a spell rebound, having one become plotted as it
/// resolves, doubling the X of one, and countering one to copy it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackEffect {
    /// Ward's effect (see CR 702.21a): "counter that spell or ability unless that player pays
    /// [cost]". It reads its ability's cost, as [`crate::Effect::CumulativeUpkeep`] does,
    /// because a `const fn` cannot build a `&'static Effect` from a cost argument. "That spell
    /// or ability" is the one the trigger recorded
    /// ([`crate::TriggerEvent::BecomesTargetOfSpellOrAbility`]), and "that player" its
    /// controller. Only [`crate::Ability::ward`] holds it, as Kappa Cannoneer and Hexing
    /// Squelcher have.
    Ward,
    /// Changes the targets of the spell or ability `of` names, as `how` says (see CR 115.7):
    /// Misdirection's "change the target of target spell with a single target", Swerve's
    /// "you may choose new targets for target spell", Spellskite's "change the target of
    /// target spell or ability to this creature". The ability's controller makes the choices,
    /// and each new target becomes a target, so its "becomes the target" abilities, ward
    /// among them, trigger (see CR 603.2e). A spell or ability that has left the stack is
    /// not changed.
    ChangeTargets { of: Objects, how: TargetChange },
    /// "Gain control of that spell", of the target spell `of` names. No duration and no layer
    /// is involved: the spell's controller changes, so its new controller makes its choices as
    /// it resolves, and a permanent spell enters under their control (see CR 608.3a: "under
    /// the control of the spell's controller"). Its owner does not change, so its card goes to
    /// its owner's graveyard, and a copy of a spell can be taken. A spell that can't be
    /// countered can still be taken. If its new controller leaves the game, it goes back (see
    /// CR 800.4a: "any effects which give that player control of any objects or players
    /// end"). Nothing happens to a spell that has left the stack or that the player controls
    /// already. Invert Polarity.
    GainControl { of: Objects },
    /// "It gains rebound", of a spell on the stack ([CR 702.88a]): "If this spell was cast from
    /// your hand, instead of putting it into your graveyard as it resolves, exile it and, at the
    /// beginning of your next upkeep, you may cast this card from exile without paying its mana
    /// cost." It changes nothing about a spell that has rebound already ([CR 702.88c]):
    /// "Multiple instances of rebound on the same spell are redundant." The spell is the one its
    /// ability's trigger recorded ([`Objects::TriggeredOn`]). Ojer Pakpatiq, Deepest Epoch.
    ///
    /// [CR 702.88a]: https://yawgatog.com/resources/magic-rules/#R70288a
    /// [CR 702.88c]: https://yawgatog.com/resources/magic-rules/#R70288c
    GainsRebound(Objects),
    /// "Exile that spell instead of putting it into your graveyard as it resolves. If you do, it
    /// becomes plotted." ([CR 614.1a]): "Effects that use the word “instead” are replacement
    /// effects." It replaces only where the spell goes as it resolves, so one that is countered or
    /// has no legal target goes where it would, and one that has moved itself is not plotted. The
    /// spell is the one its ability's trigger recorded. Lilah, Undefeated Slickshot.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    PlotAsResolves(Objects),
    /// "Exile that card instead of putting it into your graveyard as it resolves. If you do,
    /// return it to your hand at the beginning of the next end step." ([CR 614.1a]): "Effects that
    /// use the word “instead” are replacement effects." As [`StackEffect::PlotAsResolves`] does,
    /// it replaces only where the spell goes as it resolves. A spell its ability's controller
    /// doesn't own is unaffected.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    ExileAndReturnAtEndStep(Objects),
    /// "Exile that card with a [kind] counter on it instead of putting it into your graveyard as it
    /// resolves." ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." As
    /// [`StackEffect::PlotAsResolves`] does, it replaces only where the spell goes as it resolves,
    /// and the card is in exile with the counter at once. A spell its ability's controller doesn't
    /// own is unaffected. Goliath Daydreamer.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    ExileOnResolveWith(Objects, CounterKind),
    /// "Exile that card with N time counters on it instead of putting it into your graveyard as it
    /// resolves. Then if the exiled card doesn't have suspend, it gains suspend." As
    /// [`StackEffect::ExileOnResolveWith`] does, it replaces only where the spell goes as it
    /// resolves ([CR 614.1a]), and a spell its ability's controller doesn't own is unaffected. The
    /// card is suspended at once ([CR 702.62b]): "A card is “suspended” if it’s in the exile zone,
    /// has suspend, and has a time counter on it." Gandalf of the Secret Fire.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 702.62b]: https://yawgatog.com/resources/magic-rules/#R70262b
    SuspendAsResolves(Objects, u8),
    /// "You may exile that spell instead of putting it into its owner's graveyard as it resolves"
    /// ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." As
    /// [`StackEffect::PlotAsResolves`] does, it replaces only where the spell goes as it resolves,
    /// so one that is countered or has no legal target goes where it would. The controller of the
    /// ability chooses as the spell resolves. The card is then exiled with the ability's source,
    /// whose other abilities find it ([`Objects::ExiledWithThis`]). Forger's Foundry.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    MayExileLinkedAsResolves(Objects),
    /// "Copy that spell. The copy targets [this]", as Ivy, Gleeful Spellthief says
    /// ([CR 707.10c]). The copy's targets become the permanent `to` names. No copy is made if
    /// that permanent can't be targeted by it.
    ///
    /// Where `to` is a filter with [`Filter::CouldBeTargetedBy`], this is "copy that spell for each
    /// other creature you control that the spell could target. Each copy targets a different one
    /// of those creatures", as Zada, Hedron Grinder says ([CR 707.10d]): one copy for each
    /// permanent, whose targets are all that permanent. The controller orders the copies
    /// ([`crate::Purpose::CopyTargetOrder`]). They are made of a spell that has left the stack too,
    /// as it last was there. An ability that made the ability trigger is copied in the same way
    /// ([`crate::TriggerEvent::AbilityTargetingOnly`]), and its copies keep its source.
    ///
    /// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
    /// [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d
    CopyTargeting { of: Objects, to: Objects },
    /// The spell's caster copies it once per other legal recipient in the set and retargets each
    /// copy to that recipient ([CR 707.10d]): Mirrorwing Dragon's "that player copies that spell
    /// for each other creature they control that the spell could target". The player who cast it,
    /// whom the trigger recorded, puts the copies on the stack, controls them and orders them,
    /// even if another player controls the spell or the ability by then. Unless `among` is
    /// [`Objects::Other`], which leaves out the source, what the spell itself targets gets no copy:
    /// Precursor Golem's "for each other Golem that spell could target". Otherwise
    /// it is [`StackEffect::CopyTargeting`] with a filter.
    ///
    /// [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d
    CopyForEachLegal {
        of: Objects,
        among: &'static Objects,
    },
    /// "Copy [target spell] for each other permanent or player the spell could target. Each copy
    /// targets a different one of those permanents and players" ([CR 707.10d]), of a spell that is
    /// one of the ability's targets. You control the copies and choose their order
    /// ([`crate::Purpose::CopyTargetOrder`]), whoever controls the spell. What it targets itself
    /// gets no copy, and neither does a permanent or player that the spell could target and a copy
    /// of yours could not. Radiate.
    ///
    /// [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d
    CopyForEachPermanentOrPlayer(Objects),
    /// "Copy your spells, then your other activated and triggered abilities", those you control,
    /// with new targets if you choose ([CR 707.10]): "To copy a spell, activated ability, or
    /// triggered ability means to put a copy of it onto the stack". Both groups are read before
    /// any copy is made, and the ability that says this is in neither. The copies of the
    /// abilities go on the stack over those of the spells, and you order each group's
    /// ([`crate::Purpose::CopyOrder`]). [`Objects::Those`] is then the copies of the spells.
    /// Ulalek, Fused Atrocity.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    CopyControlledExceptSelf,
    /// Exile each other spell, then counter every counterable ability on the stack
    /// ([CR 701.6a]): "To counter a spell or ability means to cancel it, removing it from the
    /// stack." A spell that can't be countered is exiled all the same, the resolving spell stays,
    /// and an ability that triggers on an exile goes on the stack afterwards. Summary Dismissal.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    ExileOtherSpellsAndCounterAbilities,
    /// "Double the value of X", of the spell its ability's trigger recorded
    /// ([`Objects::TriggeredOn`]), as Unbound Flourishing says of a permanent spell. While a
    /// spell is on the stack, every X of it has its announced value ([CR 107.3a]): "While a spell
    /// is on the stack, any X in its mana cost or in any alternative cost or additional cost it
    /// has equals the announced value." So its mana value, its own abilities that read X and the
    /// permanent it becomes ([CR 107.3m]) all read the new value from then on. What was paid for
    /// it and its targets stay as they were. Nothing happens to a spell that has left the stack.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    DoubleX(Objects),
    /// "Have the value of X become [value]", of the spell or activated ability its ability's
    /// trigger recorded ([`Objects::TriggeredOn`]), as Glava, Five-Advents Mage says. While a
    /// spell or activated ability is on the stack, every X of it has its announced value
    /// ([CR 107.3a], [CR 107.3b]), so setting it changes what its own effects, its mana value,
    /// and the permanent it becomes ([CR 107.3m]) read from then on. What was paid for it and its
    /// targets stay as they were. Nothing happens if the spell or ability has left the stack.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 107.3b]: https://yawgatog.com/resources/magic-rules/#R1073b
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    SetX { target: Objects, value: u8 },
    /// "For each spell and ability your opponents control, counter it unless its controller
    /// pays [cost]" (see CR 118.12a). Each opponent in turn order decides which of theirs to
    /// pay for, and then those nobody paid for are countered at once. Whirlwind Denial.
    CounterOpponentsUnlessPaid(ManaCost),
    /// "Counter all spells your opponents control and all abilities your opponents control"
    /// ([CR 701.6a]): "To counter a spell or ability means to cancel it, removing it from the
    /// stack." What can't be countered stays. [`crate::Amount::ThatMany`] is then the number of
    /// spells and abilities countered this way. Glen Elendra's Answer.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    CounterOpposingEntries,
    /// "Counter all abilities [these players] control": the activated and triggered abilities
    /// on the stack that they control, and no spells ([CR 701.6a]). What can't be countered
    /// stays. Kadena's Silencer.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    CounterAbilities(crate::Players),
    /// "Counter [spell]. If [condition], you may copy the spell countered this way. You may
    /// choose new targets for the copy." On a successful counter, check the condition and offer
    /// a copy of the spell as it last existed. No copy is offered of a spell that is no longer
    /// on the stack or can't be countered. The countered card is in its owner's graveyard as the
    /// condition is read, and the resolving spell is not in one yet. The copy has the countered
    /// spell's X, modes, targets and costs paid ([CR 707.10]): "A copy of a spell or ability
    /// copies both the characteristics of the spell or ability and all decisions made for it,
    /// including modes, targets, the value of X, and additional or alternative costs." Psychic
    /// Rebuttal.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    CounterThenMayCopy {
        spell: Objects,
        condition: &'static Condition,
    },
    /// "Counter [spell]. If that spell is countered this way, put that card on your choice of
    /// the top or bottom of its owner's library instead of into that player's graveyard." The
    /// controller of this effect chooses, not the spell's owner. Hinder.
    CounterToLibraryEnd(Objects),
    /// "Counter [spell]. If that spell is countered this way, put it on the bottom of its owner's
    /// library instead of into that player's graveyard." Spell Crumple.
    CounterToLibraryBottom(Objects),
    /// "Counter [spell]. If [a spell of one of these types] is countered this way, put that card
    /// onto the battlefield under your control instead of into its owner's graveyard"
    /// ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." Only a
    /// successful counter moves the card, and a copy of a spell has no card to move. Desertion.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    CounterOntoBattlefield(Objects, Types),
    /// "You may choose any number of other creatures that spell could target and pay [cost] for
    /// each of those creatures. If you do, for each of those creatures, copy that spell. The copy
    /// targets that creature" ([CR 707.10d]), of the spell the ability triggered on. The payment
    /// is for all of them at once ([CR 608.2g]): "If an effect gives a player the option to pay
    /// mana, they may activate mana abilities before taking that action." Feather, Radiant
    /// Arbiter.
    ///
    /// [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d
    /// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
    CopyForPaidTargets(ManaCost),
    /// "For each other opponent, choose that player or a permanent they control, copy that spell,
    /// and the copy targets the chosen player or permanent" ([CR 707.10c]), of the spell the
    /// ability triggered on. The opponents left out are those whom the spell targets or who
    /// control a permanent it targets. Only what the copy could target is offered. A choice that
    /// it couldn't target makes no copy, so where an opponent has one, choosing nothing stands
    /// for it. You put the copies on the stack in the order you choose
    /// ([`crate::Purpose::CopyTargetOrder`]). Zevlor, Elturel Exile.
    ///
    /// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
    CopyForOtherOpponents,
    /// Choose any number of other spells and abilities to retarget: "you may choose new targets for
    /// any number of other spells and/or abilities" ([CR 115.7d]): "the player may leave any
    /// number of the targets unchanged, even if those targets would be illegal." The ability's
    /// controller picks among those whose targets could change, whoever controls them, and then
    /// each picked is changed in that order as [`TargetChange::ChooseNew`] says. The resolving
    /// spell or ability is not one of them. None of them is targeted. Boltbender.
    ///
    /// [CR 115.7d]: https://yawgatog.com/resources/magic-rules/#R1157d
    RetargetAnyOthers,
    /// "Each player reveals the top card of their library. The player who reveals the card with the
    /// greatest mana value may change the target or targets. If two or more cards are tied for
    /// greatest, the target or targets remain unchanged." The targets are those of the spell or
    /// ability `of`, and that player may leave any of them as it is, as [`TargetChange::ChooseNew`]
    /// says. The spell or ability keeps its controller, who decides what is a legal target. The
    /// cards stay on top. A player with an empty library reveals nothing and can't be that player.
    /// If the spell or ability has left the stack, the cards are revealed all the same. Changing
    /// targets this way triggers no [`crate::TriggerEvent::ChoosesTargets`] ability of the
    /// permanents that `silent` accepts. Psychic Battle.
    RetargetByGreatestReveal {
        of: Objects,
        silent: &'static Filter,
    },
    /// "[Spell]'s controller exiles it with [count] [kind] counters on it", of one target spell,
    /// keeping every choice made for it for [`StackEffect::PutRemembered`]. The spell is not
    /// countered, so one that can't be countered leaves too. A copy of a spell ceases to exist (see
    /// CR 111.6), and nothing is kept of it. [`Objects::ExiledThisWay`] is then the card, which a
    /// delayed ability carries beside the spell's controller
    /// ([`crate::effect::build::delay_with_player`]). What is kept ends as the card leaves exile.
    /// Ertai's Meddling.
    ExileRemembered {
        spell: Objects,
        kind: CounterKind,
        count: &'static Amount,
    },
    /// "[Player] puts [card] onto the stack as a copy of the original spell", of a card that
    /// [`StackEffect::ExileRemembered`] exiled and that is still in exile ([CR 707.10]): "A copy of a
    /// spell or ability copies both the characteristics of the spell or ability and all decisions
    /// made for it, including modes, targets, the value of X, and additional or alternative costs."
    /// The card itself is the spell. It is not cast, so nothing that triggers on a cast does, no cost
    /// is paid and no new target is chosen, and the player controls it. Ertai's Meddling.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    PutRemembered { card: Objects, player: Players },
}

impl StackEffect {
    /// What [`StackEffect::CopyForPaidTargets`] chooses among: the creatures other than the
    /// ability's source. Those the spell could not target are left out as it resolves.
    pub const PAID_COPY_AMONG: Objects =
        Objects::Other(&const { permanents(Filter::Types(Types::CREATURE)) });

    /// Whether carrying this out may put a permanent onto the battlefield
    /// ([`crate::Effect::enters_itself`]). Exhaustive, so that a new instruction says which.
    pub(crate) const fn enters_itself(self) -> bool {
        match self {
            StackEffect::CounterOntoBattlefield(..) => true,
            StackEffect::Ward
            | StackEffect::ChangeTargets { .. }
            | StackEffect::GainControl { .. }
            | StackEffect::GainsRebound(_)
            | StackEffect::PlotAsResolves(_)
            | StackEffect::ExileAndReturnAtEndStep(_)
            | StackEffect::ExileOnResolveWith(..)
            | StackEffect::SuspendAsResolves(..)
            | StackEffect::MayExileLinkedAsResolves(_)
            | StackEffect::CopyTargeting { .. }
            | StackEffect::CopyForEachLegal { .. }
            | StackEffect::CopyForEachPermanentOrPlayer(_)
            | StackEffect::CopyControlledExceptSelf
            | StackEffect::ExileOtherSpellsAndCounterAbilities
            | StackEffect::DoubleX(_)
            | StackEffect::SetX { .. }
            | StackEffect::CounterOpponentsUnlessPaid(_)
            | StackEffect::CounterOpposingEntries
            | StackEffect::CounterAbilities(_)
            | StackEffect::CounterThenMayCopy { .. }
            | StackEffect::CounterToLibraryEnd(_)
            | StackEffect::CounterToLibraryBottom(_)
            | StackEffect::CopyForPaidTargets(_)
            | StackEffect::CopyForOtherOpponents
            | StackEffect::RetargetAnyOthers
            | StackEffect::RetargetByGreatestReveal { .. }
            | StackEffect::ExileRemembered { .. }
            | StackEffect::PutRemembered { .. } => false,
        }
    }
}

impl Ability {
    /// The delayed ability [`StackEffect::ExileAndReturnAtEndStep`] creates: "return it to your
    /// hand at the beginning of the next end step" (see CR 603.7). It carries the exiled card.
    pub const fn exiled_spell_return() -> Ability {
        Ability::triggered(&const { Trigger::step(TurnStep::End, Players::EachPlayer).next() })
            .effect(&const { return_to_hand(Objects::Carried) })
    }
}

/// How [`StackEffect::ChangeTargets`] changes the targets of a spell or ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetChange {
    /// "Change the target of [spell]" (see CR 115.7a), as Misdirection, Bolt Bend and Shunt
    /// say of a spell or ability with a single target: every target must be changed to
    /// another legal target, and if any can't be, none is.
    ChangeTheTarget,
    /// "Change the target of [spell] ... The new target must be a player" (see CR 115.7a):
    /// as [`TargetChange::ChangeTheTarget`], of a spell that targets only a player, but the new
    /// target is another player, never a planeswalker, a battle or anything else. Rebound.
    ChangeTheTargetToPlayer,
    /// "Change the targets of [spell]" (see CR 115.7a), as Goblin Flectomancer says of a spell
    /// with any number of targets: every target is changed to a different legal target, or none
    /// is. A spell without targets is left as it is.
    ChangeEveryTarget,
    /// "You may choose new targets for [spell]" (see CR 115.7d), as Swerve, Imp's Mischief and
    /// Deflecting Swat say: each target may be left as it is, even an illegal one, or changed
    /// to a legal one.
    ChooseNew,
    /// "[These players] may choose new targets for it" (see CR 115.7d): as
    /// [`TargetChange::ChooseNew`], but the player named chooses, as the spell's new controller
    /// does after Sudden Substitution exchanges it.
    ChooseNewBy(crate::Players),
    /// "Change a target of [spell] to [object]" (see CR 115.7b), as Spellskite and Mizzium
    /// Meddler say of themselves: one target that can legally become the object does; if
    /// none can, nothing changes.
    ChangeOneTo(Objects),
    /// "Change the target of [spell] to [object]" (see CR 115.7a), as Muck Drubb says of a
    /// spell that targets only a single creature: every target changes to the object, or none
    /// does if the object is gone or can't legally be every target.
    ChangeAllTo(Objects),
    /// "Reselect the targets [of spell] at random. The new targets can't be [what `excluding`
    /// accepts]": each target in turn gets one drawn uniformly from the legal targets for it that
    /// `excluding` doesn't accept, which may be the one it has ([CR 115.7]). A target with no such
    /// candidate stays as it is. [`Filter::Whose`] excludes those players too, and otherwise the
    /// filter is read of permanents alone. Chef's Kiss.
    ///
    /// [CR 115.7]: https://yawgatog.com/resources/magic-rules/#R1157
    ReselectAtRandomExcluding(&'static Filter),
    /// "If [spell] has only one target and that target is a creature, change that spell's
    /// target to another creature" (see CR 115.7a), as Meddle says. Both are asked as the
    /// ability resolves. One creature chosen for every instance of "target" is one target (see
    /// CR 115.9c). With `must_target_this`, the creature the spell targets must be this one, as
    /// Quicksilver Dragon says of itself. With no other legal creature nothing changes.
    ChangeSingleTargetToAnotherCreature { must_target_this: bool },
    /// "Reselect its target at random" (see CR 115.7): each target in turn gets one drawn
    /// uniformly from all the legal targets for it, which may be the one it has. A target with no
    /// legal candidate stays as it is. Grip of Chaos.
    ReselectAtRandom,
}
