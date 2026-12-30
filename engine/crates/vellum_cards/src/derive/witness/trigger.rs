//! Positions where the player a trigger listens for changes whether it fires, plus gated
//! openings for trigger subjects, events, repetition, batches and turn-tally conditions.

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, Effect, Face, FaceIx, Filter, Players, Subject,
    Subtype, TargetSpec, TriggerEvent, TurnStep, Types, Zone,
};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, THEM};

use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, preamble, start};
use crate::derive::recipe::{self, Opening, source_name};
use crate::{names, props};
use events::{add_mana_for, equip_ability, has_subtype, with_targets};

mod boundaries;
mod bystander;
mod contrasts;
mod events;
mod leads;
mod own_entry;
pub(in crate::derive) use leads::{cycle_cards, descend_before_end_step};
mod subjects;

pub(in crate::derive) use boundaries::variant_openings;
pub(in crate::derive) use bystander::bystander_openings;
pub(in crate::derive) use subjects::additional_trigger_openings;

/// Keep these after the earlier trigger and sequence openings. A scenario number
/// may already identify an exported play in an oracle report.
pub(in crate::derive) fn condition_contrasts(generator: &mut crate::derive::Generator<'_>) {
    let def = generator.def;
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        for (index, ability) in face.abilities.iter().enumerate() {
            let Some(condition) = ability.condition() else {
                if ability.layer().is_some() {
                    recipe::counted_permanents(def, place, ability, index, &mut openings);
                }
                continue;
            };
            if ability.trigger().is_some_and(|t| t.delayed) {
                continue;
            }
            if ability.zones().contains(Zone::Battlefield) {
                recipe::counted_permanents(def, place, ability, index, &mut openings);
                contrasts::thresholds(def, place, face, ability, condition, &mut openings);
            } else if ability.zones().contains(Zone::Graveyard) && ix == FaceIx::FRONT {
                contrasts::thresholds(
                    def,
                    Place::Graveyard,
                    face,
                    ability,
                    condition,
                    &mut openings,
                );
            }
        }
    }
    for opening in openings {
        generator.play_recipe(&opening);
    }
    recipe::split_casts(generator);
    for opening in boundaries::openings(def) {
        generator.play_recipe(&opening);
    }
}

fn attacks(ability: &Ability) -> bool {
    ability
        .trigger()
        .is_some_and(|t| !t.delayed && t.event == TriggerEvent::Attacks)
}

/// The usual tied life totals make every attack on a player an attack on a player with
/// the most life. Attack a player with less life, including with a token or a creature
/// that got the ability from a permanent entering this turn.
pub(in crate::derive) fn trigger_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    let front = def.front();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        event_origins(def, place, face, &mut out);
        if !face.abilities.iter().any(attacks) {
            continue;
        }
        let mut opening = attack(def, place, Permanent::new(props::GREEN_CREATURE.card));
        if let Some(index) = face
            .abilities
            .iter()
            .position(Ability::is_crew)
            .and_then(|i| u8::try_from(i).ok())
        {
            opening.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                def.face_name(ix),
                index,
            )));
        }
        out.push(opening);
    }
    // Aim backup at the creature that can attack now. Otherwise the generator can try
    // the attack first on the branch where the source gave itself the counter.
    if front.grants.iter().any(attacks)
        && front.abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| t.is_this(TriggerEvent::Enters))
                && a.targets() == [TargetSpec::creature()]
        })
    {
        let mut opening = attack(def, Place::Hand, Permanent::new(props::GREEN_CREATURE.card));
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P0, def.name)),
            Stimulus::Act(ME.targets(props::GREEN_CREATURE.card)),
        ]);
        out.push(opening);
    }
    for token in def.tokens {
        if token.front().abilities.iter().any(attacks) {
            out.push(attack(def, Place::Hand, Permanent::token(token.name)));
        }
    }
    for opening in &mut out {
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
    }
    // A removal spell from the opponent alone cannot tell "a spell" from "an opponent's
    // spell". Target our own permanent with a damage spell.
    if front
        .abilities
        .iter()
        .filter_map(Ability::trigger)
        .any(|t| t.event == TriggerEvent::BecomesTargetOfSpell && t.whose == Players::EachPlayer)
    {
        let place = Place::Battlefield(FaceIx::FRONT);
        let mut start = start(def, place, None);
        start.setup.players[P0.index()].hand = &[names::LIGHTNING_BOLT];
        start.interaction = Vec::leak([start.interaction, &[names::LIGHTNING_BOLT]].concat());
        let mut stimuli = preamble(def, place);
        stimuli.extend([
            Stimulus::Try(ME.casts(names::LIGHTNING_BOLT)),
            Stimulus::Aim(ME.targets(def.name)),
        ]);
        out.push(Opening {
            start,
            place,
            stimuli,
            label: "target your own permanent".to_owned(),
        });
    }
    out.extend(super::entry::evolve_openings(def));
    out.extend(events::subject_and_event_openings(def));
    filter_trigger_openings(def, &mut out);
    out
}

