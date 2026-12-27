//! Openings in which a creature that a card bans from combat, or that nothing can block, is the
//! only one that could take part. The player is then asked nothing, and a neighbour of the
//! definition asks them.
//!
//! "Target creature can't block this turn" is shown with the opponent's one untapped creature as
//! a target: player 0 attacks, and no block is offered. "This token can't block" is shown on the
//! opponent's turn with the token as player 0's one creature.

use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, BlockedBy, CardDef, Comparison, Condition, CostAction,
    CostPart, Effect, Filter, Governed, Keywords, Modification, Objects, Players, Stat, Subject,
    Subtype, Tally, TriggerEvent, Types, When,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick};
use vellum_scenario_types::ME;

use super::board;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, with_filter_partners};
use crate::derive::recipe::{self, Opening, source_name};
use crate::derive::witness::trigger::descend_before_end_step;
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let face = match place {
        Place::Battlefield(ix) => def.face(ix),
        _ => def.front(),
    };
    for (i, ability) in face.abilities.iter().enumerate() {
        let Ok(index) = u8::try_from(i) else {
            continue;
        };
        if let Some(ban) = blocking_ban_mode(ability) {
            blocking_ban_openings(def, place, ability, index, ban, out);
        }
        if matches!(place, Place::Battlefield(_))
            && ability.kind() == AbilityKind::Activated
            && bans_a_target_from_attacking(ability)
        {
            attack_ban_openings(def, place, ability, index, out);
        } else if bans_a_target_from_attacking(ability) {
            out.extend(ban_opponents_attack(def, place, ability, index));
        }
        if matches!(place, Place::Battlefield(_)) && makes_unblockable(ability) {
            out.extend(attack_unblockable(def, place, ability, index));
        }
        if must_be_blocked_target(ability) {
            for opening in resolving(def, place, ability, index) {
                attack_must_be_blocked(def, place, ability, &opening, out);
            }
        }
        if place == Place::Hand
            && let Some(Modification::Grant(_)) = granted_ban(face, ability)
        {
            out.push(granted_ban_used(def));
        }
        if let Some(token) = makes(def, ability, &|what| {
            matches!(what, Governed::Block(Objects::This))
        }) {
            for opening in resolving(def, place, ability, index) {
                token_cant_block(def, &opening, token, out);
            }
        }
        let unblockable = |what| matches!(what, Governed::BeBlocked(Objects::This));
        if makes(def, ability, &unblockable).is_some() {
            for mut opening in resolving(def, place, ability, index) {
                opening.label = format!("{} and attack with the token", opening.label);
                opening.stimuli.extend([
                    Stimulus::PassUntil(TURN + 2, TurnStep::EndOfCombat),
                    Stimulus::Keep,
                ]);
                out.push(opening);
            }
        }
    }
    if let Place::Battlefield(_) = place {
        for ability in face.abilities {
            let Some(rule) = ability.rule() else { continue };
            match rule.what {
                Governed::Attack(Objects::All { filter, .. }) if rule.when == When::Never => {
                    out.extend(exempt_attacker(def, place, filter));
                }
                Governed::BlockedBy {
                    attackers: Objects::This,
                    by: BlockedBy::Matching(Filter::Token),
                } => out.extend(attack_into_tokens(def, place)),
                Governed::MustBeBlocked(Objects::This) => {
                    for two in [false, true] {
                        let label = if two {
                            "attack into two blockers"
                        } else {
                            "attack into one blocker"
                        };
                        let mut opening = Opening::new(def, place, label);
                        if two {
                            super::two_untapped_blockers(def, &mut opening);
                        }
                        attack(&mut opening);
                        out.push(opening);
                    }
                }
                _ => {}
            }
        }
    }
}

fn attack(opening: &mut Opening) {
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
}

#[derive(Clone, Copy)]
enum BlockingBan {
    Direct,
    Mode(usize),
}

/// If the ability is an enters trigger cast from hand, finish casting an Aura onto
/// [`props::VANILLA`] and resolve the spell before aiming the trigger's own target.
fn resolve_enters(def: &CardDef, place: Place, ability: &Ability, opening: &mut Opening) {
    if place == Place::Hand
        && ability.kind() == AbilityKind::Triggered
        && !def.front().types.contains(Types::LAND)
    {
        if board::has_subtype(def.front(), Subtype::Aura) {
            opening.aim(P0, props::VANILLA.card);
        }
        opening.stimuli.push(Stimulus::Resolve);
    }
}

