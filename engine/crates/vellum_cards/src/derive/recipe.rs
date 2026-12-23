//! Starting positions and game actions that exercise a card's abilities. Recipes change
//! only their own starting positions, so ordinary openings keep their original setup.

use std::cell::RefCell;

use vellum_card::mana::Kinds;
use vellum_card::{
    Ability, AbilityCost, AbilityKind, AbilitySources, Act, Amount, Behavior, CardDef, CastNumber,
    ChosenKind, Comparison, Condition, CounterKind, DealtTo, Designation, Draws, Effect, Filter,
    Governed, ManaChange, Objects, Players, Replaced, Rewrite, Seat, SpellCost, Subject, Taken,
    TargetKind, Trigger, TriggerEvent,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Counters, P0, P1};

use super::position::Place;

mod ability_costs;
mod acts;
mod attached_bans;
mod attackers;
mod battles;
mod delayed;
mod designation;
mod graveyard;
mod opening;
mod permanents;
mod permits;
mod replacement;
mod rules;
mod spells;
mod stack;

pub(super) use ability_costs::{activation_openings, late_activation_cost_openings};
use attackers::attacker_target_recipes;
pub(super) use delayed::next_delayed_step;
use graveyard::{graveyard, graveyard_grants, graveyard_recipe};
pub(super) use graveyard::{graveyard_casting_option_openings, with_trigger_graveyard_targets};
pub(super) use opening::{
    Opening, cast_partner, late_mana_openings, priced_mana_openings, product_openings, source_name,
    spent_kind_openings, spent_mana_openings, token_activation_openings, unblocked_return_openings,
};
pub(in crate::derive) use opening::{matches, open_recipe};
pub(super) use permanents::{add as add_permanent_openings, counted_permanents, split_casts};
use permits::casting_permission;
use replacement::replacement;
pub(in crate::derive) use replacement::{exiled_instead_openings, extra_replacement_openings};
pub(in crate::derive) use rules::{counted, plain_cards};
pub(super) use rules::{extra_rule_openings, rule_openings};
pub(super) use spells::casting_option_and_free_cast_openings;
pub(super) use stack::{
    openings as stack_openings, spell_target_openings, spell_target_unavailable,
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
    WithGraveyardTypes(u8),
    WithGraveyardCards(Filter, u8),
    DigWithGraveyard(&'static Condition),
    Step(Seat, TurnStep),
    BeginTurnWithTappedSource,
    Chapter(u8),
    ClassLevel(u8),
    Cast(Seat, Filter, Zone, u8),
    CastWithManaValueLimit,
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
    PermitFromGraveyard(Option<u8>),
    PermitFromExile,
    /// The card's controller uses a permission for a card it exiled in their next turn.
    PermitFromExileNextTurn,
    DamageCreature,
    DamagePlayer,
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
    WithoutPermanent(Filter),
    ObserveState,
    EmptyHand,
    /// Player 0 activates Jayemdae Tome's ability, whose cost a static ability of the source
    /// reduces: after casting the source on the Tome when `attach`, as an Aura it enchants.
    ActivateReduced {
        attach: bool,
    },
    /// Player 0 casts the source, an Aura, from hand on a creature of this player's, then
    /// attacks.
    EnchantThenAttack(Seat),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::derive) enum CombatAction {
    Cast,
    Activate(u8),
    /// Cast for the face's casting option at this index, as sneak's, which is offered only in
    /// its caster's declare blockers step with an unblocked attacker to return (CR 702.190a).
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

/// The counters each possible payer starts with for a payment of any amount of them.
const ANY_AMOUNT_SETUP: u8 = 3;

/// Give each possible payer enough of each kind for the largest optional payment
/// the card can ask for. Other openings start with no counters, so a card that
/// earns counters or skips an unaffordable payment can also show that path.
pub(super) fn counter_payment_setup(def: &CardDef) -> [&'static [Counters]; 2] {
    let counts = RefCell::new([Vec::<Counters>::new(), Vec::new()]);
    for ability in def
        .faces
        .iter()
        .flat_map(|f| f.abilities.iter().chain(f.grants))
    {
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|instruction| {
                let payment = match *instruction {
                    Effect::MayPay { player, cost } => match *cost.parts() {
                        [vellum_card::CostPart::PayCounters(kind, count)] => {
                            Some((player, kind, count))
                        }
                        _ => None,
                    },
                    // Enough for a choice among several amounts, short of every mana value.
                    Effect::MayPayAnyCounters { player, kind } => {
                        Some((player, kind, ANY_AMOUNT_SETUP))
                    }
                    _ => None,
                };
                if let Some((player, kind, count)) = payment
                    && count > 0
                {
                    for &player in players(player) {
                        let counters = &mut counts.borrow_mut()[player.index()];
                        if let Some(existing) = counters.iter_mut().find(|c| c.kind == kind) {
                            existing.count = existing.count.max(count);
                        } else {
                            counters.push(Counters { kind, count });
                        }
                    }
                }
                false
            });
        }
    }
    counts
        .into_inner()
        .map(|c| if c.is_empty() { &[][..] } else { &*c.leak() })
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
                TriggerEvent::Enters | TriggerEvent::EntersUntapped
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
        TriggerEvent::Dies | TriggerEvent::Leaves if matches!(event.subject, Subject::This) => {
            vec![Recipe::RemoveSource, Recipe::Destroy(P1)]
        }
        TriggerEvent::Dies | TriggerEvent::Leaves => on(event, |player| {
            Recipe::Destroy(if player == P0 { P1 } else { P0 })
        }),
        // Attacking taps the attacker, and the untap step untaps the source tapped before it.
        // An attack is also what "attacks and isn't blocked" needs, which a branch with a
        // blocker available leaves unblocked: two blockers would only ask how the attacker
        // divides its damage, which the oracles do not answer alike.
        TriggerEvent::Attacks
        | TriggerEvent::AbilityTriggers { .. }
        | TriggerEvent::PlayerAttacks(_)
        | TriggerEvent::AttacksWith(_)
        | TriggerEvent::AttacksWithOther(_)
        | TriggerEvent::AttacksAndIsntBlocked
        | TriggerEvent::BecomesTapped => on(event, Recipe::Attack),
        TriggerEvent::BecomesUntapped => vec![Recipe::BeginTurnWithTappedSource],
        TriggerEvent::Blocks => vec![Recipe::Attack(P1)],
        // Two possible blockers, so a branch blocks with both and shows once-per-creature
        // apart from once-per-blocker.
        TriggerEvent::BecomesBlocked { .. } => vec![Recipe::AttackIntoBlockers],
        TriggerEvent::BlocksOrBecomesBlocked { .. } => {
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
            to: DealtTo::Player | DealtTo::PlayerOrPlaneswalker,
            ..
        }
        | TriggerEvent::CombatDamageBatch => on(event, |recipient| {
            Recipe::Attack(if recipient == P0 { P1 } else { P0 })
        }),
        TriggerEvent::Step(step) | TriggerEvent::FirstStep(step) => {
            on(event, |player| Recipe::Step(player, step))
        }
        TriggerEvent::MainPhase => on(event, |player| {
            Recipe::Step(player, TurnStep::PostcombatMain)
        }),
        TriggerEvent::CreatesTokens => on(event, Recipe::CreateTokens),
        TriggerEvent::Casts | TriggerEvent::CastsFrom(Zone::Hand) => {
            let count = match event.cast_number {
                None => 1,
                Some(CastNumber::InTurn(count) | CastNumber::ByCaster(count)) => count,
            };
            on(event, |player| {
                Recipe::Cast(player, filter, Zone::Stack, count)
            })
        }
        TriggerEvent::CastsOrCopies => {
            let mut recipes = on(event, |player| Recipe::Cast(player, filter, Zone::Stack, 1));
            recipes.extend(on(event, Recipe::CopySpell));
            recipes
        }
        TriggerEvent::CommitsCrime => on(event, Recipe::Crimes),
        TriggerEvent::RingTempts => on(event, Recipe::RingTempts),
        // Each act of the set: a player's, a permanent's, or day and night changing.
        TriggerEvent::Acts(acts) => [
            Act::Scry,
            Act::Surveil,
            Act::SearchOwnLibrary,
            Act::Crews,
            Act::Saddles,
            Act::BecomesCrewed,
            Act::BecomesSaddled,
            Act::DayNightChanges,
            Act::Airbends,
        ]
        .into_iter()
        .filter(|&act| acts.has(act))
        .flat_map(|act| on(event, move |player| Recipe::Act(player, act)))
        .collect(),
        TriggerEvent::Expends(n) => on(event, move |player| Recipe::Expend(player, n)),
        TriggerEvent::Discards => on(event, |player| Recipe::Discard(player, filter)),
        TriggerEvent::PutIntoGraveyard { from } => graveyard(event, from, filter),
        // A draw outside the draw step reaches the second card of a turn, and an `n`th card
        // trigger it doesn't reach is a scenario in which nothing triggers.
        TriggerEvent::Draws(Draws::Each | Draws::Nth(_) | Draws::FirstTo(_)) => {
            on(event, Recipe::Draw)
        }
        TriggerEvent::Draws(Draws::ExceptFirstInDrawStep) => {
            let mut recipes = on(event, Recipe::Draw);
            recipes.extend(on(event, |player| Recipe::Step(player, TurnStep::Draw)));
            recipes
        }
        TriggerEvent::BecomesTarget
        | TriggerEvent::BecomesTargetOfSpell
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
        TriggerEvent::GainsLife => on(event, Recipe::GainLifeBeside),
        // The opponent is dealt damage by a spell, which makes them lose that much life.
        TriggerEvent::LosesLife if players(event.whose).contains(&P1) => {
            vec![Recipe::DamagePlayer]
        }
        // These trigger as an instruction runs, which the recipes of its ability reach: a
        // reflexive ability, a designation taken, a room ventured into, counters put, an exploit,
        // a sacrifice (such as an activation with a sacrifice cost), a permanent becoming
        // monstrous and a transform (also as day and night change; only "this" enters or
        // transforms). Miracle's ability triggers as its own card is revealed while drawn, which
        // no recipe of another object reaches, and "when you cycle this card" as its own
        // cycling ability is activated, which the recipes of that ability reach. No recipe yet
        // takes a card out of a graveyard, makes the source's controller lose life, or cycles
        // another card.
        TriggerEvent::LosesLife
        | TriggerEvent::LeavesGraveyard
        | TriggerEvent::DiesOrExiled
        | TriggerEvent::BecomesMonstrous
        | TriggerEvent::TurnedFaceUp
        | TriggerEvent::Transforms
        | TriggerEvent::EntersOrTransformsInto
        | TriggerEvent::EntersFrom(_)
        | TriggerEvent::CastsFrom(_)
        | TriggerEvent::PlaysFrom { .. }
        | TriggerEvent::Reflexive
        | TriggerEvent::Exploits
        | TriggerEvent::Sacrifices
        | TriggerEvent::Takes(_)
        | TriggerEvent::Miracle
        | TriggerEvent::Room(_)
        | TriggerEvent::CountersPut(_)
        | TriggerEvent::Cycles
        | TriggerEvent::TappedForMana => Vec::new(),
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
        recipes.extend(window_recipes(face));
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

fn conditional_dig_recipes(ability: &Ability, place: Place, recipes: &mut Vec<Recipe>) {
    if place == Place::Hand
        && ability.kind() == AbilityKind::Spell
        && let Behavior::Data(effect) = ability.body()
    {
        let extra_digs = RefCell::new(recipes);
        effect.any(&|instruction| {
            if let Effect::Dig {
                take: Taken::PutIf { condition, .. },
                ..
            } = *instruction
            {
                extra_digs
                    .borrow_mut()
                    .push(Recipe::DigWithGraveyard(condition));
            }
            false
        });
    }
}

/// Exercises a named cost after the spell enters and its controller chooses the name.
fn named_cost_recipes(abilities: &[Ability], recipes: &mut Vec<Recipe>) {
    if !abilities.iter().any(|ability| {
        ability.replacement().is_some_and(|replacement| {
            matches!(
                replacement.rewrite,
                Rewrite::Choose(ChosenKind::CardName, None)
            )
        })
    }) {
        return;
    }
    for rule in abilities.iter().filter_map(Ability::rule) {
        if let Governed::SpellCosts {
            spells: Filter::Chosen(ChosenKind::CardName),
            change,
        } = rule.what
        {
            let extra = match change {
                SpellCost::More(n) | SpellCost::AtLeast(n) => n,
                SpellCost::Less(_)
                | SpellCost::LessBy(_)
                | SpellCost::MoreBy(_)
                | SpellCost::PerExtraTarget(_) => 0,
            };
            for &player in players(rule.players) {
                for named in [true, false] {
                    recipes.push(Recipe::CastAfterNaming {
                        player,
                        extra,
                        named,
                    });
                }
            }
        }
    }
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
            | Governed::Attack {
                attackers: Objects::AttachedTo,
                ..
            }
            | Governed::AttackOrBlock(Objects::AttachedTo) => {
                recipes.push(Recipe::EnchantThenAttack(P0));
                recipes.push(Recipe::EnchantThenAttack(P1));
            }
            // Blocking rules need an attacker. A rule allowing multiple blocks is
            // checked after the first block, even with no other attacker to block.
            Governed::Block(_) | Governed::BlockAnyNumber(_) | Governed::BlocksOnly { .. } => {
                recipes.push(Recipe::Attack(P1));
            }
            Governed::Attack {
                unless_defender_controls: Some(filter),
                ..
            } => {
                recipes.push(Recipe::AttackWithout(filter));
            }
            // A ban on both is seen when its creature's controller attacks and when it blocks.
            Governed::AttackOrBlock(_) => {
                recipes.push(Recipe::Attack(P0));
                recipes.push(Recipe::Attack(P1));
            }
            Governed::Attack { .. }
            | Governed::BlockedBy { .. }
            | Governed::AttackDespiteDefender(_)
            | Governed::AssignsCombatDamage { .. } => {
                recipes.push(Recipe::Attack(P0));
            }
            Governed::UntapInUntapStep(_) => recipes.push(Recipe::BeginTurnWithTappedSource),
            Governed::AbilityCosts(AbilityCost { sources, .. }) => match sources {
                AbilitySources::AttachedTo => {
                    recipes.push(Recipe::ActivateReduced { attach: true });
                }
                AbilitySources::Any => recipes.push(Recipe::ActivateReduced { attach: false }),
                AbilitySources::Matching(_) | AbilitySources::Named(_) => {}
            },
            Governed::CastSpells(_)
                if matches!(place, Place::Battlefield(_)) && rule.limits_cast_mana_value() =>
            {
                recipes.push(Recipe::CastWithManaValueLimit);
            }
            _ => {}
        }
    }
    if let Some(layer) = ability.layer() {
        recipes.extend(graveyard_grants(layer.modifications));
        match layer.condition {
            Some(Condition::Compare(
                Amount::Life(whose) | Amount::Fewest(whose, &Amount::Life(Players::You)),
                _,
                Amount::Fixed(n),
            )) => {
                recipes.extend(
                    players(whose)
                        .iter()
                        .copied()
                        .map(|p| Recipe::LoseLife(p, n)),
                );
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

fn small_hand(condition: &Condition) -> Option<u8> {
    let Condition::Compare(
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Hand,
            players: Players::You,
            filter: Filter::Any,
        }),
        comparison,
        Amount::Fixed(count),
    ) = *condition
    else {
        return None;
    };
    match comparison {
        Comparison::AtMost => Some(count),
        Comparison::LessThan => count.checked_sub(1),
        _ => None,
    }
}

/// Cast the face from a hand for each casting option that only its window allows: sneak's, in
/// player 0's declare blockers step with an unblocked attacker of theirs to return, through
/// combat damage so that a creature entering attacking deals it.
fn window_recipes(face: &vellum_card::Face) -> impl Iterator<Item = Recipe> + '_ {
    face.casting
        .iter()
        .enumerate()
        .filter_map(|(index, option)| match option {
            vellum_card::CastingOption::Keyed { keyword, .. } if keyword.window().is_some() => {
                u8::try_from(index).ok()
            }
            _ => None,
        })
        .map(|index| Recipe::TargetAttacker {
            attacker: P0,
            action: CombatAction::CastWith(index),
            step: TurnStep::DeclareBlockers,
            through_damage: true,
        })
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

/// A discard without cycling distinguishes the two events even though cycling
/// also discards a card as its cost.
pub(super) fn discard(def: &'static CardDef, place: Place, player: Seat) -> Option<Opening> {
    open_recipe(def, place, Recipe::Discard(player, Filter::Any))
}

pub(super) fn matches_land(def: &CardDef, filter: Filter) -> bool {
    def.front().types.contains(vellum_card::Types::LAND)
        && opening::matches(filter, def, P0, Zone::Battlefield)
}

#[cfg(test)]
mod tests;