/// Exercise the event where it can happen. Casting a permanent from hand never
/// puts it onto the battlefield from exile, and a main-phase cast misses combat.
fn event_origins(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    for (ability, trigger) in face.abilities.iter().flat_map(|ability| {
        ability
            .trigger()
            .into_iter()
            .flat_map(vellum_card::Trigger::events)
            .filter(|t| !t.delayed)
            .map(move |trigger| (ability, trigger))
    }) {
        match trigger.event {
            TriggerEvent::EntersFrom(Zone::Exile)
            | TriggerEvent::EntersFromOrCastFrom(Zone::Exile) => {
                let mut opening = Opening::new(def, place, "return a creature from exile");
                opening.permanent(P0, props::GREEN_CREATURE.card);
                add_mana_for(&mut opening, P0, names::MOMENTARY_BLINK, 1);
                opening.cast(def, P0, names::MOMENTARY_BLINK);
                opening.aim(P0, props::GREEN_CREATURE.card);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
            TriggerEvent::AbilityTriggers {
                cause: vellum_card::Cause::Attacking,
            } => {
                let mut opening =
                    Opening::new(def, place, "attack with a creature with firebending");
                opening.permanent(P0, names::FIRE_SAGES);
                opening.admit(def, names::FIRE_SAGES);
                opening
                    .stimuli
                    .extend([Stimulus::AttackThrough(TURN), Stimulus::Keep]);
                out.push(opening);
            }
            // Its controller pays, or its ability is countered. With no ability of its own to
            // trigger, a creature that enters does nothing.
            TriggerEvent::AbilityTriggers {
                cause: vellum_card::Cause::Entering,
            } => {
                for (title, card, casts_paid) in [
                    (
                        "cast a creature whose ability its entering triggers",
                        names::ELVISH_VISIONARY,
                        2,
                    ),
                    (
                        "cast such a creature with no mana to spare",
                        names::ELVISH_VISIONARY,
                        1,
                    ),
                    (
                        "cast a creature with no triggered ability",
                        props::GREEN_CREATURE.card,
                        2,
                    ),
                ] {
                    let mut opening = Opening::new(def, place, title);
                    add_mana_for(&mut opening, P0, card, casts_paid);
                    opening.cast(def, P0, card);
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
            TriggerEvent::AbilityTriggers {
                cause: vellum_card::Cause::OwnEntry,
            } => own_entry::openings(def, place, out),
            TriggerEvent::Casts
                if ability.condition_at_trigger_only()
                    && matches!(
                        ability.condition(),
                        Some(vellum_card::Condition::Is(
                            vellum_card::Objects::This,
                            Filter::Attacking
                        ))
                    ) =>
            {
                let mut opening = Opening::new(def, place, "cast an instant while attacking");
                opening.permanent(P0, names::SWAMP);
                opening.stimuli.extend([
                    Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
                    Stimulus::PassPriorityTo(P0),
                ]);
                opening.cast(def, P0, names::DARK_RITUAL);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
            _ => {}
        }
    }
}

fn filter_trigger_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    // A cast trigger for noncreature spells (`Not(Types(CREATURE))`) needs a non-artifact
    // creature cast so mutating `CREATURE` to `ARTIFACT` inside `Not` triggers where the
    // card does not.
    if casts_noncreature(def) {
        let place = Place::Battlefield(FaceIx::FRONT);
        let mut start = start(def, place, None);
        let mine = &mut start.setup.players[P0.index()];
        mine.permanents = Vec::leak(
            [
                mine.permanents,
                &[Permanent::new(names::FOREST), Permanent::new(names::FOREST)],
            ]
            .concat(),
        );
        mine.hand = Vec::leak([mine.hand, &[names::BALDUVIAN_BEARS]].concat());
        start.interaction = Vec::leak([start.interaction, &[names::BALDUVIAN_BEARS]].concat());
        let mut stimuli = preamble(def, place);
        stimuli.push(Stimulus::Try(ME.casts(names::BALDUVIAN_BEARS)));
        out.push(Opening {
            start,
            place,
            stimuli,
            label: "cast a creature spell".to_owned(),
        });
    }
    for token in def.tokens {
        if casts_noncreature(token) {
            let place = Place::Hand;
            let mut start = start(def, place, None);
            let mine = &mut start.setup.players[P0.index()];
            mine.permanents = Vec::leak(
                [
                    mine.permanents,
                    &[
                        Permanent::token(token.name),
                        Permanent::new(names::FOREST),
                        Permanent::new(names::FOREST),
                    ],
                ]
                .concat(),
            );
            mine.hand = Vec::leak([mine.hand, &[names::BALDUVIAN_BEARS]].concat());
            start.interaction = Vec::leak([start.interaction, &[names::BALDUVIAN_BEARS]].concat());
            out.push(Opening {
                start,
                place,
                stimuli: vec![Stimulus::Try(ME.casts(names::BALDUVIAN_BEARS))],
                label: "cast a creature spell with token".to_owned(),
            });
        }
    }
    // A cast trigger for any spell an opponent casts (`Subject::A(Filter::Any)`) needs a
    // zero-mana noncreature spell from the opponent so narrowing `Any` to creatures misses it.
    if front
        .abilities
        .iter()
        .filter_map(Ability::trigger)
        .any(|t| {
            t.event == TriggerEvent::Casts
                && t.whose == Players::EachOpponent
                && matches!(t.subject, Subject::A(Filter::Any))
        })
    {
        let place = Place::Battlefield(FaceIx::FRONT);
        let mut start = start(def, place, None);
        start.setup.turn = 2;
        start.setup.active = P1;
        start.setup.step = TurnStep::PrecombatMain;
        start.setup.players[P1.index()].hand = &[names::MISHRAS_BAUBLE];
        start.interaction = Vec::leak([start.interaction, &[names::MISHRAS_BAUBLE]].concat());
        out.push(Opening {
            start,
            place,
            stimuli: vec![Stimulus::Try(THEM.casts(names::MISHRAS_BAUBLE))],
            label: "opponent casts a noncreature spell".to_owned(),
        });
    }
    // A dies trigger for "creature or artifact" (`AnyOf([CREATURE, ARTIFACT])`) needs a
    // non-artifact creature and a non-creature artifact to die separately so neither branch
    // can be dropped or conflated with the other.
    if dies_creature_or_artifact(def) {
        dies_creature_or_artifact_openings(def, out);
    }
}

fn dies_creature_or_artifact_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let place = Place::Battlefield(FaceIx::FRONT);
    for (permanent, spell, label) in [
        (
            names::BALDUVIAN_BEARS,
            names::LIGHTNING_BOLT,
            "a non-artifact creature dies",
        ),
        (
            names::MISHRAS_BAUBLE,
            names::SHATTER,
            "a non-creature artifact dies",
        ),
    ] {
        let mut start = start(def, place, None);
        let mine = &mut start.setup.players[P0.index()];
        mine.permanents = Vec::leak(
            [
                mine.permanents,
                &[
                    Permanent::new(permanent),
                    Permanent::new(names::MOUNTAIN),
                    Permanent::new(names::MOUNTAIN),
                ],
            ]
            .concat(),
        );
        mine.hand = Vec::leak([mine.hand, &[spell]].concat());
        start.interaction = Vec::leak([start.interaction, &[permanent, spell]].concat());
        let mut stimuli = preamble(def, place);
        stimuli.extend([
            Stimulus::Try(ME.casts(spell)),
            Stimulus::Aim(ME.targets(permanent)),
        ]);
        out.push(Opening {
            start,
            place,
            stimuli,
            label: label.to_owned(),
        });
    }
}

fn casts_noncreature(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(Ability::trigger)
        .any(|t| {
            t.event == TriggerEvent::Casts
                && matches!(
                    t.subject,
                    Subject::A(Filter::Not(inner))
                        | Subject::Another(Filter::Not(inner))
                        | Subject::ThisOr(Filter::Not(inner))
                        if *inner == Filter::Types(Types::CREATURE)
                )
        })
}

fn dies_creature_or_artifact(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(Ability::trigger)
        .any(|t| {
            if t.event != TriggerEvent::Dies {
                return false;
            }
            let mut has_pair = false;
            let (Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter)) =
                t.subject
            else {
                return false;
            };
            filter.walk(&mut |node| {
                if let vellum_card::Node::Filter(Filter::AnyOf(parts)) = node
                    && parts.contains(&Filter::Types(Types::CREATURE))
                    && parts.contains(&Filter::Types(Types::ARTIFACT))
                {
                    has_pair = true;
                }
            });
            has_pair
        })
}

/// The extra creature can crew or attack alongside the source. Seven cards in the
/// graveyard satisfy threshold and give a return trigger a cheap permanent to target.
fn attack(def: &'static CardDef, place: Place, attacker: Permanent) -> Opening {
    let mut start = start(def, place, None);
    start.setup.players[P1.index()].life = 17;
    let mine = &mut start.setup.players[P0.index()];
    mine.permanents = Vec::leak([mine.permanents, &[attacker]].concat());
    mine.graveyard = &[
        props::VANILLA.card,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
    ];
    Opening {
        place,
        start,
        stimuli: preamble(def, place),
        label: "attack a player with less life".to_owned(),
    }
}

/// Append these after every earlier opening. In particular, a play on which the
/// original trigger does nothing can still expose a broader subject or timing.
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each event whose filter or subject another play tells apart"
)]
pub(in crate::derive) fn trigger_contrasts(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        granted_attack_openings(def, place, face, &mut out);
        for ability in face.abilities {
            let Some(t) = ability.trigger() else { continue };
            if t.delayed || !ability.zones().contains(Zone::Battlefield) {
                continue;
            }
            if let TriggerEvent::Step(step) = t.event {
                step_openings(def, place, face, step, &mut out);
                continue;
            }
            for mut opening in recipe::opposite_player(def, place, *t) {
                with_targets(def, place, &mut opening, face.abilities);
                out.push(opening);
            }
            match (t.event, t.subject) {
                (TriggerEvent::Dies | TriggerEvent::Leaves, subject) => {
                    departure_openings(
                        def,
                        place,
                        face,
                        subject,
                        !ability.targets().is_empty(),
                        &mut out,
                    );
                }
                (TriggerEvent::Sacrifices, Subject::Another(_))
                    if face.types.contains(Types::CREATURE) =>
                {
                    // Sacrifice the source as the sole creature available to pay for a spell.
                    // An extra trigger would resolve in place of the spell.
                    let mut opening =
                        Opening::new(def, place, "sacrifice the source to cast a spell");
                    opening.cast(def, P0, names::VILLAGE_RITES);
                    out.push(opening);
                }
                (TriggerEvent::Attacks, Subject::AttachedTo) => {
                    if let Some(mut opening) =
                        attached(def, place, face, "attack with the attached creature")
                    {
                        attack_lower_life(&mut opening);
                        out.push(opening);
                    }
                }
                (TriggerEvent::Attacks, Subject::This)
                    if !ability.targets().is_empty() || ability.condition().is_some() =>
                {
                    let mut opening =
                        Opening::new(def, place, "attack with a legal trigger target");
                    opening.permanent(P0, props::GREEN_CREATURE.card);
                    with_targets(def, place, &mut opening, face.abilities);
                    attack_lower_life(&mut opening);
                    out.push(opening);
                }
                (
                    TriggerEvent::Blocks { what: None }
                    | TriggerEvent::BecomesBlocked { .. }
                    | TriggerEvent::BecomesBlockedByAtLeast(_)
                    | TriggerEvent::BlocksOrBecomesBlocked { .. },
                    Subject::This,
                ) => {
                    blocked_openings(def, place, &mut out);
                }
                (
                    TriggerEvent::BecomesBlocked { by: Some(filter) }
                    | TriggerEvent::Blocks { what: Some(filter) },
                    Subject::A(_),
                ) if filter.reads_triggering_power() => {
                    out.extend(super::blocks::power_blocks(def, place));
                }
                (TriggerEvent::BlocksOrBecomesBlockedOnce, Subject::AttachedTo) => {
                    out.extend(double_blocked_opening(def, place, face));
                }
                (TriggerEvent::Enters | TriggerEvent::EntersUntapped, Subject::This)
                    if has_subtype(face, Subtype::Aura) =>
                {
                    // An unattached Aura would be in the graveyard before the land entered.
                    if let Some(mut opening) =
                        attached(def, place, face, "play a land after casting the Aura")
                    {
                        opening.stimuli.push(Stimulus::Try(ME.plays(names::PLAINS)));
                        out.push(opening);
                    }
                }
                (TriggerEvent::TurnedFaceUp, Subject::This) => {
                    let mut opening = Opening::new(
                        def,
                        place,
                        "turn another creature face up beside matching permanents",
                    );
                    with_targets(def, place, &mut opening, face.abilities);
                    let mine = &mut opening.start.setup.players[P0.index()];
                    let card = props::VANILLA.card;
                    mine.permanents =
                        Vec::leak([mine.permanents, &[Permanent::new(card).manifested()]].concat());
                    let turn = Action::TurnFaceUp { player: P0, card };
                    opening.stimuli.push(Stimulus::Try(turn));
                    out.push(opening);
                }
                _ => {}
            }
        }
    }
    contrasts::append(def, &mut out);
    out
}

