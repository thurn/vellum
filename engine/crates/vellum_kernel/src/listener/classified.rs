//! Every kind of event that an indexed trigger waits for, as [`super::classify`] finds it.
//!
//! Implements: none. Groups trigger events by listener kind.

use vellum_card::{
    Acts, Condition, CounterKind, DamageTaker, Dealing, Draws, Filter, PlayerDesignation, Players,
    ZoneSet,
};

use super::classify::{
    AttackTrigger, BlockedTrigger, CastTrigger, DamageTrigger, EntersTrigger, StepTrigger,
    TargetedTrigger,
};

/// A [`TriggerEvent`] grouped under the single [`EventKind`] that indexes it.
///
/// Triggers that wait for no game event return `Err(`[`EventlessTrigger`]`)` from
/// [`Self::classify`].
#[derive(Clone, Copy, Debug)]
pub enum ClassifiedTrigger {
    Enters(EntersTrigger),
    Attack(AttackTrigger),
    Block,
    Damage(DamageTrigger),
    Step(StepTrigger),
    Tokens,
    Cast(CastTrigger),
    /// A player discards a card ([`TriggerEvent::Discards`], per card).
    Discard,
    /// A player discards one or more cards ([`TriggerEvent::Discards`], batched).
    DiscardBatch,
    PutIntoGraveyard {
        from: ZoneSet,
    },
    /// A card leaves a graveyard, only for a hand with `to_hand`
    /// ([`TriggerEvent::ReturnedFromGraveyardToHand`]).
    LeavesGraveyard {
        to_hand: bool,
    },
    /// Cards, or permanents and cards, go to exile from the zones of the set
    /// ([`TriggerEvent::PutIntoExile`], [`TriggerEvent::PermanentOrCardPutIntoExile`]).
    PutIntoExile {
        from: ZoneSet,
    },
    Draw(Draws),
    Targeted(TargetedTrigger),
    /// The ability's controller becomes the target of a spell or ability
    /// ([`TriggerEvent::YouBecomeTargetOfSpellOrAbility`]), or of a spell alone
    /// ([`TriggerEvent::YouBecomeTargetOfSpell`]).
    YouTargeted {
        spell_only: bool,
    },
    /// A spell or ability is put onto the stack ([`TriggerEvent::PutOntoStack`]). It is indexed
    /// with what becomes a target, since both are matched once the targets are chosen.
    PutOntoStack,
    /// A player chooses the targets of a spell or ability, or new ones
    /// ([`TriggerEvent::ChoosesTargets`]). It is indexed with what becomes a target.
    ChoosesTargets,
    Mutated,
    TurnedFaceUp,
    ClassLevel(u8),
    BecomesMonstrous,
    BecomesPlotted,
    DiscardedByOpponent,
    /// An opponent's spell or ability causes a player to discard cards
    /// ([`TriggerEvent::DiscardedByOpponent`], batched).
    DiscardedByOpponentBatch,
    FinalSagaChapter,
    PhasesIn,
    /// [`TriggerEvent::PhasesOut`], indexed as [`Self::PhasesIn`] is.
    PhasesOut,
    BecomesRenowned,
    Fights,
    DestroyedByOpponent,
    /// A permanent destroyed, whatever destroyed it.
    Destroyed,
    /// A spell or ability an opponent controls puts a permanent into a graveyard
    /// ([`TriggerEvent::PutIntoGraveyardByOpponent`]).
    PutIntoGraveyardByOpponent,
    /// A card moved to a library from another zone ([`TriggerEvent::PutIntoLibrary`]).
    PutIntoLibrary,
    /// A card moved to the command zone from another zone ([`TriggerEvent::PutIntoCommandZone`]).
    /// It is indexed as [`Self::PutIntoLibrary`] is, and matched at the same step of a move.
    PutIntoCommandZone,
    /// A spell or ability that one of these players controls causes cards to be exiled from a
    /// library ([`TriggerEvent::ExiledFromLibrary`]). It is indexed as [`Self::PutIntoExile`] is.
    ExiledFromLibrary {
        by: Players,
    },
    /// Cards are put into exile from a player's hand, or a spell or ability they control exiles
    /// permanents ([`TriggerEvent::ExiledFromHandOrByYou`]). It is indexed as
    /// [`Self::PutIntoExile`] is.
    ExiledFromHandOrByYou,
    /// The subject player milled at least one card in this instruction
    /// ([`TriggerEvent::MillsBatch`]).
    MillsBatch,
    /// Players finished a vote ([`TriggerEvent::VotingFinished`]).
    VotingFinished,
    /// "Whenever [a player] open an Attraction" ([`TriggerEvent::OpenedAttraction`]).
    OpenedAttraction,
    /// "Visit — ", or "whenever [a player] visit an Attraction" ([`TriggerEvent::Visited`]).
    Visited,
    /// "Whenever [a player] roll to visit your Attractions" ([`TriggerEvent::VisitRoll`]).
    VisitRoll,
    /// "Whenever [a player] claim the prize of an Attraction" ([`TriggerEvent::ClaimedPrize`]).
    ClaimedPrize,
    DesignationTaken(PlayerDesignation),
    /// [`TriggerEvent::CombatDamageBatch`], or with `battles`
    /// [`TriggerEvent::CombatDamageBatchOrBattle`].
    CombatDamageBatch {
        battles: bool,
    },
    /// [`TriggerEvent::CombatDamageToPlayersTogether`].
    CombatDamageToPlayersTogether,
    /// [`TriggerEvent::OpponentsHitTogether`].
    OpponentsHitTogether,
    /// "Deals N or more damage" or "deals damage to one or more creatures": what a source deals at
    /// one time. The rules' matcher reads how much, and to what, from the trigger.
    DealsTotal,
    Dies,
    Leaves,
    /// A permanent goes to a graveyard or to exile ([`TriggerEvent::DiesOrExiled`]). It is
    /// indexed under departures, and the rules' matcher asks where the permanent goes.
    DiesOrExiled,
    /// A permanent goes to a graveyard or to the command zone
    /// ([`TriggerEvent::DiesOrPutIntoCommandZone`]). It is indexed under departures, and the
    /// rules' matcher asks where the permanent goes.
    DiesOrPutIntoCommandZone,
    /// A permanent leaves the battlefield for any zone but a graveyard
    /// ([`TriggerEvent::LeavesWithoutDying`]). It is indexed under departures, and the rules'
    /// matcher asks where the permanent goes.
    LeavesWithoutDying,
    /// A permanent goes to a hand ([`TriggerEvent::ReturnedToHand`]). It is indexed under
    /// departures, and the rules' matcher asks where the permanent goes.
    ReturnedToHand,
    /// A permanent is exiled while its controller activates a craft ability
    /// ([`TriggerEvent::ExiledToCraft`]).
    ExiledToCraft,
    State(&'static Condition),
    PermanentState {
        filter: &'static vellum_card::Filter,
        condition: &'static Condition,
    },
    Chapter {
        first: u8,
        last: u8,
    },
    Blocked(BlockedTrigger),
    /// The last counter of this kind is removed ([`TriggerEvent::LastCounterRemoved`]).
    LastCounterRemoved(CounterKind),
    /// Any number of counters of this kind are removed ([`TriggerEvent::CountersRemoved`]).
    CountersRemoved(CounterKind),
    /// A permanent or player is dealt damage, or a source deals damage to a player, seen from
    /// the recipient ([`TriggerEvent::IsDealtDamage`]).
    DealtDamage {
        to: DamageTaker,
        dealing: Dealing,
    },
    /// A permanent is dealt at least this much damage at one time
    /// ([`TriggerEvent::IsDealtDamageAtLeast`]).
    DealtDamageAtLeast(u8),
    /// A creature trains ([`TriggerEvent::Trains`]). It is indexed under counters put, because a
    /// training ability that puts one makes it trigger, but the counters alone do not.
    Trains,
    /// A creature evolves ([`TriggerEvent::Evolves`]), indexed as [`ClassifiedTrigger::Trains`] is.
    Evolves,
    /// A creature mentors another ([`TriggerEvent::Mentors`]), indexed as
    /// [`ClassifiedTrigger::Trains`] is.
    Mentors,
    /// A creature exploits a creature ([`TriggerEvent::Exploits`]). It is indexed under
    /// sacrifices, so that only a game with a listener for them finds its listeners, but no
    /// game event matches it: an exploit ability that sacrificed a creature makes it trigger.
    Exploits,
    /// A card exiled with the source is played ([`TriggerEvent::PlaysExiledWithThis`]). No
    /// event matches it: the rules queue it as the card is played.
    PlaysExiledWithThis,
    /// A card is played under a permission of the source ([`TriggerEvent::PlaysThisWay`]). No
    /// event matches it either.
    PlaysThisWay,
    /// A permanent becomes tapped ([`TriggerEvent::BecomesTapped`]), classified from a tap by
    /// [`crate::event::Event::matched_secondary`].
    Tapped,
    /// A permanent becomes tapped, but not by being declared as an attacker
    /// ([`TriggerEvent::BecomesTappedNotAttacking`]). It is indexed as [`Self::Tapped`] is.
    TappedNotAttacking,
    /// A player taps a permanent ([`TriggerEvent::Taps`]), "one or more" of them or each. It is
    /// indexed as [`Self::Tapped`] is: the same tap makes both trigger.
    Taps,
    /// "One or more" permanents become tapped: [`TriggerEvent::BecomesTapped`], batched.
    TappedTogether,
    /// Permanents are dealt excess damage: noncombat damage
    /// ([`TriggerEvent::DealtExcessNoncombatDamage`]), or combat damage as well
    /// ([`TriggerEvent::DealtExcessDamage`]).
    ExcessDamage {
        combat_too: bool,
    },
    /// Damage to one of these players is prevented ([`TriggerEvent::DamagePreventedTo`]).
    DamagePrevented(Players),
    /// A player untaps permanents in their untap step ([`TriggerEvent::UntapsInUntapStep`]).
    UntappedInStep,
    /// An attachment comes off a permanent ([`TriggerEvent::BecomesUnattached`]).
    BecomesUnattached,
    /// A permanent becomes untapped ([`TriggerEvent::BecomesUntapped`]).
    Untapped,
    /// A player sacrifices a permanent ([`TriggerEvent::Sacrifices`]), or does while casting a spell
    /// ([`TriggerEvent::SacrificedWhileCasting`]), matched as the permanent is about to leave the
    /// battlefield (see CR 603.10a).
    Sacrificed,
    /// A player commits a crime ([`TriggerEvent::CommitsCrime`]).
    Crime,
    /// A player casts or copies a spell ([`TriggerEvent::CastsOrCopies`]). It is indexed under
    /// copies, so that a game with no such trigger matches no cast twice; the cast half is
    /// matched from each cast in a game that has one. The spell's filter is the trigger's
    /// subject.
    CastOrCopy,
    /// A player copies a spell ([`TriggerEvent::Copies`]): the copies alone.
    Copy,
    /// A player gains life ([`TriggerEvent::GainsLife`]).
    LifeGained,
    /// A spell the filter accepts causes a player to gain life
    /// ([`TriggerEvent::GainsLifeFromSpell`]).
    LifeGainedFromSpell(&'static Filter),
    /// A player gets counters of this kind ([`TriggerEvent::GetsCounters`]).
    CountersGotten(CounterKind),
    /// The Ring tempts a player ([`TriggerEvent::RingTempts`]).
    RingTempted,
    /// A player rolls one or more dice ([`TriggerEvent::RolledDice`]).
    RolledDice,
    /// The same, for the total of the dice kept ([`TriggerEvent::DiceKept`]).
    DiceKept,
    /// A player rolls a natural `n` ([`TriggerEvent::RolledNatural`]).
    RolledNatural(u8),
    /// A die a player rolls shows its highest face ([`TriggerEvent::NaturalMaximum`]).
    NaturalMaximum,
    /// A player rolls a result of `n` or higher ([`TriggerEvent::RolledAtLeast`]).
    RolledAtLeast(u8),
    /// A player rolls a result of exactly `n` ([`TriggerEvent::RolledValue`]).
    RolledValue(u8),
    /// A player rolls a result from `min` to `max` ([`TriggerEvent::RolledDieInRange`]).
    RolledDieInRange {
        min: i64,
        max: i64,
    },
    /// A player rolls their `n`th die of the turn ([`TriggerEvent::RolledNthDie`]).
    RolledNthDie(u8),
    /// A player rolls a die, each one heard by itself ([`TriggerEvent::RollsDie`]).
    RollsDie,
    /// A player wins a coin flip ([`TriggerEvent::WinsCoinFlip`]).
    FlipWon,
    /// A player loses a coin flip ([`TriggerEvent::LosesCoinFlip`]).
    FlipLost,
    /// A player chooses a creature as their Ring-bearer ([`TriggerEvent::ChoosesRingBearer`]).
    RingBearerChosen,
    /// A player loses life ([`TriggerEvent::LosesLife`]).
    LifeLost,
    /// One or more players each lose exactly this much life ([`TriggerEvent::LosesExactLife`]).
    LifeLostExactly(u8),
    /// A spell or ability that one of these players controls causes a player to lose exactly this
    /// much life ([`Exact::LifeLostToEffect`]). It is indexed as [`Self::LifeLostExactly`] is, so
    /// that like abilities that resolve together lose life one after another.
    LifeLostToEffect {
        by: Players,
        n: u8,
    },
    /// One or more opponents lose life together ([`TriggerEvent::OpponentsLostLifeTogether`]).
    OpponentsLostLifeTogether,
    /// A player loses the game ([`TriggerEvent::PlayerLoses`]).
    PlayerLost,
    /// Counters of a kind, or any with `None`, are put on a permanent
    /// ([`TriggerEvent::CountersPut`]). Whether it triggers once per counter or once per
    /// placement is the trigger's `batched`, and once for all the permanents given counters
    /// together is its event ([`TriggerEvent::CountersPutOnAny`]).
    CountersPut(Option<CounterKind>),
    /// The number of counters of a kind on a permanent reaches this many
    /// ([`TriggerEvent::CounterThreshold`]).
    CounterThreshold {
        kind: CounterKind,
        threshold: u8,
    },
    /// A player puts counters on a permanent or a player
    /// ([`TriggerEvent::CountersPutAnywhere`]). It is indexed under counters put, and the rules
    /// raise those a player gets as an event of that kind too.
    CountersPutAnywhere,
    /// A permanent transforms ([`TriggerEvent::Transforms`]): this one, into the face with the
    /// ability, or any the filter accepts.
    Transformed,
    /// The door with the ability becomes unlocked ([`TriggerEvent::UnlocksDoor`]), or with
    /// `fully` the second door of a Room does ([`TriggerEvent::FullyUnlocksRoom`]).
    DoorUnlocked {
        fully: bool,
    },
    /// A player cycles a card ([`TriggerEvent::Cycles`]): the card itself ("this card"), or
    /// one the subject's filter accepts.
    Cycled,
    /// A player or a permanent performs one of the acts ([`TriggerEvent::Acts`]).
    Acted(Acts),
    /// A player expends N mana casting spells this turn ([`ManaEvent::Expends`]).
    Expended(u8),
    /// A player casts a spell or activates an ability with mana from a permanent of the subtype
    /// ([`ManaEvent::PaidFromSubtype`]).
    PaidFrom(vellum_card::Subtype),
    /// A player activates an ability by spending N or more mana
    /// ([`ManaEvent::ActivatesSpending`]).
    ActivatedSpending(u8),
    /// A player plays a land or casts a spell from one of some zones
    /// ([`TriggerEvent::PlaysFrom`]). It is indexed under a kind of its own, so that a game
    /// with no such trigger matches no cast or entry twice.
    PlaysFrom {
        zones: ZoneSet,
        cards_only: bool,
    },
    /// A player taps a permanent for mana ([`ManaEvent::TappedForMana`]).
    TappedForMana,
    /// A mana ability of a permanent resolves ([`ManaEvent::AbilityResolves`]).
    ManaAbilityResolved,
    /// A permanent comes under another player's control, from one of these players
    /// ([`TriggerEvent::ControlChanges`]).
    ControlChanged {
        from: Players,
    },
    /// An Aura or Equipment becomes attached to a permanent the filter accepts
    /// ([`TriggerEvent::BecomesAttached`]).
    BecomesAttached {
        to: &'static Filter,
        no_greater_mana_value: bool,
    },
}
