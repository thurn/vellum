//! Starting positions and game actions that exercise a card's abilities. Recipes change
//! only their own starting positions, so ordinary openings keep their original setup.

use vellum_card::mana::Kinds;
use vellum_card::{
    Ability, AbilityCost, AbilityKind, AbilitySources, Act, Amount, CardDef, CastNumber,
    Comparison, Condition, CounterKind, DealtTo, Designation, Draws, Filter, Governed, ManaChange,
    Objects, Players, Replaced, Rewrite, Seat, Subject, TargetKind, Trigger, TriggerEvent, Types,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1};

use super::position::Place;
use crate::{CARDS, props};

mod ability_costs;
mod acts;
mod attached_bans;
mod attackers;
mod battles;
mod conditions;
mod counter_payments;
mod delayed;
mod designation;
mod extra_turns;
mod graveyard;
mod named_costs;
mod opening;
mod permanents;
mod permits;
mod replacement;
mod rules;
mod spells;
mod stack;
mod unreached;

pub(super) use ability_costs::{
    activation_openings, counted_counter_openings, last_activation_cost_openings,
    late_activation_cost_openings, whole_cost_openings,
};
use attackers::attacker_target_recipes;
pub(super) use attackers::attacker_targets;
use conditions::{conditional_dig_recipes, needed_of_the_defender, small_hand};
pub(super) use counter_payments::counter_payment_setup;
pub(super) use delayed::next_delayed_step;
use graveyard::{graveyard, graveyard_grants, graveyard_recipe};
pub(super) use graveyard::{graveyard_casting_option_openings, with_trigger_graveyard_targets};
use named_costs::named_cost_recipes;
pub(super) use opening::{
    Opening, cast_partner, colorless_ability_spender, commander_mana, given_foretell_openings,
    lands_for_mana_spent, last_mana_openings, late_mana_openings, make_token_beside, mana_payment,
    needs_no_target, one_colored_spell, priced_mana_openings, product_openings, restricted_card,
    source_name, spent_kind_openings, spent_mana_openings, tapped_sacrifice_openings,
    token_activation_openings, unaimed_partner, unblocked_return_openings,
};
pub(in crate::derive) use opening::{matches, matches_land, open_recipe};
pub(super) use permanents::{
    add as add_permanent_openings, counted_permanents, named_copies, split_casts,
};
use permits::casting_permission;
use replacement::replacement;
pub(in crate::derive) use replacement::{exiled_instead_openings, extra_replacement_openings};
pub(in crate::derive) use rules::{add_lands_for, cost_partner, counted, plain_cards, plain_match};
pub(super) use rules::{extra_rule_openings, rule_openings};
pub(super) use spells::{casting_option_and_free_cast_openings, exact_alternative_openings};
pub(super) use stack::{
    openings as stack_openings, spell_target_openings, spell_target_unavailable,
};

