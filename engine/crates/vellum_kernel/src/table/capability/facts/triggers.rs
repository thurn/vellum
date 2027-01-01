//! The game facts that what an ability triggers on reads.
//!
//! Implements: none. Finds the state a game's triggers read.

use vellum_card::{
    Ability, Act, CastNumber, CounterKind, DamageTaker, Draws, Exact, Filter, Limit, ManaEvent,
    Subject, Trigger, TriggerEvent,
};

use crate::table::capability::{Capabilities, Capability};

/// What a trigger on draws counts: the cards drawn this turn, or in the draw step.
pub(super) fn draw_facts(trigger: &Trigger) -> Capabilities {
    if let TriggerEvent::Draws(draws) = trigger.event {
        match draws {
            Draws::ExceptFirstInDrawStep | Draws::FirstInDrawStep => {
                return Capability::DrewInDrawStep.bit();
            }
            Draws::Nth(_) | Draws::FirstTo(_) => return Capability::CardsDrawn.bit(),
            Draws::Each
            | Draws::FirstExceptDrawStepFirst
            | Draws::FirstEachTurn
            | Draws::FromCyclingOtherNonland => {}
        }
    }
    Capabilities::NONE
}

/// Whether a trigger asks what a source of damage is ([`reads_damage_source`]), whether it waits
/// for a combat its effect added ([`Trigger::beginning_of_that_combat`]), whether it lasts while
/// what it carries is exiled, and whether it waits for the end of a vote.
pub(super) fn source_and_phase_facts(trigger: &Trigger) -> Capabilities {
    let mut found = Capabilities::NONE;
    if reads_damage_source(trigger) {
        found |= Capability::DamageTriggersReadSource.bit();
    }
    // The subject's matcher reads its source's name where it reads what the source chose.
    if matches!(
        trigger.subject,
        Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter)
            if filter.compares_own_name()
    ) {
        found |= Capability::ReadsChosen.bit();
    }
    // The spell that grants it was cast by that player only if it was cast at all (see CR 707.10).
    // A permanent remembers its caster for "or you cast it from a graveyard".
    if trigger.is_about_the_caster() || trigger.reads_permanents_caster() {
        found |= Capability::RemembersCast.bit();
    }
    // A permanent spell's caster is named, also where another player took the spell.
    if trigger.event == TriggerEvent::PutOntoBattlefieldBy {
        found |= Capability::NotesPutters.bit() | Capability::RemembersCast.bit();
    }
    if trigger.that_phase {
        found |= Capability::WaitsForAddedCombat.bit();
    }
    if trigger.until == Some(vellum_card::Duration::WhileAnyCarriedExiled) {
        found |= Capability::DelaysWhileExiled.bit();
    }
    if matches!(
        trigger.until,
        Some(
            vellum_card::Duration::WhileSource(_) | vellum_card::Duration::WhileFirstCarriedRemains
        )
    ) {
        found |= Capability::DelaysWhileExiled.bit() | Capability::BoundDurations.bit();
    }
    found
        | Capabilities::when(
            (trigger.events()).any(|event| event.event == TriggerEvent::VotingFinished),
            Capability::WatchesVotes,
        )
}

/// Whether `trigger` asks what a source of damage is, so that one which has left is matched by
/// its last-known information. "This creature" and "enchanted creature" name a permanent that
/// must still be there, and "a source" is any, unless the ability acts on the source's
/// controller.
fn reads_damage_source(trigger: &Trigger) -> bool {
    let of_source = matches!(
        trigger.event,
        TriggerEvent::DealsDamage { .. }
            | TriggerEvent::Exactly(
                Exact::DamageToPlayer(_) | Exact::DamageToAny(_) | Exact::DamageToEach(_)
            )
            | TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayerBySource
                    | DamageTaker::PlayerOrPermanentBySource
                    | DamageTaker::PlayersByController,
                ..
            }
    );
    let names_its_controller = matches!(
        trigger.event,
        TriggerEvent::IsDealtDamage { to, .. } if to.names_the_sources_controller()
    );
    names_its_controller
        || of_source
            && matches!(
                trigger.subject,
                Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter)
                    if filter != Filter::Any
            )
}