/// An attack on the following turn distinguishes an ability granted for this
/// turn from one that lasts until the controller's next turn.
fn granted_attack_openings(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    out: &mut Vec<Opening>,
) {
    for (index, ability) in face.abilities.iter().enumerate() {
        if ability.kind() != AbilityKind::Activated {
            continue;
        }
        let Behavior::Data(Effect::GrantTrigger {
            ability: granted, ..
        }) = ability.body()
        else {
            continue;
        };
        let Some(trigger) = face
            .abilities
            .get(granted.index())
            .and_then(Ability::trigger)
        else {
            continue;
        };
        if trigger.event != TriggerEvent::Attacks || trigger.until.is_none() {
            continue;
        }
        let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
        let mut opening = Opening::new(
            def,
            place,
            "face an attack after granting an attack trigger",
        );
        opening.stimuli.extend([
            Stimulus::Try(Action::activate(P0, source_name(def, place), index)),
            Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareAttackers),
        ]);
        out.push(opening);
    }
}

/// Begin on the preceding turn and stop with the upkeep resolved, before the draw.
/// For later steps this also tests that nothing happens at upkeep. The ordinary
/// preamble would already have passed both steps by the first main phase.
fn step_openings(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    step: TurnStep,
    out: &mut Vec<Opening>,
) {
    for (player, previous, turn) in [(P0, P1, TURN), (P1, P0, LAST_TURN)] {
        let mut opening = Opening::new(
            def,
            place,
            format!("reach {player:?}'s upkeep before drawing"),
        );
        with_targets(def, place, &mut opening, face.abilities);
        opening.start = opening
            .start
            .at(turn - 1, previous, TurnStep::PostcombatMain);
        opening.stimuli = vec![Stimulus::PassUntil(turn, TurnStep::Upkeep), Stimulus::Keep];
        out.push(opening);
        if step != TurnStep::Upkeep {
            let mut later = Opening::new(def, place, format!("reach {player:?}'s {step:?}"));
            with_targets(def, place, &mut later, face.abilities);
            later
                .stimuli
                .extend([Stimulus::PassUntil(turn, step), Stimulus::Keep]);
            out.push(later);
        }
    }
}

