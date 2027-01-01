//! Starting positions and game actions that exercise a card's abilities. Recipes change
//! only their own starting positions, so ordinary openings keep their original setup.

use vellum_card::mana::Kinds;
use vellum_card::{
    Ability, AbilityCost, AbilityKind, AbilitySources, Act, Amount, CardDef, Comparison, Condition,
    CounterKind, Designation, Filter, Governed, ManaChange, Objects, Players, Replaced, Rewrite,
    Seat, Subject, Subtype, TargetKind, Trigger, TriggerEvent, Types,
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
mod situations;
mod spells;
mod stack;
mod timed;
mod triggers;
mod unplayed;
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
pub(super) use situations::situation_openings;
pub(super) use spells::{casting_option_and_free_cast_openings, exact_alternative_openings};
pub(super) use stack::{
    openings as stack_openings, spell_target_openings, spell_target_unavailable,
};
pub(super) use timed::{discard_opening, timed_openings};
use triggers::{on, trigger};
pub(super) use unplayed::openings as unplayed_openings;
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
    /// The player activates an ability by spending at least `n` mana.
    ActivateFor(Seat, u8),
    /// The player casts Lightning Bolt with the mana of a permanent of the subtype.
    PayFrom(Seat, Subtype),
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
        Players::You | Players::YouAnd(Players::EachTeammate) => &[P0],
        Players::EachOpponent => &[P1],
        // Contextual player references are checked by the engine when the event occurs.
        _ => &[Seat::P0, Seat::P1],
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
        recipes.extend(spells::combat_casts(face));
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
            | Governed::AttackCostOn(Objects::AttachedTo, _)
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
            | Governed::BlocksAsThoughShadow(_)
            | Governed::BlockDespiteLandwalk(_)
            | Governed::BlocksOnly { .. }
            | Governed::BlockCostAgainst {
                blockers: Objects::This,
                ..
            } => {
                recipes.push(Recipe::Attack(P1));
            }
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
            | Governed::AttackCostOn(..)
            | Governed::BlockSameSector
            | Governed::BlockDespite(_)
            | Governed::BlockCostAgainst { .. }
            | Governed::BlockedBy { .. }
            | Governed::RequireBlock { .. }
            | Governed::MustBlockBy { .. }
            | Governed::AttackDespiteDefender(_)
            | Governed::AttackAsThoughHasty { .. }
            | Governed::AttackDespiteDefenderAgainst(_)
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
            } => recipes.extend(activates_reduced(sources)),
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

/// The activation that shows a changed cost of the abilities of `sources`.
fn activates_reduced(sources: AbilitySources) -> Option<Recipe> {
    match sources {
        AbilitySources::AttachedTo => Some(Recipe::ActivateReduced { attach: true }),
        AbilitySources::Any => Some(Recipe::ActivateReduced { attach: false }),
        AbilitySources::Matching(_)
        | AbilitySources::Others(_)
        | AbilitySources::ChosenPermanent
        | AbilitySources::GraveyardMatching(_)
        | AbilitySources::InZone(_)
        | AbilitySources::Named(_)
        | AbilitySources::PowerUp => None,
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
