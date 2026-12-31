//! The event nearest to the one a trigger listens for.

use vellum_card::{
    Condition, DamageTaker, Dealing, DealtTo, Exact, ManaEvent, PlayKind, Players, Subject,
    Trigger, TriggerEvent, TurnStep, ZoneSet,
};

use super::super::targets::{Scope, filters_in};
use super::super::{Neighbours, at};
use super::leak;

/// Vary who was dealt the damage or whether it was combat damage, or for "deals N or more
/// damage" the number: one more than printed. "To one or more creatures" becomes "to a creature". Any other event is returned as it is.
fn damage_event(event: TriggerEvent) -> TriggerEvent {
    let TriggerEvent::DealsDamage {
        dealing,
        to,
        at_least,
        exactly_toughness,
    } = event
    else {
        return event;
    };
    // Once for each of the permanents.
    if event.damages_one_or_more() {
        return TriggerEvent::DealsDamage {
            dealing,
            to,
            at_least: None,
            exactly_toughness,
        };
    }
    // "Deals combat damage" to no named recipient becomes "deals damage".
    if let Some(n) = at_least
        && (n, dealing, to) != (1, Dealing::Combat, DealtTo::Anything)
    {
        return TriggerEvent::DealsDamage {
            dealing,
            to,
            at_least: Some(n + 1),
            exactly_toughness,
        };
    }
    // Any amount of the same damage.
    if exactly_toughness {
        return TriggerEvent::DealsDamage {
            dealing,
            to,
            at_least,
            exactly_toughness: false,
        };
    }
    match (dealing, to) {
        // Damage to the creature whatever else the spell targets.
        (_, DealtTo::SoleTarget(filter)) => TriggerEvent::DealsDamage {
            dealing: Dealing::Noncombat,
            to: DealtTo::Permanent(filter),
            at_least,
            exactly_toughness,
        },
        (_, DealtTo::PlayerOrPlaneswalker | DealtTo::PlayerOrBattle | DealtTo::Permanent(_))
        | (Dealing::Any | Dealing::Noncombat, DealtTo::Player) => {
            Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event
        }
        (Dealing::Combat | Dealing::Noncombat, DealtTo::Anything) => Trigger::DEALS_DAMAGE.event,
        (Dealing::Combat, DealtTo::Player) | (Dealing::Any, DealtTo::Anything) => {
            TriggerEvent::BecomesTarget
        }
    }
}