fn attached(def: &'static CardDef, place: Place, face: &Face, label: &str) -> Option<Opening> {
    let aura = has_subtype(face, Subtype::Aura);
    let place = if aura { Place::Hand } else { place };
    let mut opening = Opening::new(def, place, label);
    let host = props::GREEN_CREATURE.card;
    opening.permanent(P0, host);
    with_targets(def, place, &mut opening, face.abilities);
    if aura {
        add_mana_for(&mut opening, P0, def.name, 1);
        opening.cast(def, P0, def.name);
    } else {
        let equip = Action::activate(P0, source_name(def, place), equip_ability(face)?);
        opening.stimuli.push(Stimulus::Try(equip));
    }
    opening.aim(P0, host);
    Some(opening)
}

fn attack_lower_life(opening: &mut Opening) {
    opening.start.setup.players[P1.index()].life = 17;
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
        Stimulus::Keep,
    ]);
}

/// Two creatures can block the attached one, so that the ability is about both.
fn double_blocked_opening(def: &'static CardDef, place: Place, face: &Face) -> Option<Opening> {
    let label = "attack with the attached creature into two blockers";
    let mut opening = attached(def, place, face, label)?;
    opening.permanent(P1, props::VANILLA.card);
    opening.permanent(P1, props::GREEN_WHITE_CREATURE.card);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// A lone attacker keeps the block unambiguous. Stop before combat damage so a
/// temporary bonus is visible even if its recipient would die in combat.
fn blocked_openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let mut block = Opening::new(def, place, "block a ground attacker with the source");
    block.start = block.start.at(TURN - 1, P1, TurnStep::PrecombatMain);
    block.stimuli.clear();
    block.start.setup.players[P1.index()].permanents = const {
        &[
            Permanent::new(props::VANILLA.card),
            Permanent::new(names::ISLAND),
            Permanent::new(names::ISLAND),
            Permanent::new(names::ISLAND),
        ]
    };
    block.stimuli.extend([
        Stimulus::PassUntil(TURN - 1, TurnStep::DeclareBlockers),
        Stimulus::Keep,
    ]);
    out.push(block);

    let mut other = Opening::new(
        def,
        place,
        "block another attacker while the source stays back",
    );
    let mine = &mut other.start.setup.players[P0.index()];
    let mut permanents = mine.permanents.to_vec();
    if let Some(source) = permanents.iter_mut().find(|p| p.card == def.name) {
        *source = source.tapped();
    }
    mine.permanents = Vec::leak(permanents);
    other.permanent(P0, props::GREEN_CREATURE.card);
    other.permanent(P1, props::GREEN_WHITE_CREATURE.card);
    other.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
        Stimulus::Keep,
    ]);
    out.push(other);
}

