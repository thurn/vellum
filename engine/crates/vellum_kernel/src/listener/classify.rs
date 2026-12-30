//! Classifies each [`TriggerEvent`] by the [`EventKind`] it is indexed under.
//!
//! Both [`super::listens_to`] (which indexes triggers in the game table) and the rules' trigger
//! matcher (`vellum_rules`' `stack::trigger`) match on [`ClassifiedTrigger`], so every
//! [`TriggerEvent`] indexed under a given [`EventKind`] is statically tied to that kind's arm.
//!
//! Implements: none. Groups trigger events by listener kind.

use vellum_card::{
    Ability, Acts, Condition, CounterKind, DamageTaker, Dealing, DealtTo, Declared, Draws, Exact,
    Filter, ManaEvent, PlayKind, PlayerDesignation, Players, TriggerEvent, TurnStep, Zone, ZoneSet,
};

use crate::event::EventKind;
use crate::rule_changes::RuleKind;

/// The [`TriggerEvent`] variants indexed under [`EventKind::Enters`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntersTrigger {
    Enters,
    EntersFrom(Zone),
    /// Entered from the zone, or was cast from it ([`TriggerEvent::EntersFromOrCastFrom`]).
    EntersFromOrCastFrom(Zone),
    EntersUntapped,
    /// Entered, and is no land just played ([`TriggerEvent::EntersUnplayed`]).
    EntersUnplayed,
    /// Entered, carrying its counters of the kind ([`TriggerEvent::EntersCounting`]).
    EntersCounting(CounterKind),
    /// Entered attacking ([`TriggerEvent::EntersAttacking`]).
    EntersAttacking,
    PlaysLand,
    /// "Enters or transforms into [this face]": matched against an entry and against a
    /// transform ([`crate::event::Event::Transformed`]).
    EntersOrTransforms,
    /// "A permanent entering causes a triggered ability to trigger"
    /// ([`TriggerEvent::AbilityTriggers`]): matched as that ability is put on the stack, and
    /// never against the entry itself.
    AbilityTriggers,
    /// Entered attached to a permanent the filter accepts ([`TriggerEvent::EntersAttached`]).
    EntersAttached(&'static Filter),
    /// "Enters transformed": with its back face up ([`TriggerEvent::EntersTransformed`]).
    EntersTransformed,
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Attack`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackTrigger {
    Attacks,
    PlayerAttacks(Declared),
    AbilityTriggers,
    AttacksBattle,
    AttacksWith(Declared),
    AttacksWithOther(&'static Filter),
    AttacksWithAtLeast(u8, &'static Filter),
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Damage`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageTrigger {
    /// [`TriggerEvent::DealsDamage`]: which damage it counts, and whom it is dealt to. The
    /// rules' matcher reads the filter of a [`DealtTo::Permanent`] or a [`DealtTo::SoleTarget`]
    /// from the trigger.
    Source { dealing: Dealing, to: Toward },
}

/// Whom a [`DamageTrigger::Source`] trigger's damage is dealt to: [`DealtTo`] without its
/// filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toward {
    Anything,
    Player,
    PlayerOrPlaneswalker,
    PlayerOrBattle,
    Permanent,
    /// A permanent or a player, which the trigger then carries.
    Each,
}