/// What an ability that triggers on other abilities reads: that they trigger, or that a player
/// activates them. And what one that triggers on loyalty counters being removed reads, since damage
/// removes them too, one on life gained from a spell, since the rules must say which spell, and one
/// on a sacrifice made while casting a spell.
pub(super) fn abilities_watched(event: TriggerEvent) -> Capabilities {
    let loyalty = matches!(
        event,
        TriggerEvent::CountersRemoved(CounterKind::Loyalty)
            | TriggerEvent::LastCounterRemoved(CounterKind::Loyalty)
    );
    let activations = matches!(event, TriggerEvent::Acts(acts)
        if acts.has(Act::ActivatesAbility)
            || acts.has(Act::ActivatesBySacrifice)
            || acts.has(Act::ActivatesWithoutTap)
            || acts.has(Act::ActivatesLoyalty));
    // Any of them may be a mana ability, and its cost may sacrifice what an Aura that watches is
    // attached to.
    let without_tap =
        matches!(event, TriggerEvent::Acts(acts) if acts.has(Act::ActivatesWithoutTap));
    let spending = matches!(event, TriggerEvent::Mana(ManaEvent::ActivatesSpending(_)));
    Capabilities::when(
        matches!(event, TriggerEvent::AbilityTriggers { .. }),
        Capability::AbilityTriggers,
    ) | Capabilities::when(
        activations || spending,
        Capability::WatchesActivations,
    ) | Capabilities::when(spending, Capability::CountsActivationMana)
        // The counters of a permanent that left before its ability was put on the stack are read
        // from its last-known information, which this second capability has the rules keep.
        | Capabilities::when(
            matches!(event, TriggerEvent::EntersCounting(_)),
            Capability::CountsCountersEntered,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::EntersCounting(_)),
            Capability::ReadsSourceStats,
        )
        // A Saga that left while its final chapter ability was on the stack is read as it last
        // existed: "that Saga's mana value".
        | Capabilities::when(
            matches!(event, TriggerEvent::FinalSagaChapterResolves),
            Capability::ReadsSourceStats,
        )
        // An ability whose source has left may still be given a new target, and then the source is
        // read as it last existed: "an ability of a land you control named [name]".
        | Capabilities::when(
            matches!(event, TriggerEvent::BecomesTargetOfAbilityOf(_)),
            Capability::ReadsSourceStats,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::Acts(acts) if acts.has(Act::ActivatesMana)
                || acts.has(Act::ActivatesManaWithX)),
            Capability::WatchesManaActivations,
        )
        | Capabilities::when(without_tap, Capability::WatchesManaActivations)
        | Capabilities::when(without_tap, Capability::ReadsDepartedHost)
        | Capabilities::when(
            matches!(event, TriggerEvent::Acts(acts) if acts.has(Act::PaysLife)),
            Capability::WatchesLifePaid,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::Acts(acts) if acts.has(Act::TapsForTeamwork)),
            Capability::WatchesTeamwork,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::Mana(ManaEvent::PaidFromSubtype(_))),
            Capability::MarksMana,
        )
        | Capabilities::when(loyalty, Capability::WatchesLoyaltyLost)
        | Capabilities::when(
            matches!(event, TriggerEvent::GainsLifeFromSpell(_)),
            Capability::LifeGainRules,
        )
        | Capabilities::when(
            matches!(
                event,
                TriggerEvent::YouBecomeTargetOfSpellOrAbility
                    | TriggerEvent::YouBecomeTargetOfSpell
                    | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
            ),
            Capability::WatchesPlayersTargeted,
        )
        | Capabilities::when(
            matches!(
                event,
                TriggerEvent::PutOntoStack | TriggerEvent::ChoosesTargets
            ),
            Capability::WatchesStack,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::SacrificedWhileCasting(_)),
            Capability::WatchesCastSacrifices,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::DestroyedByOpponentSpellOrAbility),
            Capability::DestroyedByOpponent,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::Destroyed),
            Capability::WatchesDestruction,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::DrawsChosenName),
            Capability::WatchesDraws,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::PermanentState { .. }),
            Capability::PermanentStateTrigger,
        )
        | Capabilities::when(
            matches!(event, TriggerEvent::PermanentState { .. }),
            Capability::UnwatchedStateTrigger,
        )
}

/// Whether an ability of `def`, one it has or one it gives, triggers on what mana paid for
/// ([`ManaEvent::PaidFromSubtype`]).
pub(super) fn watches_payments(def: &vellum_card::CardDef) -> bool {
    triggers_on(def, |event| {
        matches!(event, TriggerEvent::Mana(ManaEvent::PaidFromSubtype(_)))
    })
}

/// Whether an ability of `def`, one it has or one it gives, triggers on how much mana was spent to
/// activate another ([`ManaEvent::ActivatesSpending`]).
pub(super) fn counts_activation_mana(def: &vellum_card::CardDef) -> bool {
    triggers_on(def, |event| {
        matches!(event, TriggerEvent::Mana(ManaEvent::ActivatesSpending(_)))
    })
}