/// Leave legal targets for the trigger after its source or host has gone.
fn departure_openings(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    subject: Subject,
    targeted: bool,
    out: &mut Vec<Opening>,
) {
    match subject {
        Subject::This => {
            let source = source_name(def, place);
            let mut bounce = Opening::new(def, place, "return the source to hand");
            with_targets(def, place, &mut bounce, face.abilities);
            bounce.cast(def, P0, names::BOOMERANG);
            bounce.aim(P0, source);
            out.push(bounce);
            if targeted {
                let mut kill =
                    Opening::new(def, place, "destroy the source with targets available");
                with_targets(def, place, &mut kill, face.abilities);
                kill.cast(def, P0, names::GET_LOST);
                kill.aim(P0, source);
                out.push(kill);
            }
        }
        Subject::AttachedTo => {
            for spell in [names::BOOMERANG, names::GET_LOST] {
                if let Some(mut opening) =
                    attached(def, place, face, "remove the attached creature")
                {
                    opening.cast(def, P0, spell);
                    opening.aim(P0, props::GREEN_CREATURE.card);
                    out.push(opening);
                }
            }
        }
        Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => {
            filtered_departure(def, place, face, filter, out);
        }
        Subject::Carried(_) | Subject::AttackingYouOrYourPlaneswalkers => {}
    }
}