fn blocking_ban_openings(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: u8,
    ban: BlockingBan,
    out: &mut Vec<Opening>,
) {
    let targets = match ban {
        BlockingBan::Direct => ability.targets(),
        BlockingBan::Mode(mode_idx) => ability
            .modes()
            .map_or(&[][..], |m| m.modes[mode_idx].targets),
    };
    let power_capped = targets
        .first()
        .is_some_and(|spec| filter_caps_power(spec.filter));
    let optional_target = targets.first().is_some_and(|spec| spec.optional);
    for mut opening in resolving(def, place, ability, index) {
        opening.label = format!("{} and attack past the target", opening.label);
        let blocker = if power_capped {
            board::retain(&mut opening, P1, |p| p.card != props::FLIER.card);
            opening.permanent(P1, props::COLORLESS_CREATURE.card);
            props::COLORLESS_CREATURE.card
        } else {
            props::FLIER.card
        };
        resolve_enters(def, place, ability, &mut opening);
        if let BlockingBan::Mode(mode_idx) = ban {
            opening.stimuli.push(Stimulus::Aim(
                ME.answers(DecisionKind::Mode, Pick::Number { n: mode_idx as u64 }),
            ));
        }
        if optional_target {
            opening.stimuli.push(Stimulus::Aim(ME.target_count(1)));
        }
        // Only the opponent's untapped creature could block the coming attack.
        opening.aim(P0, blocker);
        opening.permanent(P0, props::GREEN_CREATURE.card);
        attack(&mut opening);
        out.push(opening);
    }
}

/// Whether the ability says that its target can't attack.
fn bans_a_target_from_attacking(ability: &Ability) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
        matches!(e, Effect::ChangeRule { rule, .. }
            if rule.when == When::Never && matches!(rule.what, Governed::Attack(Objects::Target(_))))
    }))
}

/// "Target creature can't attack this turn", used on the opponent's turn on their one creature:
/// they are not asked to attack.
fn attack_ban_openings(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: u8,
    out: &mut Vec<Opening>,
) {
    for mut opening in resolving(def, place, ability, index) {
        opening.label = format!("{} on the attacker's turn", opening.label);
        // Player 0 waits for the opponent's turn before using the ability.
        let used = opening.stimuli.split_off(0);
        opening.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::PrecombatMain),
            Stimulus::PassPriorityTo(P0),
        ]);
        opening.stimuli.extend(used);
        opening.aim(P0, props::FLIER.card);
        opening.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

fn effect_bans_target_from_blocking(effect: &Effect) -> bool {
    effect.any(&|e| {
        matches!(e, Effect::ChangeRule { rule, .. }
            if rule.when == When::Never && matches!(rule.what, Governed::Block(Objects::Target(_))))
    })
}

/// Whether the ability says that its target can't block, and if modal, which mode says so.
fn blocking_ban_mode(ability: &Ability) -> Option<BlockingBan> {
    if matches!(ability.body(), Behavior::Data(effect) if effect_bans_target_from_blocking(effect))
    {
        return Some(BlockingBan::Direct);
    }
    ability
        .modes()?
        .modes
        .iter()
        .position(|mode| effect_bans_target_from_blocking(mode.effect))
        .map(BlockingBan::Mode)
}

/// "Target creature can't attack this turn" on the opponent's turn before combat, so their only
/// creature is barred from attacking.
fn ban_opponents_attack(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: u8,
) -> Option<Opening> {
    let action = match (place, ability.kind()) {
        (Place::Hand, AbilityKind::Spell) if def.front().types.contains(Types::INSTANT) => {
            Action::cast(P0, def.name)
        }
        (Place::Battlefield(_), AbilityKind::Activated) => {
            Action::activate(P0, source_name(def, place), index)
        }
        _ => return None,
    };
    let mut opening = Opening::new(def, place, "ban the opponent's attacker on their turn");
    opening.own_turn(P1);
    opening.stimuli.push(Stimulus::PassPriorityTo(P0));
    opening.stimuli.push(Stimulus::Try(action));
    opening.aim(P0, props::FLIER.card);
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Whether the ability says that its target can't block.
fn bans_a_target_from_blocking(ability: &Ability) -> bool {
    blocking_ban_mode(ability).is_some()
}

/// Whether a target filter puts an upper bound on power, which can exclude [`props::FLIER`].
fn filter_caps_power(filter: Filter) -> bool {
    match filter {
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::AtMost | Comparison::LessThan | Comparison::Equal,
            ..
        } => true,
        Filter::All(parts) | Filter::AnyOf(parts) => parts.iter().copied().any(filter_caps_power),
        _ => false,
    }
}

/// Whether the ability says that a creature can't be blocked this turn.
fn makes_unblockable(ability: &Ability) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
        matches!(e, Effect::ChangeRule { rule, .. } if matches!(rule.what, Governed::BeBlocked(_)))
    }))
}

