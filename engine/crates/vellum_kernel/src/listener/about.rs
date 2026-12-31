//! What a trigger's event happens to: the permanent with the ability, others that a filter
//! accepts, or nothing.
//!
//! Implements: none. Classifies the triggers that the engine can match.

use super::Unmatched;
use super::classified::ClassifiedTrigger;
use super::classify::{AttackTrigger, DamageTrigger, EntersTrigger, Toward};
use vellum_card::{Act, Acts, DamageTaker, Subject, Trigger, ZoneSet};

/// What a kind of event is about, as the engine matches it.
pub(super) enum About {
    /// One object, matched only as the object the ability is on.
    This,
    /// One object or a set of them, matched by a filter.
    Filtered,
    /// One object, matched either way: an ability that looks back in time at the
    /// permanents leaving the battlefield sees each of them, its own permanent among them,
    /// and an ability that triggers on a permanent entering sees each one that enters, its
    /// own permanent or another its filter accepts, as "Whenever a land you control enters"
    /// does.
    Either,
    /// No object.
    Nothing,
}

/// What the trigger's event happens to, and whether it names a player.
#[allow(
    clippy::too_many_lines,
    reason = "every kind of trigger is classified explicitly"
)]
pub(super) fn watched(
    classified: ClassifiedTrigger,
    trigger: &Trigger,
    zones: ZoneSet,
) -> Result<(About, bool), Unmatched> {
    Ok(match classified {
        ClassifiedTrigger::Enters(EntersTrigger::Enters | EntersTrigger::EntersFrom(_) | EntersTrigger::EntersFromOrCastFrom(_) | EntersTrigger::EntersUntapped | EntersTrigger::EntersUnplayed | EntersTrigger::EntersFromOutsideHand | EntersTrigger::EntersCounting(_) | EntersTrigger::EntersTransformed | EntersTrigger::EntersAttacking | EntersTrigger::EntersAttached(_))
        // The permanent tapped or untapped, any player's.
        | ClassifiedTrigger::Tapped
        | ClassifiedTrigger::TappedNotAttacking
        | ClassifiedTrigger::Untapped
        // The creature that trained or evolved.
        | ClassifiedTrigger::Trains
        | ClassifiedTrigger::Evolves
        // The creature whose mentor ability resolved.
        | ClassifiedTrigger::Mentors
        // The permanent that phased in, any player's.
        | ClassifiedTrigger::PhasesIn
        // The permanents that phase out together, any player's, or "this" among them.
        | ClassifiedTrigger::PhasesOut
        // The permanent that became renowned or fought, any player's.
        | ClassifiedTrigger::BecomesRenowned
        | ClassifiedTrigger::Fights
        // The attachment: "this Equipment", or one the filter accepts.
        | ClassifiedTrigger::BecomesAttached { .. }
        | ClassifiedTrigger::BecomesUnattached
        // The source, of all the damage it deals at one time.
        | ClassifiedTrigger::DealsTotal
        // The permanent dealt the damage.
        | ClassifiedTrigger::DealtDamageAtLeast(_)
        // The permanent as it is after it transformed: into the face with the ability for "this".
        | ClassifiedTrigger::Transformed
        // The permanent whose mana ability resolved.
        | ClassifiedTrigger::ManaAbilityResolved
        // The creature that blocks: each is an event of its own ("whenever a creature blocks").
        | ClassifiedTrigger::Block
        // Each blocking pair is an event of its own, so a filter may say which attacker.
        | ClassifiedTrigger::Blocked(_) => (About::Either, false),
        // The player who controls the permanent as it leaves: of "one or more" of them, and of the
        // one a delayed ability carries, "when it dies under your control this turn".
        ClassifiedTrigger::Dies
        | ClassifiedTrigger::DestroyedByOpponent
        | ClassifiedTrigger::Destroyed
        | ClassifiedTrigger::Leaves
        | ClassifiedTrigger::DiesOrExiled
        | ClassifiedTrigger::DiesOrPutIntoCommandZone
        | ClassifiedTrigger::LeavesWithoutDying
        | ClassifiedTrigger::ReturnedToHand => (
            About::Either,
            trigger.batched || matches!(trigger.subject, Subject::Carried(_)),
        ),
        // The permanents tapped, or the permanents dealt excess damage, any player's.
        ClassifiedTrigger::TappedTogether | ClassifiedTrigger::ExcessDamage { .. }
        // The source of the damage, one the filter accepts, and any player's permanent or player.
        | ClassifiedTrigger::Damage(DamageTrigger::Source { to: Toward::Each, .. })
        // The permanent whose own ability triggered as it entered, any player's.
        | ClassifiedTrigger::Enters(EntersTrigger::OwnAbilityTriggers)
        | ClassifiedTrigger::Attack(AttackTrigger::AbilityTriggers) => (About::Filtered, false),
        ClassifiedTrigger::Attack(AttackTrigger::Attacks | AttackTrigger::AttacksBattle)
        | ClassifiedTrigger::LastCounterRemoved(_)
        | ClassifiedTrigger::CountersRemoved(_)
        // The source; under a permanent recipient, the permanent dealt the damage.
        | ClassifiedTrigger::Damage(DamageTrigger::Source {
            to: Toward::Anything | Toward::Permanent,
            ..
        })
        | ClassifiedTrigger::ClassLevel(_)
        | ClassifiedTrigger::BecomesMonstrous
        // The permanent exiled, whose controller activates the craft ability.
        | ClassifiedTrigger::ExiledToCraft
        // The card in exile with the ability, whoever made it plotted.
        | ClassifiedTrigger::BecomesPlotted
        // The face with the ability is the one up after the event, so only "this" is matched.
        | ClassifiedTrigger::Enters(EntersTrigger::EntersOrTransforms) => (About::This, false),
        // A land played enters the battlefield (see CR 305.1): the matcher reads why it moved.
        ClassifiedTrigger::Enters(EntersTrigger::PlaysLand)
        | ClassifiedTrigger::Attack(AttackTrigger::PlayerAttacks(_))
        | ClassifiedTrigger::Tokens
        | ClassifiedTrigger::Cast(_)
        | ClassifiedTrigger::Discard
        // The cards discarded together, and the player who discarded them.
        | ClassifiedTrigger::DiscardBatch
        | ClassifiedTrigger::DiscardedByOpponentBatch
        | ClassifiedTrigger::CombatDamageBatch { .. }
        | ClassifiedTrigger::CombatDamageToPlayersTogether
        | ClassifiedTrigger::OpponentsHitTogether
        // The spell cast or copied, and its caster or copier.
        | ClassifiedTrigger::CastOrCopy
        | ClassifiedTrigger::Copy
        // The permanents untapped, and the player who untapped them.
        | ClassifiedTrigger::UntappedInStep
        // The cards put into exile together, and whose library or graveyard they left.
        | ClassifiedTrigger::PutIntoExile { .. }
        | ClassifiedTrigger::ExiledFromLibrary { .. }
        // The cards of a hand and the permanents exiled together.
        | ClassifiedTrigger::ExiledFromHandOrByYou
        // The cards put into a library or the command zone, and who owns them.
        | ClassifiedTrigger::PutIntoLibrary
        | ClassifiedTrigger::PutIntoCommandZone
        // The land or the spell, and who played it.
        | ClassifiedTrigger::PlaysFrom { .. }
        // The card played, and who played it.
        | ClassifiedTrigger::PlaysExiledWithThis
        | ClassifiedTrigger::PlaysThisWay => (About::Filtered, true),
        // The permanent whose loyalty ability is activated, and the player who activates it.
        ClassifiedTrigger::Acted(acts) if acts == Acts::of(Act::ActivatesLoyalty) => {
            (About::Filtered, true)
        }
        // The cards milled, and the player who milled them.
        ClassifiedTrigger::Acted(acts) if acts.is_only(Act::Milled) => (About::Filtered, true),
        // The player who acts.
        ClassifiedTrigger::Acted(acts) if acts.of_players() => (About::Nothing, true),
        // Nobody acts as day and night change.
        ClassifiedTrigger::Acted(acts) if acts.has(Act::DayNightChanges) => (About::Nothing, false),
        // The permanent sacrificed, this one or any the filter accepts, and the player who
        // sacrificed it: it is matched as it leaves, looking back (see CR 603.10a), as "dies".
        ClassifiedTrigger::Sacrificed
        | ClassifiedTrigger::Damage(
            DamageTrigger::Source {
                to: Toward::Player | Toward::PlayerOrPlaneswalker | Toward::PlayerOrBattle,
                ..
            },
        )
        | ClassifiedTrigger::PutIntoGraveyard { .. }
        // The permanent, and its owner.
        | ClassifiedTrigger::PutIntoGraveyardByOpponent
        | ClassifiedTrigger::LeavesGraveyard { .. }
        | ClassifiedTrigger::Targeted(_)
        // The exploiting creature, and the exploit ability's controller.
        | ClassifiedTrigger::Exploits
        // The mutated creature and its controller.
        | ClassifiedTrigger::Mutated
        // The cycled card, "this card" or another, and the cycler.
        | ClassifiedTrigger::Cycled
        // The creature declared, "this creature", "equipped creature" or the one a filter
        // accepts when it attacks alone, and the attacking player.
        | ClassifiedTrigger::Attack(AttackTrigger::AttacksWith(_))
        // The creature that crews or saddles, or the Vehicle or Mount crewed or saddled, and
        // the player who activated the crew or saddle ability.
        | ClassifiedTrigger::Acted(_)
        // The permanent tapped for mana and the player who activated the mana ability.
        | ClassifiedTrigger::TappedForMana
        // The permanent tapped, and the player who tapped it.
        | ClassifiedTrigger::Taps
        // The permanent, and the player who gained control of it.
        | ClassifiedTrigger::ControlChanged { .. }
        // The Room, and the player who unlocked its door.
        | ClassifiedTrigger::DoorUnlocked { .. }
        // The permanent counters are put on, and the player who puts them.
        | ClassifiedTrigger::CountersPut(_)
        | ClassifiedTrigger::CounterThreshold { .. }
        // The permanent, or none for a player, and the player who puts them.
        | ClassifiedTrigger::CountersPutAnywhere
        // The permanent turned face up, and the player who turned it.
        | ClassifiedTrigger::TurnedFaceUp
        // The Attraction, and the player who opened it or rolled to visit it.
        | ClassifiedTrigger::OpenedAttraction
        | ClassifiedTrigger::Visited
        | ClassifiedTrigger::ClaimedPrize
        // The permanent, and the player who put it onto the battlefield.
        | ClassifiedTrigger::Enters(EntersTrigger::PutOntoBattlefieldBy) => (About::Either, true),
        // The player who spent mana to cast a spell and crossed the expend threshold.
        ClassifiedTrigger::Expended(_)
        // The player who cast the spell or activated the ability.
        | ClassifiedTrigger::PaidFrom(_)
        | ClassifiedTrigger::ActivatedSpending(_)
        | ClassifiedTrigger::MillsBatch
        | ClassifiedTrigger::Step(_)
        | ClassifiedTrigger::Draw(_)
        | ClassifiedTrigger::DesignationTaken(_)
        | ClassifiedTrigger::LifeGained
        | ClassifiedTrigger::LifeGainedFromSpell(_)
        | ClassifiedTrigger::LifeLost
        | ClassifiedTrigger::LifeLostExactly(_)
        | ClassifiedTrigger::LifeLostToEffect { .. }
        | ClassifiedTrigger::OpponentsLostLifeTogether
        | ClassifiedTrigger::PlayerLost
        // The player who got the counters.
        | ClassifiedTrigger::CountersGotten(_)
        // The player whose spell or ability targets the ability's controller.
        | ClassifiedTrigger::YouTargeted { .. }
        | ClassifiedTrigger::PutOntoStack
        // The player who chose the targets.
        | ClassifiedTrigger::ChoosesTargets
        // The criminal.
        | ClassifiedTrigger::Crime
        // The player the Ring tempted.
        | ClassifiedTrigger::RingTempted
        | ClassifiedTrigger::RingBearerChosen
        // The player who rolled the dice.
        | ClassifiedTrigger::RolledDice
        | ClassifiedTrigger::DiceKept
        | ClassifiedTrigger::VisitRoll
        | ClassifiedTrigger::NaturalMaximum
        | ClassifiedTrigger::RolledNatural(_)
        | ClassifiedTrigger::RolledValue(_)
        | ClassifiedTrigger::RolledDieInRange { .. }
        | ClassifiedTrigger::RolledNthDie(_)
        | ClassifiedTrigger::RollsDie
        | ClassifiedTrigger::RolledAtLeast(_)
        // The player who won or lost the flip.
        | ClassifiedTrigger::FlipWon
        | ClassifiedTrigger::FlipLost
        // The controller of the Saga whose final chapter ability resolved.
        | ClassifiedTrigger::FinalSagaChapter
        | ClassifiedTrigger::Enters(EntersTrigger::FinalChapterTriggers) => (About::Nothing, true),
        // Every voter together: the ability reads the votes it carries.
        ClassifiedTrigger::VotingFinished
        // An ability triggered as a permanent entered, and nothing says which permanent.
        | ClassifiedTrigger::Enters(EntersTrigger::AbilityTriggers)
        // The player, whom the event itself names.
        | ClassifiedTrigger::DamagePrevented(_)
        | ClassifiedTrigger::State(_)
        | ClassifiedTrigger::PermanentState { .. } => (About::Nothing, false),
        // The permanent dealt damage, any player's; the player dealt damage; the source that
        // dealt damage to the player, or to the player or a permanent of theirs, or to one or more
        // players. A trigger on each
        // source that damages a permanent is about that permanent.
        ClassifiedTrigger::DealtDamage { to, .. } => match to {
            DamageTaker::Permanent | DamageTaker::PermanentBySource => (About::Either, false),
            DamageTaker::Player | DamageTaker::PlayerOrPlaneswalker => (About::Nothing, true),
            DamageTaker::PlayerBySource
            | DamageTaker::PlayerOrPermanentBySource
            | DamageTaker::PlayersByController => (About::Filtered, true),
        },
        ClassifiedTrigger::Chapter { .. } if zones == ZoneSet::BATTLEFIELD => (About::This, false),
        ClassifiedTrigger::Chapter { .. } => return Err(Unmatched::Zone),
        // "Causes you to discard a card": any card the filter accepts, heard by a permanent.
        ClassifiedTrigger::DiscardedByOpponent
            if !trigger.delayed && !matches!(trigger.subject, Subject::This) =>
        {
            (About::Filtered, true)
        }
        // The card with the ability, where its discard put it, and the player who discarded it.
        ClassifiedTrigger::DiscardedByOpponent
        | ClassifiedTrigger::Attack(
            AttackTrigger::AttacksWithOther(_) | AttackTrigger::AttacksWithAtLeast(..),
        ) => (About::This, true),
    })
}
