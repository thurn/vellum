//! What makes each trigger event happen: the recipes for a triggered ability.

use vellum_card::{
    Amount, CastNumber, Condition, CounterKind, DealtTo, Draws, Filter, ManaEvent, Objects, Seat,
    Subject, Trigger, TriggerEvent,
};

use super::{P0, P1, Recipe, TurnStep, Zone, acts, graveyard, opening, players};

pub(super) fn on(event: Trigger, recipe: impl Fn(Seat) -> Recipe) -> Vec<Recipe> {
    players(event.whose).iter().copied().map(recipe).collect()
}

/// Exhaustive so a new trigger event must say how to produce it.
#[allow(clippy::too_many_lines)] // One arm per trigger event.
pub(super) fn trigger(event: Trigger) -> Vec<Recipe> {
    let filter = match event.subject {
        Subject::Carried(_) => return Vec::new(),
        Subject::This | Subject::AttachedTo | Subject::AttackingYouOrYourPlaneswalkers => {
            Filter::Any
        }
        Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => filter,
    };
    match event.event {
        TriggerEvent::Enters
        | TriggerEvent::EntersUntapped
        | TriggerEvent::EntersCounting(_)
        | TriggerEvent::EntersAttached(_)
        | TriggerEvent::EntersOrTransformsInto
        | TriggerEvent::Casts
        | TriggerEvent::CastsFrom(Zone::Hand)
            if matches!(event.subject, Subject::This) =>
        {
            // A trigger on "this" must ignore another permanent entering, so a land
            // played beside the source is an opening too.
            let mut recipes = vec![Recipe::PlaySource];
            if matches!(
                event.event,
                TriggerEvent::Enters
                    | TriggerEvent::EntersUntapped
                    | TriggerEvent::EntersCounting(_)
            ) {
                recipes.push(Recipe::PlayLand(P0, Filter::Any));
            }
            recipes
        }
        TriggerEvent::Enters
        | TriggerEvent::EntersUntapped
        | TriggerEvent::PutOntoBattlefieldBy => {
            let mut recipes = on(event, |player| Recipe::PlayLand(player, filter));
            recipes.extend(on(event, |player| {
                Recipe::Cast(player, filter, Zone::Battlefield, 1)
            }));
            if matches!(event.subject, Subject::Another(_) | Subject::ThisOr(_)) {
                recipes.push(Recipe::PlaySource);
            }
            recipes
        }
        // A land played, and the source played first for "another land".
        TriggerEvent::PlaysLand => {
            let mut recipes = on(event, |player| Recipe::PlayLand(player, filter));
            if matches!(event.subject, Subject::Another(_)) {
                recipes.push(Recipe::PlaySource);
            }
            recipes
        }
        TriggerEvent::Dies
        | TriggerEvent::DiesOrExiled
        | TriggerEvent::DiesOrPutIntoCommandZone
        | TriggerEvent::Leaves
            if matches!(event.subject, Subject::This) =>
        {
            vec![Recipe::RemoveSource, Recipe::Destroy(P1)]
        }
        TriggerEvent::Dies
        | TriggerEvent::DiesOrExiled
        | TriggerEvent::DiesOrPutIntoCommandZone
        | TriggerEvent::DiesTotalingPower
        | TriggerEvent::Leaves => on(event, |player| {
            Recipe::Destroy(if player == P0 { P1 } else { P0 })
        }),
        // Attacking taps the attacker, and the untap step untaps the source tapped before it.
        // An attack is also what "attacks and isn't blocked" needs, which a branch with a
        // blocker available leaves unblocked: two blockers would only ask how the attacker
        // divides its damage, which the oracles do not answer alike.
        TriggerEvent::Attacks
        | TriggerEvent::AbilityTriggers {
            cause: vellum_card::Cause::Attacking,
        }
        | TriggerEvent::PlayerAttacks(_)
        | TriggerEvent::AttacksWith(_)
        | TriggerEvent::AttacksWithOther(_)
        | TriggerEvent::AttacksWithAtLeast(..)
        | TriggerEvent::AttacksAndIsntBlocked
        | TriggerEvent::BecomesTapped
        // The tap that its "if" leaves out. The witnesses tap a creature another way.
        | TriggerEvent::BecomesTappedNotAttacking => on(event, Recipe::Attack),
        // An attack on the opponent or on a battle, which the branches choose between.
        TriggerEvent::AttacksBattle => vec![Recipe::AttackBattle],
        TriggerEvent::BecomesUntapped | TriggerEvent::UntapsInUntapStep => {
            vec![Recipe::BeginTurnWithTappedSource]
        }
        TriggerEvent::Blocks { .. } => vec![Recipe::Attack(P1)],
        // Two possible blockers, so a branch blocks with both and shows once-per-creature
        // apart from once-per-blocker.
        TriggerEvent::BecomesBlocked { .. } | TriggerEvent::BecomesBlockedByAtLeast(_) => vec![Recipe::AttackIntoBlockers],
        TriggerEvent::BlocksOrBecomesBlocked { .. } | TriggerEvent::BlocksOrBecomesBlockedOnce => {
            vec![Recipe::AttackIntoBlockers, Recipe::Attack(P1)]
        }
        // Damage to a battle removes its defense counters, and its controller may attack it.
        TriggerEvent::LastCounterRemoved(CounterKind::Defense) => vec![Recipe::DefeatBattle],
        // An ability of the face that removes the counter, activated or at the upkeep.
        TriggerEvent::LastCounterRemoved(kind) => vec![
            Recipe::RemoveLastCounter(kind),
            Recipe::UpkeepWithLastCounter(kind),
        ],
        // For combat damage the trigger's player is the recipient, and an attack is the damage
        // to a player every creature can deal.
        TriggerEvent::DealsDamage {
            to: DealtTo::Player | DealtTo::PlayerOrPlaneswalker | DealtTo::PlayerOrBattle,
            ..
        }
        | TriggerEvent::CombatDamageBatch
        | TriggerEvent::CombatDamageBatchOrBattle
        | TriggerEvent::CombatDamageToPlayersTogether(_)
        | TriggerEvent::OpponentsHitTogether => on(event, |recipient| {
            Recipe::Attack(if recipient == P0 { P1 } else { P0 })
        }),
        TriggerEvent::Step(step) | TriggerEvent::FirstStep(step) => {
            on(event, |player| Recipe::Step(player, step))
        }
        TriggerEvent::MainPhase => on(event, |player| {
            Recipe::Step(player, TurnStep::PostcombatMain)
        }),
        TriggerEvent::CreatesTokens | TriggerEvent::CreatesTokenEach => {
            on(event, Recipe::CreateTokens)
        }
        TriggerEvent::Casts | TriggerEvent::CastsFrom(Zone::Hand) | TriggerEvent::CastsOrCopies => {
            let count = event.cast_number.map_or(1, CastNumber::number);
            let mut recipes = on(event, |player| {
                Recipe::Cast(player, filter, Zone::Stack, count)
            });
            if event.event == TriggerEvent::CastsOrCopies {
                recipes.extend(on(event, Recipe::CopySpell));
            }
            recipes
        }
        TriggerEvent::Copies => on(event, Recipe::CopySpell),
        // A Lightning Bolt cast by an opponent targets the player, as each crime does.
        TriggerEvent::CommitsCrime
        | TriggerEvent::YouBecomeTargetOfSpellOrAbility
        | TriggerEvent::YouBecomeTargetOfSpell
        | TriggerEvent::PutOntoStack
        | TriggerEvent::ChoosesTargets => on(event, Recipe::Crimes),
        TriggerEvent::RolledDice
        | TriggerEvent::DiceKept
        | TriggerEvent::NaturalMaximum
        | TriggerEvent::RolledNatural(_)
        | TriggerEvent::RolledValue(_)
        | TriggerEvent::RolledDieInRange { .. }
        | TriggerEvent::RolledNthDie(_)
        | TriggerEvent::RollsDie
        | TriggerEvent::RolledAtLeast(_) => on(event, Recipe::RollDie),
        TriggerEvent::WinsCoinFlip | TriggerEvent::LosesCoinFlip => on(event, Recipe::FlipCoins),
        TriggerEvent::RingTempts | TriggerEvent::ChoosesRingBearer => on(event, Recipe::RingTempts),
        // Each act of the set: a player's, a permanent's, or day and night changing.
        TriggerEvent::Acts(acts) => acts::recipes(event, acts, filter),
        TriggerEvent::Mana(ManaEvent::Expends(n)) => on(event, move |player| Recipe::Expend(player, n)),
        TriggerEvent::Mana(ManaEvent::ActivatesSpending(n)) => {
            on(event, move |player| Recipe::ActivateFor(player, n))
        }
        TriggerEvent::Mana(ManaEvent::PaidFromSubtype(from)) => {
            on(event, move |player| Recipe::PayFrom(player, from))
        }
        TriggerEvent::Discards => on(event, |player| Recipe::Discard(player, filter)),
        TriggerEvent::DiscardedByOpponent => vec![Recipe::DiscardedByOpponent],
        TriggerEvent::PutIntoGraveyard { from } => graveyard(event, from, filter),
        TriggerEvent::PutIntoGraveyardFrom(zones) => graveyard::from_zones(event, zones, filter),
        // A draw outside the draw step reaches the second card of a turn, and an `n`th card
        // trigger it doesn't reach is a scenario in which nothing triggers.
        TriggerEvent::Draws(Draws::FirstInDrawStep) => {
            on(event, |player| Recipe::Step(player, TurnStep::Draw))
        }
        TriggerEvent::Draws(
            Draws::Each
            | Draws::Nth(_)
            | Draws::FirstTo(_)
            | Draws::FirstExceptDrawStepFirst
            | Draws::FirstEachTurn
            | Draws::FromCyclingOtherNonland,
        ) => on(event, Recipe::Draw),
        TriggerEvent::Draws(Draws::ExceptFirstInDrawStep) => {
            let mut recipes = on(event, Recipe::Draw);
            recipes.extend(on(event, |player| Recipe::Step(player, TurnStep::Draw)));
            recipes
        }
        TriggerEvent::BecomesTarget
        | TriggerEvent::BecomesTargetOfSpell
        | TriggerEvent::BecomesTargetOfSpellPermanent
        | TriggerEvent::BecomesTargetOfSpellOf(_)
        | TriggerEvent::BecomesTargetOfSpellPermanentOf(_)
        | TriggerEvent::BecomesTargetOfSpellOrAbility => on(event, Recipe::TargetSource),
        TriggerEvent::Mutates => vec![Recipe::Mutate],
        TriggerEvent::DealsDamage {
            to: DealtTo::Anything,
            ..
        } => vec![Recipe::Attack(P0)],
        // The source attacks into blockers, or blocks an attacker: combat damage to a creature.
        TriggerEvent::DealsDamage {
            to: DealtTo::Permanent(_),
            ..
        } => vec![Recipe::AttackIntoBlockers, Recipe::Attack(P1)],
        TriggerEvent::IsDealtDamage { to, .. } => opening::dealt_damage(event, to),
        TriggerEvent::IsDealtDamageAtLeast(_) | TriggerEvent::DealtExcessDamage => {
            opening::dealt_damage(event, vellum_card::DamageTaker::Permanent)
        }
        TriggerEvent::DealtExcessNoncombatDamage
        | TriggerEvent::DealsDamage {
            to: DealtTo::SoleTarget(_),
            ..
        } => vec![Recipe::DamageCreature],
        TriggerEvent::GainsLife | TriggerEvent::GainsLifeFromSpell(_) => {
            on(event, Recipe::GainLifeBeside) // Oust, a white sorcery, causes the gain.
        }
        // The opponent is dealt damage by a spell, which makes them lose that much life.
        TriggerEvent::LosesLife
        | TriggerEvent::LosesExactLife(_)
        | TriggerEvent::OpponentsLostLifeTogether
            if players(event.whose).contains(&P1) =>
        {
            vec![Recipe::DamagePlayer]
        }
        // Two creatures leave for one spell of the ability's controller, and one of the opponent's.
        TriggerEvent::ExiledFromHandOrByYou => vec![Recipe::ExileCreature],
        // Triggered by an instruction, lifecycle, or scenario not yet modelled as a recipe.
        TriggerEvent::LosesLife
        | TriggerEvent::LosesExactLife(_)
        | TriggerEvent::Exactly(_)
        | TriggerEvent::ExiledFromLibrary { .. }
        | TriggerEvent::OpponentsLostLifeTogether
        | TriggerEvent::GetsCounters(_)
        | TriggerEvent::PlayerLoses
        // An activation or damage removes loyalty counters, which other recipes of the card reach.
        | TriggerEvent::CountersRemoved(_)
        | TriggerEvent::ControlChanges { .. }
        // A shield must be up first, which another recipe of the card or its scenarios make.
        | TriggerEvent::DamagePreventedTo(_)
        | TriggerEvent::BecomesAttached { .. }
        | TriggerEvent::EntersAttached(_)
        | TriggerEvent::BecomesUnattached
        | TriggerEvent::ReturnedFromGraveyardToHand
        | TriggerEvent::LeavesGraveyard
        | TriggerEvent::LeavesWithoutDying
        | TriggerEvent::ReturnedToHand
        | TriggerEvent::ExiledToCraft
        | TriggerEvent::PutIntoExile { .. }
        | TriggerEvent::PermanentOrCardPutIntoExile { .. }
        | TriggerEvent::BecomesMonstrous
        | TriggerEvent::BecomesRenowned
        | TriggerEvent::Fights
        | TriggerEvent::BecomesPlotted
        | TriggerEvent::PhasesIn
        | TriggerEvent::PhasesOut
        | TriggerEvent::PutIntoGraveyardByOpponent
        | TriggerEvent::VotingFinished
        | TriggerEvent::OpenedAttraction
        | TriggerEvent::Visited
        | TriggerEvent::VisitRoll
        | TriggerEvent::ClaimedPrize
        | TriggerEvent::PutIntoCommandZone
        | TriggerEvent::PutIntoLibrary | TriggerEvent::MillsBatch | TriggerEvent::DrawsChosenName
        | TriggerEvent::TurnedFaceUp
        | TriggerEvent::Transforms
        | TriggerEvent::EntersOrTransformsInto
        | TriggerEvent::EntersTransformed
        | TriggerEvent::BecomesTargetOfBackupAbility
        | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
        | TriggerEvent::BecomesTargetOfAbilityOf(_)
        | TriggerEvent::BecomeTargetOfActivatedAbility
        | TriggerEvent::AbilityTargetingOnly
        | TriggerEvent::EntersFrom(_)
        | TriggerEvent::EntersFromOrCastFrom(_)
        | TriggerEvent::EntersUnplayed
        | TriggerEvent::EntersFromOutsideHand
        // Every one is of "this", which the first arm takes.
        | TriggerEvent::EntersCounting(_)
        | TriggerEvent::CastsFrom(_) | TriggerEvent::CastUsingTeamwork
        | TriggerEvent::PlaysFrom { .. }
        | TriggerEvent::Reflexive
        | TriggerEvent::ReturnedByThis | TriggerEvent::CumulativeUpkeepPaid
        | TriggerEvent::CumulativeUpkeepUnpaid
        | TriggerEvent::PaidAction
        | TriggerEvent::Exploits
        | TriggerEvent::ExploitsMatching(_)
        | TriggerEvent::PlaysExiledWithThis
        | TriggerEvent::PlaysThisWay
        | TriggerEvent::Trains
        | TriggerEvent::Evolves
        | TriggerEvent::Mentors
        | TriggerEvent::Sacrifices
        | TriggerEvent::SacrificedWhileCasting(_)
        | TriggerEvent::Takes(_)
        | TriggerEvent::RevealFirstDraw
        | TriggerEvent::RevealFirstDrawOnYourTurn
        | TriggerEvent::RevealFirstDrawEachTurn
        | TriggerEvent::Miracle
        | TriggerEvent::HauntedCreatureDies
        | TriggerEvent::PutIntoGraveyardByResolving
        | TriggerEvent::Room(_)
        | TriggerEvent::CountersPut(_)
        | TriggerEvent::CountersPutOnAny(_)
        | TriggerEvent::CounterThreshold { .. }
        | TriggerEvent::CountersPutAnywhere
        | TriggerEvent::Cycles
        | TriggerEvent::Taps
        | TriggerEvent::Mana(ManaEvent::TappedForMana | ManaEvent::AbilityResolves)
        // An effect puts the permanent onto the battlefield attacking, which no recipe does.
        | TriggerEvent::EntersAttacking
        // `witness::trigger` casts a creature whose own ability its entering triggers.
        | TriggerEvent::AbilityTriggers {
            cause: vellum_card::Cause::Entering | vellum_card::Cause::OwnEntry | vellum_card::Cause::FinalChapter,
        }
        | TriggerEvent::FinalSagaChapterResolves
        | TriggerEvent::DestroyedByOpponentSpellOrAbility
        | TriggerEvent::Destroyed
        | TriggerEvent::PermanentState { .. } => Vec::new(),
        // A door is unlocked as its half is cast, and by the special action, which the walk
        // from each place of a Room with a locked door takes.
        TriggerEvent::UnlocksDoor => vec![Recipe::PlaySource],
        TriggerEvent::FullyUnlocksRoom => on(event, Recipe::FullyUnlockRoom),
        TriggerEvent::Chapter { first, .. } => vec![Recipe::Chapter(first)],
        TriggerEvent::ClassLevel(level) => vec![Recipe::ClassLevel(level)],
        TriggerEvent::State(condition) => vec![match *condition {
            Condition::Compare(Amount::Counters(Objects::This, kind), _, Amount::Fixed(0)) => {
                Recipe::RemoveLastCounter(kind)
            }
            Condition::Compare(
                Amount::Count(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                _,
                Amount::Fixed(0),
            ) => Recipe::WithoutPermanent(*filter),
            _ => Recipe::ObserveState,
        }],
    }
}