/// Whether the ability says that its target must be blocked this turn if able.
fn must_be_blocked_target(ability: &Ability) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
        matches!(e, Effect::ChangeRule { rule, .. }
            if matches!(rule.what, Governed::MustBeBlocked(Objects::Target(_))))
    }))
}

/// "Target creature must be blocked this turn if able": attack with the target into one
/// untapped blocker (so dropping the rule leaves `Done` legal) and into two untapped blockers
/// (so `MustBeBlocked` allows `Done` after one block, while `MustBlock` requires both).
fn attack_must_be_blocked(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    base: &Opening,
    out: &mut Vec<Opening>,
) {
    let target_creature = ability.targets().first().is_some_and(|spec| {
        CARDS
            .get(props::GREEN_CREATURE.card)
            .is_some_and(|card| recipe::matches(spec.filter, card, P0, Zone::Battlefield))
    });
    for two in [false, true] {
        let mut opening = Opening {
            label: format!(
                "{} and attack into {}",
                base.label,
                if two { "two blockers" } else { "one blocker" }
            ),
            start: base.start,
            place: base.place,
            stimuli: base.stimuli.clone(),
        };
        if matches!(place, Place::Battlefield(_)) {
            // The target attacks alone, since the source came under its controller's control
            // this turn.
            let source = source_name(def, place);
            board::change(&mut opening, P0, |p| {
                if p.card == source { p.sick() } else { p }
            });
        }
        if target_creature {
            opening.permanent(P0, props::GREEN_CREATURE.card);
            // Kept until the question comes: a permanent's ability chooses its target only
            // after the permanent resolves.
            opening.stimuli.push(Stimulus::Act(Action::choose(
                P0,
                DecisionKind::Target,
                props::GREEN_CREATURE.card,
            )));
        }
        if two {
            super::two_untapped_blockers(def, &mut opening);
        }
        attack(&mut opening);
        out.push(opening);
    }
}

/// The modification with which a static ability gives the enchanted creature an ability that
/// bans its target from blocking.
fn granted_ban(face: &vellum_card::Face, ability: &Ability) -> Option<Modification> {
    let layer = ability.layer()?;
    (layer.modifications.iter().copied())
        .filter(|_| layer.affected == Objects::AttachedTo)
        .find(|m| {
            matches!(m, Modification::Grant(ix)
                if face.grants.get(ix.index()).is_some_and(bans_a_target_from_blocking))
        })
}

/// A token `ability` creates with a rule of its own that `wanted` accepts.
fn makes(
    def: &'static CardDef,
    ability: &Ability,
    wanted: &impl Fn(Governed) -> bool,
) -> Option<&'static CardDef> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    def.tokens.iter().copied().find(|&token| {
        let rules = token.front().abilities.iter().filter_map(Ability::rule);
        let has_rule = rules.map(|rule| rule.what).any(wanted);
        has_rule
            && effect.any(&|e| {
                matches!(e, Effect::CreateTokens { token: made, .. } if std::ptr::eq(*made, token))
            })
    })
}