pub(super) use unreached::{
    openings as unreached_openings, position as unreached_position, spliced as spliced_opening,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::derive) enum Recipe {
    PlaySource,
    PayWithLinkedMana,
    Attack(Seat),
    /// The source attacks into two untapped ground creatures, which may each block it.
    AttackIntoBlockers,
    AttackWithout(Filter),
    /// A spell or ability that targets a creature by its combat role, tried in `step` of
    /// `attacker`'s combat: the declare attackers step, or the declare blockers step for a
    /// filter that names blocking or blocked creatures, which exist only once blockers are
    /// declared.
    TargetAttacker {
        attacker: Seat,
        action: CombatAction,
        step: TurnStep,
        through_damage: bool,
    },
    ActivateWithGraveyardTarget(u8, Filter),
    /// So many different types among these, in cards in the graveyard.
    WithGraveyardTypes(u8, Types),
    WithGraveyardCards(Filter, u8),
    DigWithGraveyard(&'static Condition),
    Step(Seat, TurnStep),
    BeginTurnWithTappedSource,
    /// Begin the opponent's turn with the source tapped.
    BeginOpponentsTurnWithTappedSource,
    Chapter(u8),
    ClassLevel(u8),
    Cast(Seat, Filter, Zone, u8),
    CastWithManaValueLimit,
    /// Cast this card, whose mana value a ban on even or odd ones leaves to the player.
    CastBesideParityBan(Seat, &'static str),
    CastAfterNaming {
        player: Seat,
        extra: u8,
        named: bool,
    },
    PlayLand(Seat, Filter),
    TapLandForMana(Filter, u8),
    Draw(Seat),
    DrawFromShortLibrary(Seat),
    DrawWithSmallHand(Seat, u8),
    Discard(Seat, Filter),
    /// The opponent's spell has the source's owner discard cards.
    DiscardedByOpponent,
    MillBatch(Seat, Filter),
    GainLife(Seat),
    /// The player gains life with a creature of theirs other than the source on the
    /// battlefield, which the life-gain spell moves.
    GainLifeBeside(Seat),
    LoseLife(Seat, u8),
    ExileCreature,
    Escape,
    Retrace,
    Mayhem,
    /// The player draws a card with a land card in their graveyard, to which the source grants
    /// dredge.
    Dredge,
    /// The player casts an instant or sorcery card the filter accepts from their graveyard with
    /// the flashback the source grants it.
    Flashback(Filter),
    /// The player activates the ability the source gives a card the filter accepts in their graveyard
    /// ([`Modification::GrantToCards`](vellum_card::Modification::GrantToCards)).
    GivenToCards(Filter),
    PermitFromGraveyard(Option<u8>),
    PermitFromExile,
    /// The card's controller uses a permission for a card it exiled in their next turn.
    PermitFromExileNextTurn,
    DamageCreature,
    DamagePlayer,
    /// Deal lethal damage to the replacement's controller.
    LethalDamage,
    Destroy(Seat),
    RemoveSource,
    /// Player 0 casts the source for the casting option at this index, then puts it into
    /// their library with a sorcery of their own: it leaves the battlefield without dying
    /// while that cost counts as paid.
    RemoveSourceCastFor(u8),
    /// A spell cast by this player targets the source.
    TargetSource(Seat),
    /// The opponent casts Lightning Bolt at the source, which is dealt damage.
    BoltSource,
    /// The player casts Lightning Bolt at the other player twice in a turn: two crimes.
    Crimes(Seat),
    /// The player casts Enraged Huorn, whose entering makes the Ring tempt them.
    RingTempts(Seat),
    /// The player activates Arcane Investigator's ability, which rolls a d20.
    RollDie(Seat),
    /// The player activates the abilities of three Tavern Swindlers, each of which flips a coin.
    FlipCoins(Seat),
    /// The player casts Lightning Bolt and copies it with Fork.
    CopySpell(Seat),
    /// The player performs the act with a spell of their own: a scry, a surveil, a search of
    /// their library.
    Act(Seat, Act),
    /// The player spends at least `n` mana casting spells this turn.
    Expend(Seat, u8),
    CreateTokens(Seat),
    CastPlaneswalker,
    ReturnCreature,
    Mutate,
    RemoveLastCounter(CounterKind),
    /// The source begins its controller's turn with one counter of the kind, for an upkeep
    /// ability that removes it.
    UpkeepWithLastCounter(CounterKind),
    /// The source, a battle with one defense counter, beside a creature of its controller's
    /// that may attack it: combat damage removes its last counter (see CR 120.3h).
    DefeatBattle,
    /// Player 0 attacks beside a battle of theirs that the opponent protects.
    AttackBattle,
    WithoutPermanent(Filter),
    ObserveState,
    EmptyHand,
    /// Player 0 activates Jayemdae Tome's ability, whose cost a static ability of the source
    /// reduces: after casting the source on the Tome when `attach`, as an Aura it enchants.
    ActivateReduced {
        attach: bool,
    },
    /// The player unlocks the second door of a Room of theirs beside the source.
    FullyUnlockRoom(Seat),
    /// Player 0 casts the source, an Aura, on a creature of this player's, then attacks.
    EnchantThenAttack(Seat),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::derive) enum CombatAction {
    Cast,
    Activate(u8),
    /// Cast for the face's casting option at this index, as sneak's, which is offered only in
    /// its caster's declare blockers step with an unblocked attacker to return (CR 702.190a).
    /// In the main phase after combat it is freerunning's, whose attacker is an Assassin
    /// (CR 702.173a).
    CastWith(u8),
}

pub(super) fn players(whose: Players) -> &'static [Seat] {
    match whose {
        Players::You => &[P0],
        Players::EachOpponent => &[P1],
        // Contextual player references are checked by the engine when the event occurs.
        _ => &[Seat::P0, Seat::P1],
    }
}

fn on(event: Trigger, recipe: impl Fn(Seat) -> Recipe) -> Vec<Recipe> {
    players(event.whose).iter().copied().map(recipe).collect()
}

/// Exhaustive so a new trigger event must say how to produce it.
#[allow(clippy::too_many_lines)] // One arm per trigger event.
fn trigger(event: Trigger) -> Vec<Recipe> {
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
        TriggerEvent::Enters | TriggerEvent::EntersUntapped => {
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
        TriggerEvent::Dies | TriggerEvent::DiesOrExiled | TriggerEvent::Leaves
            if matches!(event.subject, Subject::This) =>
        {
            vec![Recipe::RemoveSource, Recipe::Destroy(P1)]
        }
        TriggerEvent::Dies
        | TriggerEvent::DiesOrExiled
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
        | TriggerEvent::CombatDamageBatchOrBattle => on(event, |recipient| {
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
        // A Lightning Bolt cast by an opponent targets the player, as each crime does.
        TriggerEvent::CommitsCrime
        | TriggerEvent::YouBecomeTargetOfSpellOrAbility
        | TriggerEvent::YouBecomeTargetOfSpell
        | TriggerEvent::PutOntoStack => on(event, Recipe::Crimes),
        TriggerEvent::RolledDice | TriggerEvent::RolledNatural(_) => on(event, Recipe::RollDie),
        TriggerEvent::WinsCoinFlip | TriggerEvent::LosesCoinFlip => on(event, Recipe::FlipCoins),
        TriggerEvent::RingTempts | TriggerEvent::ChoosesRingBearer => on(event, Recipe::RingTempts),
        // Each act of the set: a player's, a permanent's, or day and night changing.
        TriggerEvent::Acts(acts) => acts::ALL
            .into_iter()
            .filter(|&act| acts.has(act))
            .flat_map(|act| on(event, move |player| Recipe::Act(player, act)))
            .collect(),
        TriggerEvent::Expends(n) => on(event, move |player| Recipe::Expend(player, n)),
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
        TriggerEvent::LosesLife | TriggerEvent::LosesExactLife(_)
            if players(event.whose).contains(&P1) =>
        {
            vec![Recipe::DamagePlayer]
        }
        // These trigger as an instruction runs, which the recipes of its ability reach: a reflexive
        // ability, a designation taken, a room ventured into, counters put, an exploit, a sacrifice
        // (such as a cost), a permanent becoming monstrous and a transform (also as day and night
        // change; only "this" enters or transforms). Miracle triggers as its own card is drawn, and
        // "when you cycle this card" as its own cycling ability is activated. No recipe yet takes a
        // card out of a graveyard, exiles one, returns a permanent to a hand, makes the source's
        // controller lose life, cycles another card, gives an opponent control of a permanent or
        // attaches an object to another's, none gets a player counters or plays the three players it
        // takes for one to leave, and `additional_trigger_openings` casts the creature with backup.
        TriggerEvent::LosesLife
        | TriggerEvent::LosesExactLife(_)
        | TriggerEvent::GetsCounters(_)
        | TriggerEvent::PlayerLoses
        // An activation or damage removes loyalty counters, which other recipes of the card reach.
        | TriggerEvent::CountersRemoved(_)
        | TriggerEvent::ControlChanges { .. }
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
        | TriggerEvent::PutIntoGraveyardByOpponent
        | TriggerEvent::DrawsChosenName
        | TriggerEvent::TurnedFaceUp
        | TriggerEvent::Transforms
        | TriggerEvent::EntersOrTransformsInto
        | TriggerEvent::EntersTransformed
        | TriggerEvent::BecomesTargetOfBackupAbility
        | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
        | TriggerEvent::BecomesTargetOfAbilityOf(_)
        | TriggerEvent::BecomeTargetOfActivatedAbility
        | TriggerEvent::EntersFrom(_)
        | TriggerEvent::EntersFromOrCastFrom(_)
        // Every one is of "this", which the first arm takes.
        | TriggerEvent::EntersCounting(_)
        | TriggerEvent::CastsFrom(_) | TriggerEvent::CastUsingTeamwork
        | TriggerEvent::PlaysFrom { .. }
        | TriggerEvent::Reflexive
        | TriggerEvent::ReturnedByThis | TriggerEvent::CumulativeUpkeepPaid
        | TriggerEvent::Exploits
        | TriggerEvent::ExploitsMatching(_)
        | TriggerEvent::PlaysExiledWithThis
        | TriggerEvent::Trains
        | TriggerEvent::Evolves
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
        | TriggerEvent::TappedForMana
        | TriggerEvent::ManaAbilityResolves
        // An effect puts the permanent onto the battlefield attacking, which no recipe does.
        | TriggerEvent::EntersAttacking
        // `witness::trigger` casts a creature whose own ability its entering triggers.
        | TriggerEvent::AbilityTriggers {
            cause: vellum_card::Cause::Entering,
        }
        | TriggerEvent::FinalSagaChapterResolves
        | TriggerEvent::DestroyedByOpponentSpellOrAbility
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

fn recipes(def: &'static CardDef, place: Place) -> Vec<Recipe> {
    let (face, zone) = match place {
        Place::Battlefield(face) => (def.face(face), Zone::Battlefield),
        Place::Hand => (def.front(), Zone::Hand),
        Place::Graveyard => (def.front(), Zone::Graveyard),
        Place::Exile => (def.front(), Zone::Exile),
        Place::Mana(..) => return vec![],
    };
    let mut recipes = Vec::new();
    if place == Place::Hand {
        named_cost_recipes(face.abilities, &mut recipes);
        recipes.extend(combat_cost_recipes(face));
        if let Some(condition) = face.cast_condition {
            recipes.extend(spells::cast_during_combat(condition));
        }
    }
    for (index, ability) in face.abilities.iter().enumerate() {
        recipes.extend(attacker_target_recipes(place, ability, index));
        if place == Place::Hand
            && ability
                .product()
                .iter()
                .any(|term| term.kinds == Kinds::ColorsOfExiledWithThis)
        {
            recipes.push(Recipe::PayWithLinkedMana);
        }
        if let Designation::LevelUp(level) = ability.designation()
            && matches!(place, Place::Battlefield(_))
        {
            recipes.push(Recipe::ClassLevel(level));
        }
        if let Some(triggered) = ability.trigger()
            && (ability.zones().contains(zone) && !triggered.delayed
                || place == Place::Hand
                    && (triggered.event == TriggerEvent::Mutates
                        || matches!(triggered.event, TriggerEvent::Dies | TriggerEvent::Leaves)))
        {
            recipes.extend(triggered.events().copied().flat_map(trigger));
            recipes.extend(paid_removal(place, face, ability, triggered));
        }
        if let Some(replaced) = ability.replacement() {
            let works_here = if matches!(replaced.rewrite, Rewrite::Dredge(_)) {
                zone == Zone::Graveyard
            } else {
                ability.zones().contains(zone)
            };
            if works_here {
                recipes.extend(replacement(replaced.replaces));
                if ability.condition().is_some()
                    && let Replaced::Draw(whose, _) = replaced.replaces
                {
                    recipes.extend(
                        players(whose)
                            .iter()
                            .copied()
                            .map(Recipe::DrawFromShortLibrary),
                    );
                }
                if let (Some(condition), Replaced::Draw(whose, _) | Replaced::DrawOfAny(whose)) =
                    (ability.condition(), replaced.replaces)
                    && let Some(count) = small_hand(condition)
                {
                    recipes.extend(
                        players(whose)
                            .iter()
                            .copied()
                            .map(|player| Recipe::DrawWithSmallHand(player, count)),
                    );
                }
            }
        }
        conditional_dig_recipes(ability, place, &mut recipes);
        if let Some(recipe) = casting_permission(ability, place, face.abilities) {
            recipes.push(recipe);
        }
        if !ability.zones().contains(zone) {
            continue;
        }
        if matches!(place, Place::Battlefield(_)) && ability.kind() == AbilityKind::Activated {
            let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
            recipes.extend(ability.targets().iter().filter_map(|target| {
                (target.kind == TargetKind::GraveyardCard)
                    .then_some(Recipe::ActivateWithGraveyardTarget(index, target.filter))
            }));
        }
        if let Some(ManaChange::ReplaceIfAtLeast {
            tapped, min_amount, ..
        }) = ability.changes_mana()
            && matches!(place, Place::Battlefield(_))
        {
            recipes.push(Recipe::TapLandForMana(*tapped, *min_amount));
        }
        rule_and_layer_recipes(ability, place, &mut recipes);
    }
    let mut unique = Vec::new();
    for recipe in recipes {
        if !unique.contains(&recipe) {
            unique.push(recipe);
        }
    }
    unique
}

/// A trigger on the source leaving or dying that works only if a cost was paid for it ("if
/// its blitz cost was paid") needs the source cast from hand for that cost before it leaves.
fn paid_removal(
    place: Place,
    face: &vellum_card::Face,
    ability: &Ability,
    trigger: &Trigger,
) -> Option<Recipe> {
    if place != Place::Hand
        || !matches!(trigger.event, TriggerEvent::Dies | TriggerEvent::Leaves)
        || !matches!(trigger.subject, Subject::This)
    {
        return None;
    }
    let Some(&Condition::Paid(kind)) = ability.condition() else {
        return None;
    };
    let index = face
        .casting
        .iter()
        .position(|option| option.kind() == Some(kind))?;
    u8::try_from(index).ok().map(Recipe::RemoveSourceCastFor)
}

/// The casts that show a ban on casting by mana value. Beside a ban on odd or even ones, each player
/// casts a spell it leaves them: of the banned parity only for a player the ban is not for.
fn casts_under_limit(whose: Players, spells: Filter) -> Vec<Recipe> {
    if !spells.has_mana_value_parity() {
        return vec![Recipe::CastWithManaValueLimit];
    }
    let left_to = |player| {
        let banned = players(whose).contains(&player);
        [props::VANILLA.card, props::FLASH_CREATURE.card]
            .into_iter()
            .find(|card| {
                CARDS
                    .get(card)
                    .is_some_and(|def| matches(spells, def, player, Zone::Hand) != banned)
            })
            .map(|card| Recipe::CastBesideParityBan(player, card))
    };
    [P0, P1].into_iter().filter_map(left_to).collect()
}

fn rule_and_layer_recipes(ability: &Ability, place: Place, recipes: &mut Vec<Recipe>) {
    // Toxic gives poison counters only when its creature deals combat damage to a player
    // (CR 702.164c), which an unblocked branch of an attack by player 0 does.
    if ability.toxic_value().is_some() && matches!(place, Place::Battlefield(_)) {
        recipes.push(Recipe::Attack(P0));
    }
    if let Some(rule) = ability.rule() {
        match rule.what {
            // An Aura's ban on the creature it enchants needs the Aura cast on one.
            Governed::Block(Objects::AttachedTo)
            | Governed::Attack(Objects::AttachedTo)
            | Governed::AttackOrBlock(Objects::AttachedTo) => {
                recipes.extend([Recipe::EnchantThenAttack(P0), Recipe::EnchantThenAttack(P1)]);
            }
            // Blocking rules need an attacker. A rule allowing multiple blocks is
            // checked after the first block, even with no other attacker to block.
            Governed::Block(_)
            | Governed::BlockAnyNumber(_)
            | Governed::BlockAdditional(..)
            | Governed::BlockAdditionalAmount(..)
            | Governed::ReachAgainst(..)
            | Governed::BlocksShadow(_)
            | Governed::BlockDespiteLandwalk(_)
            | Governed::BlocksOnly { .. } => {
                recipes.push(Recipe::Attack(P1));
            }
            Governed::BlockSameSector => recipes.push(Recipe::Attack(P0)),
            Governed::Attack(_) if let Some(filter) = needed_of_the_defender(ability) => {
                recipes.push(Recipe::AttackWithout(filter));
            }
            // A ban on both is seen when its creature's controller attacks and when it blocks.
            Governed::AttackOrBlock(_)
            | Governed::CombatCostOn(Objects::This, _)
            | Governed::CombatCostOnBy(Objects::This, _) => {
                recipes.extend([Recipe::Attack(P0), Recipe::Attack(P1)]);
            }
            Governed::Attack(_)
            | Governed::BlockedBy { .. }
            | Governed::RequireBlock { .. }
            | Governed::AttackDespiteDefender(_)
            | Governed::AssignsCombatDamage { .. } => {
                recipes.push(Recipe::Attack(P0));
            }
            Governed::UntapInUntapStep(_) => recipes.push(Recipe::BeginTurnWithTappedSource),
            Governed::UntapDuringUntapStepOf { .. } | Governed::DrawDuringDrawStepOf(_) => {
                recipes.push(Recipe::BeginOpponentsTurnWithTappedSource);
            }
            Governed::AbilityCosts(AbilityCost { sources, .. })
            | Governed::AbilityCostsBy {
                cost: AbilityCost { sources, .. },
                ..
            } => match sources {
                AbilitySources::AttachedTo => {
                    recipes.push(Recipe::ActivateReduced { attach: true });
                }
                AbilitySources::Any => recipes.push(Recipe::ActivateReduced { attach: false }),
                AbilitySources::Matching(_)
                | AbilitySources::Others(_)
                | AbilitySources::ChosenPermanent
                | AbilitySources::GraveyardMatching(_)
                | AbilitySources::InZone(_)
                | AbilitySources::Named(_)
                | AbilitySources::PowerUp => {}
            },
            Governed::CastSpells(spells)
                if matches!(place, Place::Battlefield(_)) && rule.limits_cast_mana_value() =>
            {
                recipes.extend(casts_under_limit(rule.players, spells));
            }
            _ => {}
        }
    }
    if let Some(layer) = ability.layer() {
        recipes.extend(graveyard_grants(layer));
        match layer.condition {
            Some(Condition::Compare(
                Amount::Life(whose) | Amount::Fewest(whose, &Amount::Life(Players::You)),
                _,
                Amount::Fixed(n),
            )) => {
                recipes.extend(players(whose).iter().map(|&p| Recipe::LoseLife(p, n)));
            }
            Some(Condition::Compare(
                Amount::Count(Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: Players::You,
                    filter: Filter::Any,
                }),
                Comparison::Equal,
                Amount::Fixed(0),
            )) if matches!(place, Place::Battlefield(_)) => {
                recipes.push(Recipe::EmptyHand);
            }
            _ => {}
        }
    }
    if matches!(place, Place::Battlefield(_)) {
        recipes.extend(
            ability
                .condition()
                .into_iter()
                .chain(ability.layer().and_then(|layer| layer.condition.as_ref()))
                .filter_map(graveyard_recipe),
        );
    }
}

/// Cast the face from a hand for each casting option that needs player 0's combat: sneak's, in
/// their declare blockers step with an unblocked attacker of theirs to return, through combat
/// damage so that a creature entering attacking deals it, and freerunning's and prowl's, in the
/// main phase after a creature of theirs may have dealt combat damage.
fn combat_cost_recipes(face: &vellum_card::Face) -> impl Iterator<Item = Recipe> + '_ {
    use vellum_card::CostKeyword::{Freerunning, Prowl};
    let recipe = |(index, option): (usize, &vellum_card::CastingOption)| {
        let keyword = option.cost_keyword()?;
        let step = if keyword.window().is_some() {
            TurnStep::DeclareBlockers
        } else if matches!(keyword, Freerunning | Prowl) {
            TurnStep::PostcombatMain
        } else {
            return None;
        };
        Some(Recipe::TargetAttacker {
            attacker: P0,
            action: CombatAction::CastWith(u8::try_from(index).ok()?),
            step,
            through_damage: step == TurnStep::DeclareBlockers,
        })
    };
    face.casting.iter().enumerate().filter_map(recipe)
}

pub(super) fn openings(def: &'static CardDef) -> Vec<Opening> {
    Place::of(def)
        .into_iter()
        .flat_map(|place| {
            recipes(def, place)
                .into_iter()
                .filter_map(move |recipe| open_recipe(def, place, recipe))
                .chain(designation::openings(def, place))
        })
        .collect()
}

/// Play the same event for the player the trigger ignores. A recipe independent of
/// the player (such as playing the source itself) already ran in the ordinary openings.
pub(super) fn opposite_player(def: &'static CardDef, place: Place, event: Trigger) -> Vec<Opening> {
    let other = match event.whose {
        Players::You => Players::EachOpponent,
        Players::EachOpponent => Players::You,
        _ => return Vec::new(),
    };
    let usual = trigger(event);
    trigger(event.whose(other))
        .into_iter()
        .filter(|recipe| !usual.contains(recipe))
        .filter_map(|recipe| open_recipe(def, place, recipe))
        .map(|mut opening| {
            // The original card should do nothing. Keep that outcome for comparison.
            opening.stimuli.push(super::play::Stimulus::Keep);
            opening
        })
        .collect()
}

/// The openings that exercise the rule change or layer effect of a static ability.
pub(super) fn static_openings(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
) -> Vec<Opening> {
    let mut recipes = Vec::new();
    rule_and_layer_recipes(ability, place, &mut recipes);
    let open = |recipe| open_recipe(def, place, recipe);
    recipes.into_iter().filter_map(open).collect()
}

/// The openings that make `event` happen, but the one that plays the source itself, which
/// [`open_recipe`] leaves to the ordinary openings.
pub(super) fn event_openings(def: &'static CardDef, place: Place, event: Trigger) -> Vec<Opening> {
    let open = |recipe| open_recipe(def, place, recipe);
    trigger(event).into_iter().filter_map(open).collect()
}

/// A discard without cycling distinguishes the two events even though cycling
/// also discards a card as its cost.
pub(super) fn discard(def: &'static CardDef, place: Place, player: Seat) -> Option<Opening> {
    open_recipe(def, place, Recipe::Discard(player, Filter::Any))
}

#[cfg(test)]
mod tests;