impl Toward {
    const fn of(to: DealtTo) -> Self {
        match to {
            DealtTo::Anything => Self::Anything,
            DealtTo::Player => Self::Player,
            DealtTo::PlayerOrPlaneswalker => Self::PlayerOrPlaneswalker,
            DealtTo::PlayerOrBattle => Self::PlayerOrBattle,
            DealtTo::Permanent(_) | DealtTo::SoleTarget(_) => Self::Permanent,
        }
    }
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepTrigger {
    Step(TurnStep),
    FirstStep(TurnStep),
    MainPhase,
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Cast`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastTrigger {
    Casts,
    CastsFrom(Zone),
    UsingTeamwork,
    /// [`TriggerEvent::PlaysFrom`] of spells alone.
    CastsFromAmong(ZoneSet),
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Targeted`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetedTrigger {
    BecomesTarget,
    BecomesTargetOfSpell,
    BecomesTargetOfSpellPermanent,
    BecomesTargetOfSpellOf(&'static Filter),
    BecomesTargetOfSpellPermanentOf(&'static Filter),
    BecomesTargetOfAbilityOf(&'static Filter),
    /// Matched against all the targets of the ability together, not through the event of each.
    BecomeTargetOfActivatedAbility,
    AbilityTargetingOnly,
    BecomesTargetOfSpellOrAbility,
    BecomesTargetOfBackupAbility,
    /// Also matched when a player becomes a target, which no other entry here is.
    PlayerOrPermanentOfAbility,
}

/// The [`TriggerEvent`] variants indexed under [`EventKind::Blocked`]. `by` is the filter the
/// opposing creature must pass: `None` triggers once per creature, `Some` once for each
/// opposing creature the filter accepts.
#[derive(Clone, Copy, Debug)]
pub enum BlockedTrigger {
    /// "Blocks a [filter] creature": the blocker's side of each pair whose attacker the filter
    /// accepts.
    Blocks {
        what: &'static Filter,
    },
    BecomesBlocked {
        by: Option<&'static Filter>,
    },
    BlocksOrBecomesBlocked {
        by: Option<&'static Filter>,
    },
    /// "Blocks or becomes blocked by one or more creatures": once per creature, about all those on
    /// the other side.
    BlocksOrBecomesBlockedOnce,
    /// "Becomes blocked by [n] or more creatures": once per attacker so blocked.
    BecomesBlockedByAtLeast(u8),
    /// "Attacks and isn't blocked": an attacker no blocker was declared for
    /// ([`crate::event::Event::Unblocked`]).
    Unblocked,
}

/// A [`TriggerEvent`] that is matched outside the listener table or invoked directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventlessTrigger {
    Miracle,
    PutIntoGraveyardByResolving,
    RevealFirstDraw,
    /// The chosen player draws a card with the chosen name ([`TriggerEvent::DrawsChosenName`]).
    DrawsChosenName,
    Reflexive,
    Room,
    ReturnedByThis,
    /// Its cumulative upkeep is paid or isn't.
    CumulativeUpkeep,
}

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
    /// A spell or ability that one of these players controls causes cards to be exiled from a
    /// library ([`TriggerEvent::ExiledFromLibrary`]). It is indexed as [`Self::PutIntoExile`] is.
    ExiledFromLibrary {
        by: Players,
    },
    /// The subject player milled at least one card in this instruction
    /// ([`TriggerEvent::MillsBatch`]).
    MillsBatch,
    /// Players finished a vote ([`TriggerEvent::VotingFinished`]).
    VotingFinished,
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

impl ClassifiedTrigger {
    /// Whether this trigger listens for a coin flip with outcome `won`.
    #[inline]
    pub const fn hears_flip(self, won: bool) -> bool {
        matches!((self, won), (Self::FlipWon, true) | (Self::FlipLost, false))
    }

    /// Classifies `event` under the [`EventKind`] that indexes it, or returns the
    /// [`EventlessTrigger`] kind for triggers invoked directly without an event listener.
    #[inline]
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per event.
    pub const fn classify(event: TriggerEvent) -> Result<Self, EventlessTrigger> {
        Ok(match event {
            TriggerEvent::EntersFrom(zone) => Self::Enters(EntersTrigger::EntersFrom(zone)),
            TriggerEvent::EntersFromOrCastFrom(zone) => {
                Self::Enters(EntersTrigger::EntersFromOrCastFrom(zone))
            }
            TriggerEvent::Enters => Self::Enters(EntersTrigger::Enters),
            TriggerEvent::EntersUntapped => Self::Enters(EntersTrigger::EntersUntapped),
            TriggerEvent::EntersUnplayed => Self::Enters(EntersTrigger::EntersUnplayed),
            TriggerEvent::EntersCounting(kind) => Self::Enters(EntersTrigger::EntersCounting(kind)),
            TriggerEvent::EntersAttacking => Self::Enters(EntersTrigger::EntersAttacking),
            TriggerEvent::EntersAttached(host) => Self::Enters(EntersTrigger::EntersAttached(host)),
            TriggerEvent::PlaysLand => Self::Enters(EntersTrigger::PlaysLand),
            TriggerEvent::Dies
            | TriggerEvent::DiesTotalingPower
            | TriggerEvent::HauntedCreatureDies => Self::Dies,
            TriggerEvent::DiesOrExiled => Self::DiesOrExiled,
            TriggerEvent::Leaves => Self::Leaves,
            TriggerEvent::LeavesWithoutDying => Self::LeavesWithoutDying,
            TriggerEvent::ReturnedToHand => Self::ReturnedToHand,
            TriggerEvent::ExiledToCraft => Self::ExiledToCraft,
            TriggerEvent::Attacks => Self::Attack(AttackTrigger::Attacks),
            TriggerEvent::AttacksBattle => Self::Attack(AttackTrigger::AttacksBattle),
            TriggerEvent::Blocks { what: None } => Self::Block,
            TriggerEvent::Blocks { what: Some(what) } => {
                Self::Blocked(BlockedTrigger::Blocks { what })
            }
            TriggerEvent::AbilityTriggers {
                cause: vellum_card::Cause::Attacking,
            } => Self::Attack(AttackTrigger::AbilityTriggers),
            TriggerEvent::AbilityTriggers {
                cause: vellum_card::Cause::Entering,
            } => Self::Enters(EntersTrigger::AbilityTriggers),
            TriggerEvent::PlayerAttacks(declared) => {
                Self::Attack(AttackTrigger::PlayerAttacks(declared))
            }
            TriggerEvent::AttacksWith(declared) => {
                Self::Attack(AttackTrigger::AttacksWith(declared))
            }
            TriggerEvent::AttacksWithOther(filter) => {
                Self::Attack(AttackTrigger::AttacksWithOther(filter))
            }
            TriggerEvent::AttacksWithAtLeast(n, filter) => {
                Self::Attack(AttackTrigger::AttacksWithAtLeast(n, filter))
            }
            // A source deals one player one amount at one time, so the damage event to that player
            // has all of it. Any other number is of all that the source deals.
            TriggerEvent::DealsDamage {
                at_least: Some(_),
                to:
                    DealtTo::Anything
                    | DealtTo::PlayerOrPlaneswalker
                    | DealtTo::PlayerOrBattle
                    | DealtTo::Permanent(_)
                    | DealtTo::SoleTarget(_),
                ..
            }
            // The damage that some one permanent or player is dealt, once all of it is.
            | TriggerEvent::Exactly(Exact::DamageToAny(_)) => Self::DealsTotal,
            // So too the damage a player is dealt that is exactly a number.
            TriggerEvent::Exactly(Exact::DamageToPlayer(_)) => {
                Self::Damage(DamageTrigger::Source {
                    dealing: Dealing::Any,
                    to: Toward::Player,
                })
            }
            TriggerEvent::Exactly(Exact::DamageToEach(_)) => {
                Self::Damage(DamageTrigger::Source {
                    dealing: Dealing::Any,
                    to: Toward::Each,
                })
            }
            TriggerEvent::Exactly(Exact::LifeLostToEffect { by, n }) => {
                Self::LifeLostToEffect { by, n }
            }
            TriggerEvent::ExiledFromLibrary { by } => Self::ExiledFromLibrary { by },
            TriggerEvent::DealsDamage { dealing, to, .. } => Self::Damage(DamageTrigger::Source {
                dealing,
                to: Toward::of(to),
            }),
            TriggerEvent::TurnedFaceUp => Self::TurnedFaceUp,
            TriggerEvent::Step(step) => Self::Step(StepTrigger::Step(step)),
            TriggerEvent::FirstStep(step) => Self::Step(StepTrigger::FirstStep(step)),
            TriggerEvent::MainPhase => Self::Step(StepTrigger::MainPhase),
            TriggerEvent::CreatesTokens | TriggerEvent::CreatesTokenEach => Self::Tokens,
            TriggerEvent::Casts => Self::Cast(CastTrigger::Casts),
            TriggerEvent::CastsFrom(zone) => Self::Cast(CastTrigger::CastsFrom(zone)),
            TriggerEvent::CastUsingTeamwork => Self::Cast(CastTrigger::UsingTeamwork),
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::Card,
            } => Self::PlaysFrom {
                zones: from,
                cards_only: true,
            },
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::LandOrSpell,
            } => Self::PlaysFrom {
                zones: from,
                cards_only: false,
            },
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::Spell,
            } => Self::Cast(CastTrigger::CastsFromAmong(from)),
            TriggerEvent::Discards => Self::Discard,
            TriggerEvent::PutIntoGraveyard { from } => Self::PutIntoGraveyard {
                from: match from {
                    Some(zone) => ZoneSet::of(zone),
                    None => ZoneSet::ALL,
                },
            },
            TriggerEvent::PutIntoGraveyardFrom(from) => Self::PutIntoGraveyard { from },
            TriggerEvent::LeavesGraveyard => Self::LeavesGraveyard { to_hand: false },
            TriggerEvent::ReturnedFromGraveyardToHand => Self::LeavesGraveyard { to_hand: true },
            TriggerEvent::PutIntoExile { from }
            | TriggerEvent::PermanentOrCardPutIntoExile { from } => Self::PutIntoExile { from },
            TriggerEvent::Draws(draws) => Self::Draw(draws),
            TriggerEvent::RolledDice => Self::RolledDice,
            TriggerEvent::DiceKept => Self::DiceKept,
            TriggerEvent::WinsCoinFlip => Self::FlipWon,
            TriggerEvent::LosesCoinFlip => Self::FlipLost,
            TriggerEvent::RolledNatural(n) => Self::RolledNatural(n),
            TriggerEvent::NaturalMaximum => Self::NaturalMaximum,
            TriggerEvent::RolledAtLeast(n) => Self::RolledAtLeast(n),
            TriggerEvent::State(condition) => Self::State(condition),
            TriggerEvent::PermanentState { filter, condition } => {
                Self::PermanentState { filter, condition }
            }
            TriggerEvent::DestroyedByOpponentSpellOrAbility => Self::DestroyedByOpponent,
            TriggerEvent::Destroyed => Self::Destroyed,
            TriggerEvent::PutIntoGraveyardByOpponent => Self::PutIntoGraveyardByOpponent,
            TriggerEvent::PutIntoLibrary => Self::PutIntoLibrary,
            TriggerEvent::MillsBatch => Self::MillsBatch,
            TriggerEvent::VotingFinished => Self::VotingFinished,
            TriggerEvent::BecomesTarget => Self::Targeted(TargetedTrigger::BecomesTarget),
            TriggerEvent::BecomesTargetOfSpell => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpell)
            }
            TriggerEvent::BecomesTargetOfSpellPermanent => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellPermanent)
            }
            TriggerEvent::BecomesTargetOfSpellOf(filter) => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellOf(filter))
            }
            TriggerEvent::BecomesTargetOfSpellPermanentOf(filter) => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellPermanentOf(filter))
            }
            TriggerEvent::BecomesTargetOfAbilityOf(filter) => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfAbilityOf(filter))
            }
            TriggerEvent::BecomeTargetOfActivatedAbility => {
                Self::Targeted(TargetedTrigger::BecomeTargetOfActivatedAbility)
            }
            TriggerEvent::AbilityTargetingOnly => {
                Self::Targeted(TargetedTrigger::AbilityTargetingOnly)
            }
            TriggerEvent::PhasesIn => Self::PhasesIn,
            TriggerEvent::PhasesOut => Self::PhasesOut,
            TriggerEvent::BecomesRenowned => Self::BecomesRenowned,
            TriggerEvent::Fights => Self::Fights,
            TriggerEvent::BecomesTargetOfSpellOrAbility => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellOrAbility)
            }
            TriggerEvent::YouBecomeTargetOfSpellOrAbility => {
                Self::YouTargeted { spell_only: false }
            }
            TriggerEvent::YouBecomeTargetOfSpell => Self::YouTargeted { spell_only: true },
            TriggerEvent::PutOntoStack => Self::PutOntoStack,
            TriggerEvent::BecomesTargetOfBackupAbility => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfBackupAbility)
            }
            TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility => {
                Self::Targeted(TargetedTrigger::PlayerOrPermanentOfAbility)
            }
            TriggerEvent::ClassLevel(level) => Self::ClassLevel(level),
            TriggerEvent::BecomesMonstrous => Self::BecomesMonstrous,
            TriggerEvent::BecomesPlotted => Self::BecomesPlotted,
            TriggerEvent::DiscardedByOpponent => Self::DiscardedByOpponent,
            TriggerEvent::Chapter { first, last } => Self::Chapter { first, last },
            TriggerEvent::FinalSagaChapterResolves => Self::FinalSagaChapter,
            TriggerEvent::Mutates => Self::Mutated,
            TriggerEvent::Takes(designation) => Self::DesignationTaken(designation),
            TriggerEvent::CombatDamageBatch => Self::CombatDamageBatch { battles: false },
            TriggerEvent::CombatDamageBatchOrBattle => Self::CombatDamageBatch { battles: true },
            TriggerEvent::CombatDamageToPlayersTogether(_) => Self::CombatDamageToPlayersTogether,
            TriggerEvent::OpponentsHitTogether => Self::OpponentsHitTogether,
            TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn => {
                return Err(EventlessTrigger::RevealFirstDraw);
            }
            TriggerEvent::DrawsChosenName => return Err(EventlessTrigger::DrawsChosenName),
            TriggerEvent::Miracle => return Err(EventlessTrigger::Miracle),
            TriggerEvent::PutIntoGraveyardByResolving => {
                return Err(EventlessTrigger::PutIntoGraveyardByResolving);
            }
            TriggerEvent::Reflexive => return Err(EventlessTrigger::Reflexive),
            TriggerEvent::ReturnedByThis => return Err(EventlessTrigger::ReturnedByThis),
            TriggerEvent::CumulativeUpkeepPaid | TriggerEvent::CumulativeUpkeepUnpaid => {
                return Err(EventlessTrigger::CumulativeUpkeep);
            }
            TriggerEvent::Room(_) => return Err(EventlessTrigger::Room),
            TriggerEvent::BecomesBlocked { by } => {
                Self::Blocked(BlockedTrigger::BecomesBlocked { by })
            }
            TriggerEvent::BlocksOrBecomesBlocked { by } => {
                Self::Blocked(BlockedTrigger::BlocksOrBecomesBlocked { by })
            }
            TriggerEvent::BlocksOrBecomesBlockedOnce => {
                Self::Blocked(BlockedTrigger::BlocksOrBecomesBlockedOnce)
            }
            TriggerEvent::BecomesBlockedByAtLeast(n) => {
                Self::Blocked(BlockedTrigger::BecomesBlockedByAtLeast(n))
            }
            TriggerEvent::AttacksAndIsntBlocked => Self::Blocked(BlockedTrigger::Unblocked),
            TriggerEvent::LastCounterRemoved(kind) => Self::LastCounterRemoved(kind),
            TriggerEvent::CountersRemoved(kind) => Self::CountersRemoved(kind),
            TriggerEvent::IsDealtDamage { to, dealing } => Self::DealtDamage { to, dealing },
            TriggerEvent::IsDealtDamageAtLeast(n) => Self::DealtDamageAtLeast(n),
            TriggerEvent::Exploits | TriggerEvent::ExploitsMatching(_) => Self::Exploits,
            TriggerEvent::PlaysExiledWithThis => Self::PlaysExiledWithThis,
            TriggerEvent::PlaysThisWay => Self::PlaysThisWay,
            TriggerEvent::Trains => Self::Trains,
            TriggerEvent::Evolves => Self::Evolves,
            TriggerEvent::Mentors => Self::Mentors,
            TriggerEvent::BecomesTapped => Self::Tapped,
            TriggerEvent::BecomesTappedNotAttacking => Self::TappedNotAttacking,
            TriggerEvent::Taps => Self::Taps,
            TriggerEvent::DealtExcessNoncombatDamage => Self::ExcessDamage { combat_too: false },
            TriggerEvent::DealtExcessDamage => Self::ExcessDamage { combat_too: true },
            TriggerEvent::DamagePreventedTo(players) => Self::DamagePrevented(players),
            TriggerEvent::BecomesUntapped => Self::Untapped,
            TriggerEvent::BecomesUnattached => Self::BecomesUnattached,
            TriggerEvent::UntapsInUntapStep => Self::UntappedInStep,
            TriggerEvent::Sacrifices | TriggerEvent::SacrificedWhileCasting(_) => Self::Sacrificed,
            TriggerEvent::CommitsCrime => Self::Crime,
            TriggerEvent::RingTempts => Self::RingTempted,
            TriggerEvent::ChoosesRingBearer => Self::RingBearerChosen,
            TriggerEvent::CastsOrCopies => Self::CastOrCopy,
            TriggerEvent::Copies => Self::Copy,
            TriggerEvent::GainsLife => Self::LifeGained,
            TriggerEvent::GainsLifeFromSpell(filter) => Self::LifeGainedFromSpell(filter),
            TriggerEvent::GetsCounters(kind) => Self::CountersGotten(kind),
            TriggerEvent::LosesLife => Self::LifeLost,
            TriggerEvent::LosesExactLife(n) => Self::LifeLostExactly(n),
            TriggerEvent::OpponentsLostLifeTogether => Self::OpponentsLostLifeTogether,
            TriggerEvent::PlayerLoses => Self::PlayerLost,
            TriggerEvent::CountersPut(kind) | TriggerEvent::CountersPutOnAny(kind) => {
                Self::CountersPut(kind)
            }
            TriggerEvent::CounterThreshold { kind, threshold } => {
                Self::CounterThreshold { kind, threshold }
            }
            TriggerEvent::CountersPutAnywhere => Self::CountersPutAnywhere,
            TriggerEvent::Transforms => Self::Transformed,
            TriggerEvent::UnlocksDoor => Self::DoorUnlocked { fully: false },
            TriggerEvent::FullyUnlocksRoom => Self::DoorUnlocked { fully: true },
            TriggerEvent::EntersOrTransformsInto => Self::Enters(EntersTrigger::EntersOrTransforms),
            TriggerEvent::EntersTransformed => Self::Enters(EntersTrigger::EntersTransformed),
            TriggerEvent::Cycles => Self::Cycled,
            TriggerEvent::Acts(acts) => Self::Acted(acts),
            TriggerEvent::Mana(ManaEvent::Expends(n)) => Self::Expended(n),
            TriggerEvent::Mana(ManaEvent::PaidFromSubtype(from)) => Self::PaidFrom(from),
            TriggerEvent::Mana(ManaEvent::ActivatesSpending(n)) => Self::ActivatedSpending(n),
            TriggerEvent::Mana(ManaEvent::TappedForMana) => Self::TappedForMana,
            TriggerEvent::Mana(ManaEvent::AbilityResolves) => Self::ManaAbilityResolved,
            TriggerEvent::ControlChanges { from } => Self::ControlChanged { from },
            TriggerEvent::BecomesAttached {
                to,
                no_greater_mana_value,
            } => Self::BecomesAttached {
                to,
                no_greater_mana_value,
            },
        })
    }

    /// [`ClassifiedTrigger::classify`] of a trigger's event, told apart by whether it says "one
    /// or more", where that is another kind of event.
    #[inline]
    pub const fn of(trigger: &vellum_card::Trigger) -> Result<Self, EventlessTrigger> {
        match Self::classify(trigger.event) {
            Ok(Self::Discard) if trigger.batched => Ok(Self::DiscardBatch),
            Ok(Self::DiscardedByOpponent) if trigger.batched => Ok(Self::DiscardedByOpponentBatch),
            Ok(Self::Tapped) if trigger.batched => Ok(Self::TappedTogether),
            classified => classified,
        }
    }

    /// The [`EventKind`] this classified trigger is indexed under.
    #[inline]
    pub const fn kind(&self) -> EventKind {
        match self {
            Self::Enters(_) => EventKind::Enters,
            Self::Attack(_) => EventKind::Attack,
            Self::Block => EventKind::Block,
            Self::Damage(_) => EventKind::Damage,
            Self::DealsTotal => EventKind::DealtTotal,
            Self::Step(_) => EventKind::Step,
            Self::Tokens => EventKind::Tokens,
            Self::Cast(_) => EventKind::Cast,
            Self::Discard => EventKind::Discard,
            Self::DiscardBatch | Self::DiscardedByOpponentBatch => EventKind::DiscardBatch,
            // See CR 603.6c: "Leaves-the-battlefield abilities trigger when a permanent
            // moves from the battlefield to another zone". When the battlefield is the only
            // possible origin, the ability looks back as the permanent dies (see CR 603.10a).
            Self::Dies
            | Self::PutIntoGraveyard {
                from: ZoneSet::BATTLEFIELD,
            } => EventKind::Dies,
            Self::PutIntoGraveyard { .. } => EventKind::PutIntoGraveyard,
            Self::LeavesGraveyard { .. } => EventKind::LeavesGraveyard,
            Self::PutIntoExile { .. } | Self::ExiledFromLibrary { .. } => EventKind::PutIntoExile,
            Self::Draw(_) => EventKind::Draw,
            Self::Targeted(_) | Self::YouTargeted { .. } | Self::PutOntoStack => {
                EventKind::Targeted
            }
            Self::Mutated => EventKind::Mutated,
            Self::TurnedFaceUp => EventKind::TurnedFaceUp,
            Self::ClassLevel(_) => EventKind::ClassLevel,
            Self::BecomesMonstrous => EventKind::BecomesMonstrous,
            Self::BecomesPlotted => EventKind::BecomesPlotted,
            Self::DiscardedByOpponent => EventKind::DiscardedByOpponent,
            Self::FinalSagaChapter => EventKind::FinalSagaChapter,
            Self::PhasesIn | Self::PhasesOut => EventKind::PhasesIn,
            Self::BecomesRenowned => EventKind::BecomesRenowned,
            Self::Fights => EventKind::Fights,
            Self::DestroyedByOpponent | Self::Destroyed | Self::PutIntoGraveyardByOpponent => {
                EventKind::DestroyedByOpponent
            }
            Self::PutIntoLibrary => EventKind::PutIntoLibrary,
            Self::DesignationTaken(_) => EventKind::DesignationTaken,
            Self::CombatDamageBatch { .. }
            | Self::CombatDamageToPlayersTogether
            | Self::OpponentsHitTogether => EventKind::CombatDamageBatch,
            Self::Leaves | Self::DiesOrExiled | Self::LeavesWithoutDying | Self::ReturnedToHand => {
                EventKind::Leaves
            }
            Self::ExiledToCraft => EventKind::ExiledToCraft,
            Self::State(_) | Self::PermanentState { .. } => EventKind::State,
            Self::Chapter { .. } => EventKind::Chapter,
            Self::Blocked(_) => EventKind::Blocked,
            Self::LastCounterRemoved(_) | Self::CountersRemoved(_) => EventKind::CountersRemoved,
            Self::DealtDamage { .. } | Self::DealtDamageAtLeast(_) => EventKind::DealtDamage,
            Self::Exploits | Self::Sacrificed => EventKind::Sacrificed,
            Self::Tapped | Self::TappedNotAttacking | Self::Taps => EventKind::Tapped,
            Self::TappedTogether => EventKind::TappedTogether,
            Self::ExcessDamage { .. } | Self::DamagePrevented(_) => EventKind::ExcessDamage,
            Self::Untapped => EventKind::Untapped,
            Self::UntappedInStep => EventKind::UntappedInStep,
            Self::Crime => EventKind::Crime,
            Self::RingTempted | Self::RingBearerChosen => EventKind::RingTempted,
            Self::RolledDice
            | Self::DiceKept
            | Self::RolledNatural(_)
            | Self::NaturalMaximum
            | Self::RolledAtLeast(_) => EventKind::DieRolled,
            Self::FlipWon | Self::FlipLost => EventKind::FlipWon,
            Self::CastOrCopy | Self::Copy => EventKind::SpellCopied,
            Self::PlaysFrom { .. } | Self::PlaysExiledWithThis | Self::PlaysThisWay => {
                EventKind::Played
            }
            Self::LifeGained | Self::LifeGainedFromSpell(_) => EventKind::LifeGained,
            Self::CountersGotten(_) => EventKind::PlayerCounters,
            Self::LifeLost => EventKind::LifeLost,
            Self::LifeLostExactly(_)
            | Self::LifeLostToEffect { .. }
            | Self::OpponentsLostLifeTogether => EventKind::LifeLostExactly,
            Self::PlayerLost => EventKind::PlayerLost,
            Self::CountersPut(_)
            | Self::CounterThreshold { .. }
            | Self::CountersPutAnywhere
            | Self::Trains
            | Self::Evolves
            | Self::Mentors => EventKind::CountersPut,
            Self::Transformed => EventKind::Transformed,
            Self::DoorUnlocked { .. } => EventKind::DoorUnlocked,
            Self::Cycled => EventKind::Cycled,
            Self::Acted(_)
            | Self::Expended(_)
            | Self::PaidFrom(_)
            | Self::ActivatedSpending(_)
            | Self::MillsBatch
            | Self::VotingFinished => EventKind::Acted,
            Self::TappedForMana => EventKind::TappedForMana,
            Self::ManaAbilityResolved => EventKind::ManaAbilityResolved,
            Self::ControlChanged { .. } => EventKind::ControlChanged,
            Self::BecomesAttached { .. } => EventKind::BecomesAttached,
            Self::BecomesUnattached => EventKind::BecomesUnattached,
        }
    }
}

/// Whether `ability` is a static ability that only has triggered abilities trigger again, as
/// The Masamune gives the equipped creature. The rules find it among the abilities a permanent
/// has as an ability triggers (the rules' `makers`).
pub(super) fn triggers_again(ability: &Ability) -> bool {
    (ability.rule()).is_some_and(|rule| matches!(RuleKind::of(rule), Ok(RuleKind::TriggersAgain)))
        && ability.layer().is_none()
        && ability.replacement().is_none()
}
