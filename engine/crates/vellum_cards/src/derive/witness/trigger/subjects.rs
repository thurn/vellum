//! Later trigger openings. Keep these after the existing plays because the
//! oracle exporters identify generated scenarios by number.

use vellum_card::{
    Ability, Amount, CardDef, Condition, CounterKind, DamageTaker, DealtTo, Declared, Face, Filter,
    Node, Objects, Players, Span, Subject, Subtype, Tally, TargetKind, TargetSpec, Trigger,
    TriggerEvent, TurnStep, Types, Zone,
};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, Permanent, Pick};

use super::super::combat;
use super::events::{add_mana_for, has_subtype, repeated_casts, with_targets};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, OPPONENT_PERMANENTS, Place, TURN, partners};
use crate::derive::recipe::{self, Opening, players, source_name};
use crate::{CARDS, names, props};

pub(in crate::derive) fn additional_trigger_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        repeated_casts(def, place, face, true, &mut out);
        for ability in face.abilities {
            let Some(t) = ability.trigger() else { continue };
            if t.delayed || !ability.zones().contains(Zone::Battlefield) {
                continue;
            }
            if ability
                .condition()
                .is_some_and(|c| c.any(&counters_were_put))
            {
                out.push(put_a_counter_before_end_step(def, place));
            }
            match (t.event, t.subject) {
                (TriggerEvent::Mutates, Subject::This) => {
                    if let Some(opening) = other_creature_mutates(def, place) {
                        out.push(opening);
                    }
                }
                (TriggerEvent::BecomesTargetOfBackupAbility, _) => {
                    out.push(back_up(def, place, face));
                }
                (TriggerEvent::AttacksWith(n), Subject::This)
                    if face.types.contains(Types::CREATURE)
                        && !face.keywords.contains(vellum_card::Keywords::DEFENDER) =>
                {
                    out.extend(combat::above_count(def, place, n, true));
                }
                (TriggerEvent::PlayerAttacks(n), _) if n != Declared::ANY => {
                    out.extend(combat::above_count(def, place, n, false));
                }
                (TriggerEvent::Enters | TriggerEvent::EntersUntapped, _) => {
                    enters(def, place, face, t, &mut out);
                    out.extend(aim_at_the_entering_creature(def, place, ability, t));
                }
                (TriggerEvent::Attacks, Subject::This) => {
                    out.extend(crew_attack(def, place, face));
                }
                (TriggerEvent::Sacrifices, Subject::Another(_) | Subject::A(_)) => {
                    sacrifices(def, place, face, &mut out);
                }
                (
                    TriggerEvent::Dies | TriggerEvent::Leaves,
                    Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter),
                ) => {
                    for exclusive in partners::exclusive_subjects(filter) {
                        super::filtered_departure(def, place, face, exclusive, &mut out);
                    }
                    if t.event == TriggerEvent::Dies {
                        stolen_dies(def, place, ability, Some(filter), &mut out);
                    }
                }
                (TriggerEvent::Dies, Subject::AttachedTo) => {
                    stolen_dies(def, place, ability, None, &mut out);
                }
                (TriggerEvent::Casts, Subject::A(Filter::Not(part)))
                    if *part == Filter::Types(Types::CREATURE) =>
                {
                    for &player in players(t.whose) {
                        let mut opening = Opening::new(def, place, "cast a noncreature artifact");
                        opening.own_turn(player);
                        add_mana_for(&mut opening, player, props::EQUIPMENT.card, 1);
                        opening.cast(def, player, props::EQUIPMENT.card);
                        opening.stimuli.push(Stimulus::Keep);
                        out.push(opening);
                    }
                }
                (TriggerEvent::Casts, Subject::A(filter @ Filter::AnyOf(parts)))
                    if parts.iter().all(|p| matches!(p, Filter::SubtypeWord(_))) =>
                {
                    one_subtype_casts(def, place, t.whose, filter, &mut out);
                }
                (TriggerEvent::BecomesUntapped, Subject::A(_)) => {
                    let mut opening = Opening::new(def, place, "untap a different permanent");
                    opening.start = opening.start.at(TURN - 1, P1, TurnStep::PostcombatMain);
                    let mine = &mut opening.start.setup.players[P0.index()];
                    mine.permanents = Vec::leak(
                        [
                            mine.permanents,
                            &[Permanent::new(props::GREEN_CREATURE.card).tapped()],
                        ]
                        .concat(),
                    );
                    opening.stimuli =
                        vec![Stimulus::PassUntil(TURN, TurnStep::Upkeep), Stimulus::Keep];
                    out.push(opening);
                }
                _ => {
                    stolen_trigger_openings(def, place, ability, t, &mut out);
                    damage(def, place, face, t, &mut out);
                }
            }
        }
    }
    out
}