/// The openings from `place` in which `ability` goes on the stack and resolves on player 0's
/// turn. Player 0's lands pay, and the ordinary walk of answers chooses each target.
pub(super) fn resolving(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: u8,
) -> Vec<Opening> {
    let played = |label: &str| {
        let mut opening = Opening::new(def, place, label);
        let action = if def.front().types.contains(Types::LAND) {
            Action::PlayLand {
                player: P0,
                card: def.name,
            }
        } else {
            Action::cast(P0, def.name)
        };
        // An Aura that needs a creature of its controller's to enchant.
        if board::has_subtype(def.front(), Subtype::Aura) {
            opening.permanent(P0, props::VANILLA.card);
        }
        opening.stimuli.push(Stimulus::Try(action));
        // "Create X tokens" needs an X that makes some.
        if def.front().cost.x > 0 {
            opening.stimuli.push(Stimulus::Act(ME.x(1)));
        }
        opening
    };
    let enters = ability
        .trigger()
        .is_some_and(|t| t.event == TriggerEvent::Enters && matches!(t.subject, Subject::This));
    match (place, ability.kind()) {
        (Place::Hand, AbilityKind::Spell) => vec![played("cast it")],
        (Place::Hand, AbilityKind::Triggered) if enters => vec![played("play it")],
        (Place::Battlefield(_) | Place::Graveyard, AbilityKind::Activated)
            if (place == Place::Graveyard)
                == ability.zones().contains(vellum_card::Zone::Graveyard) =>
        {
            let mut opening = Opening::new(def, place, format!("activate ability {index}"));
            // For a cost such as "Sacrifice an artifact".
            opening.permanent(P0, props::ARTIFACT.card);
            let source = source_name(def, place);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            vec![opening]
        }
        (Place::Battlefield(_), AbilityKind::Triggered) => {
            let trigger = *ability
                .trigger()
                .expect("a triggered ability has a trigger");
            // An attack already meets the opponent's one untapped creature.
            match trigger.event {
                TriggerEvent::Attacks | TriggerEvent::PlayerAttacks(_) => Vec::new(),
                TriggerEvent::Sacrifices => sacrificed_token(def).into_iter().collect(),
                TriggerEvent::Dies if !matches!(trigger.subject, Subject::This) => {
                    let mut openings = recipe::event_openings(def, place, trigger);
                    openings.extend(destroy_own(def, place, trigger.subject));
                    openings
                }
                TriggerEvent::Casts
                    if matches!(
                        trigger.subject,
                        Subject::A(filter) | Subject::Another(filter)
                            if CARDS.get(props::UNTARGETED_SPELL.card).is_some_and(|card| {
                                recipe::matches(filter, card, P0, Zone::Stack)
                            })
                    ) =>
                {
                    let mut opening = Opening::new(def, place, "cast an untargeted spell");
                    opening.cast(def, P0, props::UNTARGETED_SPELL.card);
                    vec![opening]
                }
                TriggerEvent::Step(TurnStep::End) if descends(ability) => {
                    vec![descend_before_end_step(def, place)]
                }
                _ => recipe::event_openings(def, place, trigger),
            }
        }
        _ => Vec::new(),
    }
}

/// Whether the ability asks if its controller descended this turn.
fn descends(ability: &Ability) -> bool {
    matches!(
        ability.condition(),
        Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::Descended, _),
            ..
        ))
    )
}

/// "When this creature enters, create a Food token. Whenever you sacrifice a Food, ...": player
/// 0 casts the source and uses the ability that sacrifices the token.
fn sacrificed_token(def: &'static CardDef) -> Option<Opening> {
    let (token, index) = def.tokens.iter().find_map(|token| {
        let index = token.front().abilities.iter().position(|a| {
            a.kind() == AbilityKind::Activated && a.cost().does(CostAction::Sacrifice)
        })?;
        Some((token.name, u8::try_from(index).ok()?))
    })?;
    let mut opening = Opening::new(def, Place::Hand, format!("cast it and sacrifice {token}"));
    opening.stimuli.extend([
        Stimulus::Try(Action::cast(P0, def.name)),
        Stimulus::Try(Action::activate(P0, token, index)),
    ]);
    Some(opening)
}

/// "Whenever an enchantment you control is put into a graveyard from the battlefield": player 0
/// destroys one of their own with Get Lost, which can destroy a creature or an enchantment.
fn destroy_own(def: &'static CardDef, place: Place, subject: Subject) -> Option<Opening> {
    let (Subject::A(filter) | Subject::Another(filter)) = subject else {
        return None;
    };
    let types = Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT));
    let (player, partner) = board::partners(def, filter, &[types])?.matching;
    if player != P0 || def.name == names::GET_LOST {
        return None;
    }
    let mut opening = Opening::new(def, place, format!("destroy {}", partner.card));
    board::add(&mut opening, def, P0, partner);
    opening.cast(def, P0, names::GET_LOST);
    opening.aim(P0, partner.card);
    Some(opening)
}

/// "This creature can't be blocked this turn": the creature attacks two creatures that could
/// each block it, so a definition that says "except by two or more creatures" asks for blocks.
fn attack_unblockable(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: u8,
) -> Option<Opening> {
    let mut opening = match ability.trigger() {
        Some(trigger) if trigger.event == TriggerEvent::Enters => {
            let Subject::A(filter) = trigger.subject else {
                return None;
            };
            // The ordinary openings play a basic land where one is enough.
            let land = crate::derive::partner_cards()
                .iter()
                .find(|card| card.name != def.name && recipe::matches_land(card, filter))?;
            let mut opening = Opening::new(def, place, format!("play {}", land.name));
            opening.hand(P0, land.name);
            opening.admit(def, land.name);
            opening.stimuli.push(Stimulus::Try(Action::PlayLand {
                player: P0,
                card: land.name,
            }));
            opening
        }
        None if ability.kind() == AbilityKind::Activated
            && (ability.cost().parts().iter()).any(|part| matches!(part, CostPart::Chosen(..))) =>
        {
            let mut opening = Opening::new(def, place, format!("pay for ability {index}"));
            opening.permanent(P0, props::ARTIFACT.card);
            let source = source_name(def, place);
            let activate = Stimulus::Try(Action::activate(P0, source, index));
            if ability.targets().is_empty() {
                let others = with_filter_partners(def, place, &opening.start);
                opening.start = others.unwrap_or(opening.start);
                opening.stimuli.push(activate);
            } else {
                // The target attacks alone, since the source came under its controller's
                // control this turn.
                board::change(&mut opening, P0, |p| {
                    if p.card == source { p.sick() } else { p }
                });
                opening.permanent(P0, props::GREEN_CREATURE.card);
                opening.stimuli.push(activate);
                opening.aim(P0, props::GREEN_CREATURE.card);
            }
            opening
        }
        _ => return None,
    };
    opening.label = format!("{} and attack two blockers", opening.label);
    board::retain(&mut opening, P1, |p| {
        p.tapped || p.card == props::FLIER.card || !board::is_creature(p)
    });
    super::two_untapped_blockers(def, &mut opening);
    attack(&mut opening);
    Some(opening)
}