/// A creature leaving is no contrast for a land or artifact trigger. Use the
/// same matching permanent once for a return to hand and once for destruction.
fn filtered_departure(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    let Some((seat, partner)) =
        crate::derive::position::partners::candidate(def, filter, &|_| false)
    else {
        return;
    };
    let Some(card) = crate::CARDS.get(partner.card) else {
        return;
    };
    let types = card.front().types;
    for destroy in [false, true] {
        let label = if destroy {
            "destroy a matching permanent"
        } else {
            "return a matching permanent to hand"
        };
        let mut opening = Opening::new(def, place, label);
        let setup = &mut opening.start.setup.players[seat.index()];
        if !setup.permanents.iter().any(|p| p.card == partner.card) {
            setup.permanents = Vec::leak([setup.permanents, &[partner]].concat());
            opening.admit(def, partner.card);
        }
        with_targets(def, place, &mut opening, face.abilities);
        if !destroy {
            opening.cast(def, P0, names::BOOMERANG);
        } else if types.contains(Types::LAND) {
            opening.permanent(P0, names::STRIP_MINE);
            opening.admit(def, names::STRIP_MINE);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, names::STRIP_MINE, 1)));
        } else if types.contains(Types::ARTIFACT) {
            opening.cast(def, P0, names::SHATTER);
        } else {
            opening.cast(def, P0, names::GET_LOST);
        }
        opening.aim(P0, partner.card);
        out.push(opening);
    }
}