/// The neighbouring event of a trigger's, or `None` for an event that has none.
pub(super) fn neighbour_event(trigger: &Trigger) -> Option<TriggerEvent> {
    use TriggerEvent as Event;
    // Choose an event with the same kind of subject, and prefer adjacent timing for
    // step triggers. The engine matcher rejects combinations it would never read.
    Some(match trigger.event {
        Event::Enters | Event::Dies | Event::LeavesWithoutDying | Event::ReturnedToHand => {
            Event::Leaves
        }
        // Of combat damage too, or not.
        Event::DealtExcessDamage => Event::DealtExcessNoncombatDamage,
        // Sacrificing the source instead of exploiting a creature, or at any time.
        Event::Exploits | Event::SacrificedWhileCasting(_) => Event::Sacrifices,
        // Whatever the two mana values are, or each time it is attached and not only as it enters.
        Event::BecomesAttached {
            to,
            no_greater_mana_value: true,
        }
        | Event::EntersAttached(to) => Event::BecomesAttached {
            to,
            no_greater_mana_value: false,
        },
        // Without "untapped", a permanent that enters tapped triggers it too. A Room that enters
        // unlocks no door of its own unless it was cast.
        Event::EntersUntapped
        // Played or not.
        | Event::EntersUnplayed
        | Event::EntersFromOutsideHand
        // Attacking or not.
        | Event::EntersAttacking
        // As the attachment enters, attached or not.
        | Event::BecomesAttached { .. }
        | Event::EntersFrom(_)
        | Event::EntersFromOrCastFrom(_)
        | Event::UnlocksDoor
        | Event::FullyUnlocksRoom
        | Event::BecomesUnattached
        // A card in exile listens for no other event of its own: with this one it never triggers.
        | Event::BecomesPlotted
        | Event::EntersTransformed
        // Phasing in is no entry (see CR 702.26d).
        | Event::PhasesIn
        // The entry itself, whether or not any ability triggers on it.
        | Event::AbilityTriggers {
            cause: vellum_card::Cause::Entering | vellum_card::Cause::OwnEntry | vellum_card::Cause::FinalChapter,
        } => Event::Enters,
        // Entering too, or only transforming.
        Event::EntersOrTransformsInto => Event::Transforms,
        // Another permanent's transforming, or its entering with the back face up.
        Event::Transforms if !matches!(trigger.subject, Subject::This) => Event::EntersTransformed,
        Event::Transforms => Event::EntersOrTransformsInto,
        // A permanent sacrificed becomes one that died however it did.
        // Creatures that die together are the nearest to those dealt excess damage together.
        Event::Leaves
        | Event::DestroyedByOpponentSpellOrAbility
        | Event::Destroyed
        // Whatever put it there.
        | Event::PutIntoGraveyardByOpponent
        | Event::BecomesTarget
        | Event::ExiledToCraft
        | Event::Attacks
        | Event::Sacrifices
        // Without the total power of what died.
        | Event::DiesTotalingPower
        | Event::DealtExcessNoncombatDamage => Event::Dies,
        // Blocking instead, attacking whether blocked or not, or attacking without another matcher.
        Event::Blocks { what: None }
        // Or attacking a player too.
        | Event::AttacksBattle
        | Event::AttacksAndIsntBlocked
        | Event::AttacksWithOther(_)
        | Event::AttacksWithAtLeast(..) => Event::Attacks,
        // Any creature exploited, whatever it was.
        Event::ExploitsMatching(_) => Event::Exploits,
        // Any card played from exile, this one's or not.
        Event::PlaysExiledWithThis => Event::PlaysFrom {
            from: ZoneSet::of(vellum_card::Zone::Exile),
            kind: PlayKind::Card,
        },
        // Once for each such attacker, or once for a block of any.
        Event::Blocks { what: Some(_) } => Event::Blocks { what: None },
        // Once per creature, or once for each opposing creature, or without naming those creatures.
        // Or blocked by any number of creatures.
        Event::BecomesBlocked { by: Some(_) }
        | Event::BecomesBlockedByAtLeast(_)
        | Event::BlocksOrBecomesBlocked { by: None } => {
            Event::BecomesBlocked { by: None }
        }
        Event::BecomesBlocked { by: None } | Event::BlocksOrBecomesBlockedOnce => {
            Event::BlocksOrBecomesBlocked { by: None }
        }
        // Once for all the damage, or once for each source.
        Event::IsDealtDamage {
            to: DamageTaker::PermanentBySource,
            dealing,
        } => Event::IsDealtDamage {
            to: DamageTaker::Permanent,
            dealing,
        },
        // Each source of the damage, whatever it is.
        Event::IsDealtDamage {
            to: DamageTaker::PermanentByMatching(_),
            dealing,
        } => Event::IsDealtDamage {
            to: DamageTaker::PermanentBySource,
            dealing,
        },
        // The player alone, without their permanents.
        Event::IsDealtDamage {
            // `PlayersByController`: once for each player damaged, not once for each controller.
            to: DamageTaker::PlayerOrPermanentBySource | DamageTaker::PlayersByController,
            dealing,
        } => Event::IsDealtDamage {
            to: DamageTaker::PlayerBySource,
            dealing,
        },
        // Any damage, or only one kind of damage.
        Event::IsDealtDamage { to, dealing } => Event::IsDealtDamage {
            to,
            dealing: match dealing {
                Dealing::Any => Dealing::Combat,
                Dealing::Combat | Dealing::Noncombat => Dealing::Any,
            },
        },
        // One damage more than the ability asks for.
        Event::IsDealtDamageAtLeast(n) => Event::IsDealtDamageAtLeast(n.saturating_add(1)),
        Event::BlocksOrBecomesBlocked { by: Some(by) } => Event::BecomesBlocked { by: Some(by) },
        // With a count of attackers, or with any number of them.
        Event::AttacksWith(_) | Event::AbilityTriggers { .. } => {
            Event::PlayerAttacks(vellum_card::Declared::ANY)
        }
        // Phasing out is no leaving the battlefield (see CR 702.26d).
        Event::PhasesOut => Event::Leaves,
        // Entering together, as becoming tapped together.
        Event::BecomesTapped if trigger.batched => Event::Enters,
        // Turned sideways, or upright again.
        Event::BecomesTapped => Event::BecomesUntapped,
        // Turned the other way, or tapped by whoever it is rather than by the player named.
        // By being declared as an attacker too.
        Event::BecomesUntapped | Event::Taps | Event::BecomesTappedNotAttacking => {
            Event::BecomesTapped
        }
        Event::Discards if trigger.batched => Event::GainsLife,
        Event::CreatesTokenEach => Event::CreatesTokens,
        Event::PlayerAttacks(_)
        // Any spell cast, under this permission or not.
        | Event::PlaysThisWay
        | Event::PlaysLand
        | Event::CreatesTokens
        | Event::FinalSagaChapterResolves
        | Event::Discards
        | Event::CastsFrom(_)
        // Using teamwork, or in any way.
        | Event::CastUsingTeamwork
        // A spell from anywhere, the hand included.
        | Event::PlaysFrom { kind: PlayKind::Spell, .. }
        // Cast only, or cast or copied.
        | Event::CastsOrCopies
        | Event::Copies
        // A spell or an ability put onto the stack, or a spell cast.
        | Event::PutOntoStack
        // Any targets chosen, or a spell cast.
        | Event::ChoosesTargets
        // A spell that targets what is an opponent's, or any spell.
        | Event::CommitsCrime
        // The Ring tempting the player, or any spell they cast.
        | Event::RingTempts
        // A roll of dice, or any spell the player casts.
        | Event::RolledDice
        | Event::DiceKept
        | Event::VisitRoll
        | Event::RollsDie
        // The vote, or the spell the player casts to hold one.
        | Event::VotingFinished
        // An Attraction opened, or the spell the player casts to open one.
        | Event::OpenedAttraction
        // Or its prize claimed.
        | Event::ClaimedPrize
        // A flip won, or any spell the player casts.
        | Event::WinsCoinFlip
        | Event::LosesCoinFlip
        // An act or expend, or any spell the player casts, whatever mana paid for it.
        | Event::Acts(_)
        | Event::Mana(
            ManaEvent::Expends(_)
            | ManaEvent::PaidFromSubtype(_)
            | ManaEvent::ActivatesSpending(_),
        ) => Event::Casts,
        // Also let a cast copy count as playing a card.
        Event::PlaysFrom { from, kind: PlayKind::Card } => {
            Event::PlaysFrom { from, kind: PlayKind::LandOrSpell }
        }
        // Spells alone, or lands too.
        Event::PlaysFrom { from, kind: PlayKind::LandOrSpell } => {
            Event::PlaysFrom { from, kind: PlayKind::Spell }
        },
        Event::Casts if matches!(trigger.subject, Subject::This) => Event::BecomesTarget,
        // A card can watch its own arrival in the graveyard from the library, or from the hand
        // on a discard.
        Event::Cycles if matches!(trigger.subject, Subject::This) => Event::PutIntoGraveyard {
            from: Some(vellum_card::Zone::Library),
        },
        Event::Miracle => Event::PutIntoGraveyard { from: Some(vellum_card::Zone::Hand) },
        Event::RevealFirstDrawOnYourTurn => Event::RevealFirstDraw,
        Event::RevealFirstDrawEachTurn => Event::RevealFirstDrawOnYourTurn,
        // Cycling discards the card: any discard, cycling or not. Discarding is also something
        // else that a player does to one or more of what is theirs, as untapping is.
        Event::Casts
        | Event::Cycles
        | Event::UntapsInUntapStep
        | Event::RevealFirstDraw
        | Event::MillsBatch
        // Whoever or whatever caused the discard.
        | Event::DiscardedByOpponent => Event::Discards,
        // Damage to players alone.
        Event::CombatDamageBatchOrBattle => Event::CombatDamageBatch,
        Event::CombatDamageBatch
        | Event::CombatDamageToPlayersTogether(_)
        | Event::OpponentsHitTogether => Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event,
        damage @ Event::DealsDamage { .. } => damage_event(damage),
        // Any ability or spell, not only a backup ability.
        Event::BecomesTargetOfBackupAbility
        | Event::PlayerOrPermanentBecomesTargetOfAbility
        // Any ability or spell, whatever its source.
        | Event::BecomesTargetOfAbilityOf(_)
        | Event::BecomeTargetOfActivatedAbility
        // Any ability or spell, whatever else it targets.
        | Event::AbilityTargetingOnly
        // Any permanent becoming the target, instead of the player.
        | Event::YouBecomeTargetOfSpellOrAbility => Event::BecomesTargetOfSpellOrAbility,
        // A spell only, or a spell or an ability.
        Event::BecomesTargetOfSpellOrAbility
        // Any spell, whatever its kind.
        | Event::BecomesTargetOfSpellOf(_) => Event::BecomesTargetOfSpell,
        // Any spell, whatever its kind, with the permanent still the one recorded.
        Event::BecomesTargetOfSpellPermanentOf(_) => Event::BecomesTargetOfSpellPermanent,
        // A spell or an ability.
        Event::YouBecomeTargetOfSpell => Event::YouBecomeTargetOfSpellOrAbility,
        Event::BecomesTargetOfSpell
        | Event::BecomesTargetOfSpellPermanent
        | Event::Mutates
        | Event::BecomesMonstrous
        | Event::BecomesRenowned
        | Event::Fights
        | Event::Visited
        | Event::TurnedFaceUp => Event::BecomesTarget,
        // From one zone or from anywhere, and arriving in a graveyard or leaving it.
        // So is a graveyard in place of a library or the command zone.
        Event::PutIntoLibrary
        | Event::PutIntoCommandZone
        | Event::PutIntoGraveyard { from: Some(_) }
        | Event::PutIntoGraveyardFrom(_)
        | Event::LeavesGraveyard => {
            Event::PutIntoGraveyard { from: None }
        }
        // To any zone.
        Event::ReturnedFromGraveyardToHand => Event::LeavesGraveyard,
        Event::PutIntoGraveyard { from: None } => Event::PutIntoGraveyard {
            from: Some(vellum_card::Zone::Library),
        },
        // From one of the zones, or from another of a card that names one.
        Event::PutIntoExile { from } => Event::PutIntoExile {
            from: other_exile_zone(from),
        },
        Event::PermanentOrCardPutIntoExile { from } => Event::PermanentOrCardPutIntoExile {
            from: other_exile_zone(from),
        },
        // One kind of counter, or any.
        // Of counters put anywhere: only those put on a permanent.
        Event::CountersPut(Some(_)) | Event::CountersPutAnywhere => Event::CountersPut(None),
        // So too of a creature that trains, evolves or mentors: a +1/+1 counter that anything put
        // there.
        Event::CountersPut(None) | Event::Trains | Event::Evolves | Event::Mentors => {
            Event::CountersPut(Some(vellum_card::CounterKind::PlusOne))
        }
        // Once for each permanent given counters, and not once for all of them.
        Event::CountersPutOnAny(kind) => Event::CountersPut(kind),
        // One counter sooner, or for the first counter one later.
        Event::CounterThreshold { kind, threshold } => Event::CounterThreshold {
            kind,
            threshold: if threshold > 1 { threshold - 1 } else { 2 },
        },
        Event::FirstStep(step) => Event::Step(step),
        Event::Takes(vellum_card::PlayerDesignation::Monarch) => {
            Event::Takes(vellum_card::PlayerDesignation::Initiative)
        }
        Event::Takes(
            vellum_card::PlayerDesignation::Initiative
            | vellum_card::PlayerDesignation::CitysBlessing
            | vellum_card::PlayerDesignation::EnduringStory,
        ) => Event::Takes(vellum_card::PlayerDesignation::Monarch),
        // Whatever the die shows.
        Event::RolledNatural(_) | Event::NaturalMaximum => Event::RolledDice,
        // One result sooner, or for the lowest result one later.
        Event::RolledAtLeast(n) => Event::RolledAtLeast(if n > 1 { n - 1 } else { 2 }),
        Event::RolledValue(n) => Event::RolledValue(if n > 1 { n - 1 } else { 2 }),
        Event::RolledDieInRange { min, max } => Event::RolledDieInRange { min, max: max + 1 },
        Event::RolledNthDie(n) => Event::RolledNthDie(if n > 1 { n - 1 } else { 2 }),
        // Tempted with no creature to choose, or only with one.
        Event::ChoosesRingBearer => Event::RingTempts,
        Event::Step(TurnStep::Upkeep) | Event::Draws(vellum_card::Draws::Each) => {
            Event::Step(TurnStep::Draw)
        }
        Event::Draws(
            vellum_card::Draws::ExceptFirstInDrawStep
            | vellum_card::Draws::FirstExceptDrawStepFirst
            | vellum_card::Draws::FirstEachTurn
            | vellum_card::Draws::FirstInDrawStep
            | vellum_card::Draws::Nth(_)
            | vellum_card::Draws::FromCyclingOtherNonland,
        ) => {
            Event::Draws(vellum_card::Draws::Each)
        }
        Event::Draws(vellum_card::Draws::FirstTo(n)) => {
            Event::Draws(vellum_card::Draws::Nth(n))
        }
        Event::Step(_) => Event::Step(TurnStep::Upkeep),
        // Another event about a player alone.
        Event::GainsLife => Event::Draws(vellum_card::Draws::Each),
        // The other way a life total changes.
        Event::LosesLife
        // The other number a player gets that "that much" can read.
        | Event::GetsCounters(_)
        // Life gained from anything, not only from such a spell.
        | Event::GainsLifeFromSpell(_) => Event::GainsLife,
        // Losing any life, instead of the game.
        Event::PlayerLoses | Event::OpponentsLostLifeTogether => Event::LosesLife,
        // One damage or life more than the ability asks for.
        Event::Exactly(Exact::DamageToPlayer(n)) => {
            Event::Exactly(Exact::DamageToPlayer(n.saturating_add(1)))
        }
        Event::Exactly(Exact::DamageToEach(n)) => {
            Event::Exactly(Exact::DamageToEach(n.saturating_add(1)))
        }
        Event::Exactly(Exact::DamageToAny(n)) => {
            Event::Exactly(Exact::DamageToAny(n.saturating_add(1)))
        }
        Event::Exactly(Exact::LifeLostToEffect { by, n }) => {
            Event::Exactly(Exact::LifeLostToEffect {
                by,
                n: n.saturating_add(1),
            })
        }
        // Exiled from the library, whatever exiled them.
        Event::ExiledFromLibrary { .. } => Event::PutIntoExile {
            from: vellum_card::ZoneSet::LIBRARY,
        },
        // Permanents alone, whoever exiles them.
        Event::ExiledFromHandOrByYou => Event::PermanentOrCardPutIntoExile {
            from: vellum_card::ZoneSet::BATTLEFIELD,
        },
        // One life more than the ability asks for.
        Event::LosesExactLife(n) => Event::LosesExactLife(n.saturating_add(1)),
        // Another event about a player and a permanent that names the player.
        Event::Mana(ManaEvent::TappedForMana) | Event::PutOntoBattlefieldBy => Event::PlaysLand,
        // The other event about one permanent that says how much of something there was.
        Event::Mana(ManaEvent::AbilityResolves) => Event::IsDealtDamage {
            to: vellum_card::DamageTaker::Permanent,
            dealing: Dealing::Any,
        },
        // Control lost by the other side.
        Event::DamagePreventedTo(Players::You) => {
            Event::DamagePreventedTo(Players::EachOpponent)
        }
        Event::DamagePreventedTo(_) => Event::DamagePreventedTo(Players::You),
        Event::ControlChanges { from: Players::You } => Event::ControlChanges {
            from: Players::EachOpponent,
        },
        Event::ControlChanges { .. } => Event::ControlChanges { from: Players::You },
        Event::MainPhase => Event::Step(TurnStep::PrecombatMain),
        Event::ClassLevel(level) => Event::ClassLevel(if level == u8::MAX {
            level - 1
        } else {
            level + 1
        }),
        Event::Chapter { first, last } if last < u8::MAX => Event::Chapter {
            first: first + 1,
            last: last + 1,
        },
        Event::Chapter { first, last } => Event::Chapter {
            first: first.saturating_sub(1).max(1),
            last: last - 1,
        },
        Event::State(condition) => Event::State(leak(Condition::Not(condition))),
        Event::PermanentState { filter, condition } => Event::PermanentState {
            filter,
            condition: leak(Condition::Not(condition)),
        },
        Event::LastCounterRemoved(kind) => {
            use vellum_card::CounterKind::{PlusOne, Time};
            Event::LastCounterRemoved(if kind == Time { PlusOne } else { Time })
        }
        // Counters it doesn't have.
        Event::EntersCounting(kind) => {
            use vellum_card::CounterKind::{PlusOne, Time};
            Event::EntersCounting(if kind == Time { PlusOne } else { Time })
        }
        Event::CountersRemoved(kind) => {
            use vellum_card::CounterKind::{Loyalty, PlusOne};
            Event::CountersRemoved(if kind == PlusOne { Loyalty } else { PlusOne })
        }
        // At the next end step instead of immediately after the instruction.
        Event::Reflexive => Event::Step(TurnStep::End),
        // Without the exile.
        // Without the command zone as without the exile.
        Event::DiesOrExiled | Event::DiesOrPutIntoCommandZone if !trigger.delayed => Event::Dies,
        Event::Room(_)
        | Event::ReturnedByThis
        | Event::CumulativeUpkeepPaid
        | Event::CumulativeUpkeepUnpaid
        | Event::PaidAction
        | Event::DiesOrExiled
        | Event::DiesOrPutIntoCommandZone
        | Event::HauntedCreatureDies
        | Event::DrawsChosenName
        | Event::PutIntoGraveyardByResolving => return None,
    })
}