/// "Enchanted creature has '{T}: Target creature can't block this turn.'": the enchanted
/// creature uses the ability on the opponent's one untapped creature, and another attacks.
fn granted_ban_used(def: &'static CardDef) -> Opening {
    let mut opening = Opening::new(def, Place::Hand, "use the granted ability and attack");
    let wearer = props::GREEN_CREATURE.card;
    opening.permanent(P0, wearer);
    opening.permanent(P0, props::GREEN_WHITE_CREATURE.card);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.aim(P0, wearer);
    opening
        .stimuli
        .push(Stimulus::Try(Action::activate_granted(P0, wearer, 0)));
    opening.aim(P0, props::FLIER.card);
    attack(&mut opening);
    opening
}

/// The opponent attacks on their turn while the token is player 0's one untapped creature. The
/// source, if it is a creature that stayed on the battlefield, returns to its owner's hand
/// first: it could block, and then player 0 would be asked with or without the token.
fn token_cant_block(
    def: &'static CardDef,
    opening: &Opening,
    token: &'static CardDef,
    out: &mut Vec<Opening>,
) {
    for returned in [false, true] {
        if returned
            && (!def.front().types.contains(Types::CREATURE) || def.name == names::BOOMERANG)
        {
            continue;
        }
        let mut opening = Opening {
            label: format!("{} and defend with {}", opening.label, token.name),
            start: opening.start,
            place: opening.place,
            stimuli: opening.stimuli.clone(),
        };
        // Tokens with haste could attack, and would then be tapped on the opponent's turn.
        if opening.place == Place::Hand {
            opening.start = opening.start.at(TURN, P0, TurnStep::PostcombatMain);
        }
        // The opponent's flier could be blocked by neither, so a ground creature attacks.
        board::retain(&mut opening, P1, |p| p.card != props::FLIER.card);
        opening
            .stimuli
            .push(Stimulus::PassUntil(LAST_TURN, TurnStep::PrecombatMain));
        if returned {
            opening.label = format!("{} after the source returned to hand", opening.label);
            opening.permanent(P0, names::ISLAND);
            opening.permanent(P0, names::ISLAND);
            opening.stimuli.push(Stimulus::PassPriorityTo(P0));
            opening.cast(def, P0, names::BOOMERANG);
            opening.aim(P0, def.name);
        }
        opening.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

/// "Creatures without flying can't attack": a creature that the rule spares and that a neighbour
/// of its filter would ban attacks.
fn exempt_attacker(def: &'static CardDef, place: Place, filter: Filter) -> Option<Opening> {
    let wanted = [
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        board::lacking(Keywords::DEFENDER),
    ];
    let spared = board::partners(def, board::not(filter), &wanted)?
        .matching
        .1;
    let mut opening = Opening::new(def, place, format!("attack with {}", spared.card));
    board::add(&mut opening, def, P0, spared);
    attack(&mut opening);
    Some(opening)
}

/// "Can't be blocked by creature tokens": the opponent makes two creature tokens at instant
/// speed, their only creatures, and the source attacks.
fn attack_into_tokens(def: &'static CardDef, place: Place) -> Option<Opening> {
    let maker = names::RAISE_THE_ALARM;
    if def.name == maker {
        return None;
    }
    let mut opening = Opening::new(def, place, "attack into creature tokens");
    board::retain(&mut opening, P1, |p| !board::is_creature(p));
    opening.permanent(P1, names::PLAINS);
    opening.stimuli.push(Stimulus::PassPriorityTo(P1));
    opening.cast(def, P1, maker);
    attack(&mut opening);
    Some(opening)
}