/// "Whenever you cast a Spirit or Arcane spell": a cast of a spell that has each subtype
/// without the others. A creature of the caster's is there for a spell that targets one.
fn one_subtype_casts(
    def: &'static CardDef,
    place: Place,
    whose: Players,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    for only in partners::exclusive_subjects(filter) {
        for &player in players(whose) {
            let Some(card) = recipe::cast_partner(def, player, only, Zone::Stack) else {
                continue;
            };
            let mut opening = Opening::new(def, place, format!("cast {card}"));
            opening.own_turn(player);
            opening.permanent(player, props::GREEN_CREATURE.card);
            add_mana_for(&mut opening, player, card, 1);
            opening.cast(def, player, card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// An Aura must still be attached when the second permanent enters.
/// An artifact trigger may need another creature to target.
fn enters(def: &'static CardDef, place: Place, face: &Face, t: &Trigger, out: &mut Vec<Opening>) {
    match (t.event, t.subject) {
        (TriggerEvent::Enters | TriggerEvent::EntersUntapped, Subject::This)
            if has_subtype(face, Subtype::Aura)
                && face.abilities.iter().any(|a| {
                    a.targets()
                        .iter()
                        .any(|target| target.filter == Filter::Types(Types::LAND))
                }) =>
        {
            let mut opening = Opening::new(
                def,
                Place::Hand,
                "play a land after enchanting another land",
            );
            add_mana_for(&mut opening, P0, def.name, 1);
            opening.cast(def, P0, def.name);
            opening.aim(P0, props::NONBASIC_LAND.card);
            opening.stimuli.push(Stimulus::Try(
                vellum_scenario_types::ME.plays(names::PLAINS),
            ));
            out.push(opening);
        }
        (
            TriggerEvent::Enters,
            Subject::ThisOr(Filter::All(parts))
            | Subject::A(Filter::All(parts))
            | Subject::Another(Filter::All(parts)),
        ) if parts.contains(&Filter::Types(Types::ARTIFACT)) => {
            for player in [P0, P1] {
                let mut opening =
                    Opening::new(def, place, "resolve an artifact beside a legal target");
                opening.permanent(P0, props::GREEN_CREATURE.card);
                with_targets(def, place, &mut opening, face.abilities);
                opening.own_turn(player);
                opening.cast(def, player, props::EQUIPMENT.card);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
        _ => {}
    }
}

/// Whether `condition` asks that +1/+1 counters, or counters of any kind, were put on the
/// player's permanents this turn.
fn counters_were_put(condition: &Condition) -> bool {
    matches!(
        *condition,
        Condition::Compare(
            Amount::Tally(_, Tally::CountersPutOnYourPermanents(_), Span::ThisTurn),
            _,
            _
        )
    )
}

/// Player 0 puts a +1/+1 counter on a creature of theirs before their end step.
fn put_a_counter_before_end_step(def: &'static CardDef, place: Place) -> Opening {
    let mut opening = Opening::new(def, place, "put a +1/+1 counter before end step");
    opening.permanent(P0, props::GREEN_CREATURE.card);
    add_mana_for(&mut opening, P0, names::BATTLEGROWTH, 1);
    opening.cast(def, P0, names::BATTLEGROWTH);
    opening.aim(P0, props::GREEN_CREATURE.card);
    opening
        .stimuli
        .extend([Stimulus::PassUntil(TURN, TurnStep::End), Stimulus::Keep]);
    opening
}

/// Player 0 casts a creature with backup and aims its backup ability at a creature of theirs:
/// this permanent if it is a creature, and another one otherwise.
fn back_up(def: &'static CardDef, place: Place, face: &Face) -> Opening {
    let mut opening = Opening::new(def, place, "target a creature with a backup ability");
    let creature = if face.types.contains(Types::CREATURE) {
        source_name(def, place)
    } else {
        opening.permanent(P0, props::GREEN_CREATURE.card);
        props::GREEN_CREATURE.card
    };
    add_mana_for(&mut opening, P0, names::FEARLESS_SKALD, 1);
    opening.cast(def, P0, names::FEARLESS_SKALD);
    opening.aim(P0, creature);
    opening.stimuli.push(Stimulus::Keep);
    opening
}

/// "Whenever another creature you control enters, target creature you control gets +1/+1": the
/// creature the ordinary opening casts shares its name with one of the opponent's, so no script
/// names it as the target and every play targets the source. Cast one with a name of its own
/// and target it.
fn aim_at_the_entering_creature(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    t: &Trigger,
) -> Option<Opening> {
    let Subject::Another(filter) = t.subject else {
        return None;
    };
    let entering = names::BALDUVIAN_BEARS;
    let shared = recipe::cast_partner(def, P0, filter, Zone::Battlefield)
        .is_some_and(|card| OPPONENT_PERMANENTS.iter().any(|p| p.card == card));
    let own_creature = |target: &TargetSpec| {
        target.kind == TargetKind::Permanent
            && matches!(target.filter, Filter::All(parts)
                if parts.contains(&Filter::Types(Types::CREATURE))
                    && parts.iter().any(|part| matches!(part, Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate)))))
    };
    if !shared
        || !matches!(ability.targets(), [target] if own_creature(target))
        || !recipe::matches(filter, CARDS.get(entering)?, P0, Zone::Battlefield)
    {
        return None;
    }
    let mut opening = Opening::new(def, place, "target the creature that entered");
    add_mana_for(&mut opening, P0, entering, 1);
    opening.cast(def, P0, entering);
    opening.aim(P0, entering);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// A Vehicle cannot attack before crew resolves. Give it enough power to
/// crew with one creature and make the defending player have less life.
fn crew_attack(def: &'static CardDef, place: Place, face: &Face) -> Option<Opening> {
    let index = face.abilities.iter().position(Ability::is_crew)?;
    let mut opening = Opening::new(def, place, "crew and attack the player with less life");
    opening.permanent(P0, names::CRAW_WURM);
    opening.admit(def, names::CRAW_WURM);
    opening.start.setup.players[P1.index()].life = 17;
    opening.stimuli.extend([
        Stimulus::Try(Action::activate(
            P0,
            source_name(def, place),
            u8::try_from(index).ok()?,
        )),
        Stimulus::AttackThrough(TURN),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Sacrificing a land pays a cost without sacrificing a creature. Destroying
/// a creature instead puts it in the graveyard without a sacrifice.
fn sacrifices(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    for player in [P0, P1] {
        let mut opening = Opening::new(def, place, "sacrifice a land targeting itself");
        with_targets(def, place, &mut opening, face.abilities);
        opening.permanent(player, names::STRIP_MINE);
        opening.admit(def, names::STRIP_MINE);
        opening.own_turn(player);
        opening.stimuli.push(Stimulus::Try(Action::activate(
            player,
            names::STRIP_MINE,
            1,
        )));
        opening.aim(player, names::STRIP_MINE);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    let mut opening = Opening::new(def, place, "destroy a creature without sacrificing it");
    opening.permanent(P0, props::GREEN_CREATURE.card);
    opening.cast(def, P0, names::GET_LOST);
    opening.aim(P0, props::GREEN_CREATURE.card);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Whether `ability` names the controller or owner of the triggering object.
fn uses_trigger_player(ability: &Ability) -> bool {
    let mut found = false;
    ability.walk(&mut |node| {
        if matches!(
            node,
            Node::Players(
                Players::ControllerOf(Objects::TriggeredOn)
                    | Players::OpponentsOfController(Objects::TriggeredOn)
                    | Players::OwnerOf(Objects::TriggeredOn)
            )
        ) {
            found = true;
        }
    });
    found
}

/// Steal a creature with Control Magic and destroy it with Get Lost so that a dies trigger
/// naming `controller_of` or `owner_of` the dying permanent sees different players. When the
/// trigger filters for a permanent an opponent controls, player 1 steals player 0's permanent
/// instead.
fn stolen_dies(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    filter: Option<Filter>,
    out: &mut Vec<Opening>,
) {
    if !uses_trigger_player(ability) {
        return;
    }
    let is_aura = filter.is_none();
    let pick = |candidates: &[&'static str], controller| {
        candidates.iter().copied().find(|&name| {
            name != def.name
                && filter.is_none_or(|f| {
                    CARDS
                        .get(name)
                        .is_some_and(|c| recipe::matches(f, c, controller, Zone::Battlefield))
                })
        })
    };
    let creatures = [
        props::GREEN_CREATURE.card,
        props::FLIER.card,
        props::VANILLA.card,
        names::ORNITHOPTER,
    ];
    if let Some(creature) = pick(&creatures, P0) {
        let start_place = if is_aura { Place::Hand } else { place };
        let mut opening = Opening::new(def, start_place, "destroy a stolen creature");
        opening.permanent(P1, creature);
        opening.admit(def, creature);
        add_mana_for(&mut opening, P0, names::CONTROL_MAGIC, 1);
        if is_aura {
            add_mana_for(&mut opening, P0, def.name, 1);
        }
        add_mana_for(&mut opening, P0, names::GET_LOST, 1);
        opening.hand(P0, names::ISLAND);
        opening.hand(P1, names::ISLAND);
        opening.cast(def, P0, names::CONTROL_MAGIC);
        opening.aim(P0, creature);
        if is_aura {
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast(P0, def.name)));
            opening.aim(P0, creature);
        }
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, creature);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
        return;
    }
    let Some(creature) = pick(&creatures, P1) else {
        return;
    };
    let mut opening = Opening::new(def, place, "destroy a creature stolen by the opponent");
    let theirs = &mut opening.start.setup.players[P1.index()];
    theirs.permanents = Vec::leak(
        theirs
            .permanents
            .iter()
            .copied()
            .filter(|p| p.card != creature)
            .collect(),
    );
    opening.permanent(P0, creature);
    opening.admit(def, creature);
    opening.own_turn(P1);
    add_mana_for(&mut opening, P1, names::CONTROL_MAGIC, 1);
    add_mana_for(&mut opening, P1, names::GET_LOST, 1);
    opening.hand(P0, names::ISLAND);
    opening.hand(P1, names::ISLAND);
    opening.cast(def, P1, names::CONTROL_MAGIC);
    opening.aim(P1, creature);
    opening.cast(def, P1, names::GET_LOST);
    opening.aim(P1, creature);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Steal an opponent's creature with Control Magic, enchant it with `def` and attack with it on
/// the next turn so that a deals-damage trigger naming `controller_of` or `owner_of` the
/// enchanted creature sees different players.
fn stolen_attached_damage(def: &'static CardDef, out: &mut Vec<Opening>) {
    let creature = props::GREEN_CREATURE.card;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "deal damage with an enchanted stolen creature",
    );
    opening.start.setup.players[P0.index()].hand = Vec::leak(vec![def.name]);
    opening.start.setup.players[P1.index()].permanents = &[];
    opening.start.setup.players[P1.index()].hand = &[];
    opening.permanent(P1, creature);
    opening.admit(def, creature);
    add_mana_for(&mut opening, P0, names::CONTROL_MAGIC, 1);
    add_mana_for(&mut opening, P0, def.name, 1);
    opening.cast(def, P0, names::CONTROL_MAGIC);
    opening.aim(P0, creature);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.aim(P0, creature);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN + 2, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// Openings for non-dies triggers that name the triggering object's controller or owner.
fn stolen_trigger_openings(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    t: &Trigger,
    out: &mut Vec<Opening>,
) {
    if !uses_trigger_player(ability) {
        return;
    }
    match (t.event, t.subject) {
        (TriggerEvent::DealsDamage { .. }, Subject::AttachedTo) => {
            stolen_attached_damage(def, out);
        }
        (
            TriggerEvent::IsDealtDamage {
                to:
                    DamageTaker::Permanent
                    | DamageTaker::PermanentBySource
                    | DamageTaker::PermanentByMatching(_),
                ..
            },
            Subject::A(_),
        ) => {
            stolen_is_dealt_damage(def, place, out);
        }
        (
            TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::BecomesTargetOfSpellOrAbility,
            Subject::This,
        ) => {
            stolen_spell_target(def, place, out);
        }
        _ => {}
    }
}

/// Steal an opponent's creature with Control Magic and deal damage to it with Lightning Bolt so
/// that an is-dealt-damage trigger naming `controller_of` or `owner_of` the creature sees
/// different players.
fn stolen_is_dealt_damage(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let creature = props::GREEN_CREATURE.card;
    let mut opening = Opening::new(def, place, "deal damage to a stolen creature");
    opening.permanent(P1, creature);
    opening.admit(def, creature);
    add_mana_for(&mut opening, P0, names::CONTROL_MAGIC, 1);
    add_mana_for(&mut opening, P0, names::LIGHTNING_BOLT, 1);
    opening.hand(P0, names::ISLAND);
    opening.hand(P1, names::ISLAND);
    opening.cast(def, P0, names::CONTROL_MAGIC);
    opening.aim(P0, creature);
    opening.cast(def, P0, names::LIGHTNING_BOLT);
    opening.aim(P0, creature);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Have player 1 exile a spell from player 0's library with Ragavan and cast it targeting `def`
/// so that a becomes-target trigger naming `controller_of` or `owner_of` the spell sees
/// different players.
fn stolen_spell_target(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    const THEIRS: &[Permanent] = &[
        Permanent::new(names::RAGAVAN_NIMBLE_PILFERER),
        Permanent::new(names::MOUNTAIN),
    ];
    let mut opening = Opening::new(def, place, "target with a spell owned by the other player");
    opening.start = opening.start.at(LAST_TURN, P1, TurnStep::BeginningOfCombat);
    let mine = &mut opening.start.setup.players[P0.index()];
    mine.permanents = Vec::leak(
        mine.permanents
            .iter()
            .map(|p| Permanent::new(p.card).tapped())
            .collect(),
    );
    mine.hand = &[];
    mine.library = &[names::LIGHTNING_BOLT, names::PLAINS, names::ISLAND];
    let theirs = &mut opening.start.setup.players[P1.index()];
    theirs.permanents = THEIRS;
    theirs.hand = &[];
    opening.admit(def, names::RAGAVAN_NIMBLE_PILFERER);
    opening.admit(def, names::LIGHTNING_BOLT);
    opening.stimuli = vec![
        Stimulus::PassUntil(LAST_TURN, TurnStep::PostcombatMain),
        Stimulus::Try(Action::cast(P1, names::LIGHTNING_BOLT)),
        Stimulus::Aim(Action::choose(
            P1,
            DecisionKind::Target,
            source_name(def, place),
        )),
        Stimulus::Keep,
    ];
    out.push(opening);
}

/// Vary the controller and the counter independently. With two counters
/// on separate attackers the first hit must not consume the trigger. Let
/// them attack again after untapping on the next turn of the same player.
fn counter_damage(def: &'static CardDef, place: Place, kind: CounterKind, out: &mut Vec<Opening>) {
    for (player, counted) in [(P0, true), (P0, false), (P1, true)] {
        let mut opening = Opening::new(def, place, "attack with and without counters");
        opening.start = opening.start.at(TURN, player, TurnStep::BeginningOfCombat);
        for setup in &mut opening.start.setup.players {
            setup.hand = &[];
        }
        opening.start.setup.players[P1.index()].permanents = &[];
        let setup = &mut opening.start.setup.players[player.index()];
        let mut board = setup.permanents.to_vec();
        let mut attacker = Permanent::new(props::VANILLA.card);
        if counted {
            attacker = attacker.counters(kind, 1);
        }
        board.push(attacker);
        if counted && player == P0 {
            board.push(Permanent::new(props::GREEN_CREATURE.card).counters(kind, 1));
        }
        setup.permanents = board.leak();
        opening.stimuli = vec![
            Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ];
        if counted && player == P0 {
            opening
                .stimuli
                .insert(1, Stimulus::PassUntil(TURN + 2, TurnStep::EndOfCombat));
        }
        out.push(opening);
    }
}

fn damage(def: &'static CardDef, place: Place, face: &Face, t: &Trigger, out: &mut Vec<Opening>) {
    match (t.event, t.subject) {
        (
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::Player | DamageTaker::PlayerOrPermanentBySource,
                ..
            },
            _,
        ) => {
            for player in [P0, P1] {
                let mut opening = Opening::new(def, place, "deal noncombat damage to a player");
                opening.cast(def, P0, names::LIGHTNING_BOLT);
                opening.stimuli.extend([
                    Stimulus::Aim(Action::answer(
                        P0,
                        DecisionKind::Target,
                        Pick::Player { player },
                    )),
                    Stimulus::Keep,
                ]);
                out.push(opening);
            }
        }
        (
            TriggerEvent::IsDealtDamage {
                to:
                    DamageTaker::Permanent
                    | DamageTaker::PermanentBySource
                    | DamageTaker::PermanentByMatching(_),
                ..
            },
            Subject::This,
        ) => {
            let mut opening = Opening::new(def, place, "deal damage to a different creature");
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.cast(def, P0, names::LIGHTNING_BOLT);
            opening.aim(P0, props::GREEN_CREATURE.card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        (
            TriggerEvent::DealsDamage {
                to: DealtTo::Player,
                ..
            },
            Subject::A(Filter::All(parts)) | Subject::Another(Filter::All(parts)),
        ) => {
            if let Some(kind) = parts.iter().find_map(|part| match part {
                Filter::WithCounter(kind) => Some(kind.unwrap_or(CounterKind::PlusOne)),
                _ => None,
            }) {
                counter_damage(def, place, kind, out);
            }
        }
        (
            TriggerEvent::DealsDamage {
                to: DealtTo::Player,
                ..
            },
            Subject::This,
        ) if face.types.contains(Types::CREATURE) => {
            let mut opening =
                Opening::new(def, place, "deal combat damage with a different creature");
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.start.setup.players[P1.index()].permanents = &[];
            opening.stimuli.extend([
                Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
        (
            TriggerEvent::DealsDamage {
                to: DealtTo::Permanent(_),
                ..
            },
            Subject::This,
        ) if face.types.contains(Types::CREATURE) => {
            let mut opening = Opening::new(
                def,
                place,
                "deal combat damage to a creature with a different creature",
            );
            opening.start.setup.players[P0.index()].permanents = Vec::leak(vec![
                Permanent::new(def.name).tapped(),
                Permanent::new(names::BALDUVIAN_BEARS),
            ]);
            opening.start.setup.players[P1.index()].permanents =
                Vec::leak(vec![Permanent::new(names::CRAW_WURM)]);
            opening.stimuli.extend([
                Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }

        _ => {}
    }
}

/// A `Subject::This` `Mutates` trigger must ignore another creature mutating.
fn other_creature_mutates(def: &'static CardDef, place: Place) -> Option<Opening> {
    let mutate_cost = |c: &CardDef| {
        c.front()
            .casting
            .iter()
            .enumerate()
            .find_map(|(i, opt)| match opt {
                vellum_card::CastingOption::Mutate { cost, .. } => Some((i, cost.mana_value())),
                _ => None,
            })
    };
    let partner = crate::derive::partner_cards()
        .iter()
        .copied()
        .filter(|c| c.name != def.name && c.front().has_mutate())
        .min_by_key(|c| mutate_cost(c).map_or(u8::MAX, |(_, mv)| mv))?;
    let (index, _) = mutate_cost(partner)?;
    let index = u8::try_from(index).ok()?;
    let mut opening = Opening::new(def, place, "mutate a different creature");
    opening.permanent(P0, props::VANILLA.card);
    opening.hand(P0, partner.name);
    opening.admit(def, partner.name);
    add_mana_for(&mut opening, P0, partner.name, 1);
    opening.stimuli.push(Stimulus::Try(Action::Cast {
        player: P0,
        card: partner.name,
        face: vellum_card::FaceIx::FRONT,
        costs: vellum_card::Castings::only(index),
    }));
    opening.aim(P0, props::VANILLA.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