/// Whether an ability of `def`, one it has or one it gives, triggers on an event that `asks`
/// accepts.
fn triggers_on(def: &vellum_card::CardDef, asks: impl Fn(TriggerEvent) -> bool) -> bool {
    (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(Ability::trigger)
        .any(|trigger| trigger.events().any(|trigger| asks(trigger.event)))
}

/// What a trigger on casting a spell reads: the number of the cast this turn, and the name its
/// source chose or the creature types its source has, which the matcher of a cast compares the
/// spell with.
pub(super) fn cast_facts(trigger: &Trigger) -> Capabilities {
    let number = match trigger.cast_number {
        None => Capabilities::NONE,
        Some(CastNumber::InTurn(_) | CastNumber::ByCaster(_) | CastNumber::ByCasterAtLeast(_)) => {
            Capability::SpellsCast.bit()
        }
        Some(
            CastNumber::ByCasterMatching(_)
            | CastNumber::ByCasterMatchingAtLeast(_)
            | CastNumber::InTurnMatching(_),
        ) => Capability::TracksSpellCasts.bit(),
        Some(CastNumber::ByCasterPaidFrom(_, _)) => {
            Capability::TracksSpellCasts.bit() | Capability::MarksMana.bit()
        }
    };
    number
        | Capabilities::when(
            names_the_spell(trigger) || shares_type_with_the_spell(trigger),
            Capability::ManaValueAmount,
        )
}

/// Whether `trigger` waits for "a spell with the chosen name", which its matcher compares with the
/// name the ability's source chose as it entered ([`vellum_card::ChosenKind::CardName`]).
fn names_the_spell(trigger: &Trigger) -> bool {
    trigger.event.is_cast()
        && matches!(trigger.subject, Subject::A(filter) | Subject::Another(filter)
            if filter.compares_names())
}

/// Whether `trigger` waits for "a spell that shares a creature type with this creature", which its
/// matcher compares with the ability's source ([`vellum_card::Filter::SharesCreatureTypeWithThis`]).
fn shares_type_with_the_spell(trigger: &Trigger) -> bool {
    trigger.event.is_cast()
        && matches!(
            trigger.subject,
            Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter)
                if filter.shares_type_with_source()
        )
}

/// What `ability` needs of damage: a choice to prevent some of what a mana ability deals, or of the
/// opponent who gains control of what it would be dealt to, is asked as the activation runs, as an order of replacements is, and the source of the damage that a trigger
/// names is carried as an entrant is.
pub(super) fn of_damage(ability: &Ability) -> Capabilities {
    let may_prevent = (ability.replacement()).is_some_and(|r| {
        matches!(
            r.rewrite,
            vellum_card::Rewrite::MayPreventCounted(_)
                | vellum_card::Rewrite::PreventAndGiveToOpponent
        )
    });
    let names_dealer = ability.names_triggered_dealer();
    Capabilities::when(may_prevent, Capability::ManaReplacementOrder)
        | Capabilities::when(names_dealer, Capability::CarriesEntrants)
}

/// Whether a trigger says "one or more" of the objects that change zones together, or of the
/// counters put on one: not of the other events that several objects may share.
pub(super) fn counts_a_zone_change_once(trigger: &vellum_card::Trigger) -> bool {
    trigger.batched
        && !trigger.is_of_milled_cards()
        && !matches!(
            trigger.event,
            TriggerEvent::Discards
                | TriggerEvent::DiscardedByOpponent
                | TriggerEvent::MillsBatch
                | TriggerEvent::BecomesTapped
                | TriggerEvent::Fights
                | TriggerEvent::BecomesBlocked { by: None }
                | TriggerEvent::Taps
                | TriggerEvent::DealtExcessNoncombatDamage
                | TriggerEvent::UntapsInUntapStep
                | TriggerEvent::BecomeTargetOfActivatedAbility
        )
}

/// What an activation limit, or an activated ability's "Activate only if", reads: the
/// abilities used, and for boast whether its creature attacked, for power-up whether its
/// permanent entered this turn and the cost it reduces. "For the first time each turn" on a
/// trigger `event` of a player's life reads whether that player gained life this turn, or how
/// much they lost, and one of becoming a target reads whose spells and abilities targeted the
/// ability's object. "Do this only once each turn" reads and writes the abilities used.
#[cold]
#[inline(never)]
pub(super) fn limit_facts(limit: Limit, event: Option<TriggerEvent>) -> Capabilities {
    let used = Capability::AbilityUsedThisTurn.bit();
    match limit {
        Limit::FirstTimeEachTurn => match event {
            Some(TriggerEvent::GainsLife) => used | Capability::LifeGained.bit(),
            Some(TriggerEvent::LosesLife) => used | Capability::LifeLost.bit(),
            Some(event) if event.targets_with_either() => used | Capability::TargetedThisTurn.bit(),
            _ => used,
        },
        Limit::Boast => used | Capability::AttackedThisTurn.bit(),
        Limit::PowerUp => {
            used | Capability::AbilityCostReduction.bit() | Capability::EnteredThisTurn.bit()
        }
        Limit::None
        | Limit::OnceEachTurn
        | Limit::TwiceEachTurn
        | Limit::ThriceEachTurn
        | Limit::EachTurnUpToAmount
        | Limit::DoOnceEachTurn
        | Limit::Exhaust
        | Limit::Once => used,
    }
}