/// `trigger` with one part of the filter its event holds (`AttacksWithOther`, or what
/// `BecomesAttached` attaches to) substituted at a time.
pub(super) fn event_filter_flips(trigger: &Trigger, node: &str) -> Neighbours<Trigger> {
    let (TriggerEvent::AttacksWithOther(filter)
    | TriggerEvent::AttacksWithAtLeast(_, filter)
    | TriggerEvent::ExploitsMatching(filter)
    | TriggerEvent::EntersAttached(filter)
    | TriggerEvent::BecomesAttached { to: filter, .. }) = trigger.event
    else {
        return Vec::new();
    };
    let with = |changed| match trigger.event {
        TriggerEvent::BecomesAttached {
            no_greater_mana_value,
            ..
        } => TriggerEvent::BecomesAttached {
            to: changed,
            no_greater_mana_value,
        },
        TriggerEvent::EntersAttached(_) => TriggerEvent::EntersAttached(changed),
        TriggerEvent::ExploitsMatching(_) => TriggerEvent::ExploitsMatching(changed),
        TriggerEvent::AttacksWithAtLeast(n, _) => TriggerEvent::AttacksWithAtLeast(n, changed),
        _ => TriggerEvent::AttacksWithOther(changed),
    };
    let event_node = format!("{node}, trigger event filter");
    at(&event_node, || filters_in(*filter, Scope::Battlefield))
        .into_iter()
        .map(|(name, changed)| {
            (
                name,
                Trigger {
                    event: with(leak(changed)),
                    ..*trigger
                },
            )
        })
        .collect()
}

/// Whether `event` fires directly or with a fixed subject, so subject mutation is skipped.
pub(super) fn fixed_subject(event: TriggerEvent) -> bool {
    matches!(
        event,
        TriggerEvent::Miracle
            | TriggerEvent::PutIntoGraveyardByResolving
            | TriggerEvent::HauntedCreatureDies
            | TriggerEvent::Room(_)
            | TriggerEvent::Reflexive
    )
}

/// Whether `event` fires directly without registering a listener that can expire.
pub(super) fn fires_directly(event: TriggerEvent) -> bool {
    matches!(
        event,
        TriggerEvent::Miracle
            | TriggerEvent::PutIntoGraveyardByResolving
            | TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn
            | TriggerEvent::Room(_)
    )
}

/// Another zone for a "put into exile" trigger to look back on: graveyards, or the battlefield of
/// a trigger that names graveyards alone.
fn other_exile_zone(from: ZoneSet) -> ZoneSet {
    if from == ZoneSet::GRAVEYARD {
        ZoneSet::BATTLEFIELD
    } else {
        ZoneSet::GRAVEYARD
    }
}
