//! Openings for how many objects an effect takes or makes, and which player it reads: one more
//! object than the effect takes, and a different number for each player where it counts.

use vellum_card::ManaGain;
use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Comparison, Condition, CostAction, CostPart,
    CounterKind, Effect, FaceIx, Filter, KeywordEffect, ManaColor, ManaCost, Node, Objects,
    Players, Seat, Subject, TargetKind, TriggerEvent, Types, Zone,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};
use vellum_scenario_types::{ME, THEM};

use super::apart::{IN_PLAY, bare, find};
use super::has_effect;
use super::reach::{WEARER, attacker, is_aura, opening_for, prepare, present, reach, wear, worn};
use super::sequences::{add_mana_lands, find_safe_permanent};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, early, partners};
use crate::derive::recipe::{Opening, lands_for_mana_spent, matches, spell_target_openings};
use crate::derive::witness::damage::add_permanent;
use crate::derive::witness::library::DIG_FILLER_POOL;
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    out.extend(sacrifice_one_of_more(def, i, ability));
    out.extend(discard_from_more(def, i, ability));
    out.extend(bolster_as_it_dies(def, i, ability));
    out.extend(count_own_permanents(def, i, ability));
    out.extend(count_own_counters(def, i, ability));
    out.extend(create_as_a_land_dies(def, i, ability));
    out.extend(count_beside_a_graveyard_target(def, i, ability));
    out.extend(grow_after_casting(def, ability));
    out.extend(spend_mana_from_an_attack(def, ability));
    pay_for_a_trigger(def, i, ability, out);
}

/// Openings that do not follow from one ability of the front face.
pub(super) fn card_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    out.extend(sacrifice_by_the_wearer(def));
    out.extend(grow_the_wearer(def));
    out.extend(cast_the_hybrid_back_face(def));
    counter_with_a_permanent(def, out);
}

fn aim_at_opponent(ability: &Ability, opening: &mut Opening) {
    if ability
        .targets()
        .iter()
        .any(|t| t.kind == TargetKind::Player)
    {
        opening.stimuli.push(Stimulus::Aim(ME.targets_player(THEM)));
    }
}

/// Add to the side of each of `seats` one more permanent that `filter` accepts than the `count`
/// an effect has a player sacrifice. Their names differ, because a script names what a player
/// chooses, and `XMage` asks even where the two are alike.
fn add_choices(
    def: &CardDef,
    opening: &mut Opening,
    seats: &[Seat],
    filter: Filter,
    count: u8,
) -> bool {
    let mut names: Vec<&str> = vec![WEARER];
    for _ in 0..=count {
        let Some((_, permanent)) = partners::candidate(def, filter, &|name| names.contains(&name))
        else {
            return false;
        };
        if permanent.token {
            return false;
        }
        names.push(permanent.card);
        for &seat in seats {
            add_permanent(opening, def, seat, permanent);
        }
    }
    true
}

/// The fixed number of permanents an instruction of `ability` has a player choose to sacrifice.
fn sacrificed(ability: &Ability) -> Option<(Players, Filter, u8)> {
    find(ability, |e| match *e {
        Effect::SacrificeChosen {
            player,
            filter,
            count: Amount::Fixed(count @ 1..=3),
            ..
        } => Some((player, filter, count)),
        _ => None,
    })
}

/// Give each player one more permanent than a spell, a trigger of another player's step, an
/// Aura or a blocking creature has someone sacrifice. The triggers with "you sacrifice" that
/// `apart::sacrifice_from_several` can reach have theirs there.
fn sacrifice_one_of_more(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let (player, filter, count) = sacrificed(ability)?;
    let aura = is_aura(def);
    let blocks = ability
        .trigger()
        .is_some_and(|t| matches!(t.event, TriggerEvent::Blocks { .. }));
    if player == Players::You && !aura && !blocks {
        return None;
    }
    if ability.kind() == AbilityKind::Activated {
        return None;
    }
    let label = format!("have {count} of more sacrificed");
    let mut opening = if aura {
        let mut opening = worn(def, label);
        wear(def, &mut opening).then_some(())?;
        opening
    } else {
        opening_for(def, ability, label)
    };
    // Only a targeted opponent has some, so nothing else the spell does has a tie to choose from.
    let seats: &[Seat] = if matches!(player, Players::Target(_)) {
        &[P1]
    } else if blocks {
        // The opponent attacks with one creature, which the source is there to block.
        &[P0]
    } else {
        &[P0, P1]
    };
    if !add_choices(def, &mut opening, seats, filter, count) {
        return None;
    }
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    aim_at_opponent(ability, &mut opening);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// As [`sacrifice_one_of_more`] for a trigger that the Aura `def` gives the enchanted creature.
fn sacrifice_by_the_wearer(def: &'static CardDef) -> Option<Opening> {
    if !is_aura(def) {
        return None;
    }
    let (filter, count, step) = def.front().grants.iter().find_map(|granted| {
        let (_, filter, count) = sacrificed(granted)?;
        match granted.trigger()?.event {
            TriggerEvent::Step(step) => Some((filter, count, step)),
            _ => None,
        }
    })?;
    let mut opening = worn(def, format!("have the wearer sacrifice {count} of more"));
    wear(def, &mut opening).then_some(())?;
    add_choices(def, &mut opening, &[P0, P1], filter, count).then_some(())?;
    opening
        .stimuli
        .extend([Stimulus::PassUntil(TURN + 2, step), Stimulus::Keep]);
    Some(opening)
}

/// Have the opponent discard from a hand with two more cards than the effect takes.
fn discard_from_more(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let count = find(ability, |e| match *e {
        Effect::Discard {
            player: Players::Target(_),
            count: Amount::Fixed(count @ 3..=6),
        } => Some(usize::from(count)),
        _ => None,
    })?;
    let mut opening = opening_for(def, ability, format!("discard {count} of more cards"));
    let hand: Vec<_> = DIG_FILLER_POOL
        .into_iter()
        .filter(|&card| card != def.name)
        .take(count + 2)
        .collect();
    for &card in &hand {
        opening.admit(def, card);
    }
    opening.start.setup.players[P1.index()].hand = Vec::leak(hand);
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    aim_at_opponent(ability, &mut opening);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Keep a creature beside a source that bolsters as it dies, so the counters have somewhere
/// to go.
fn bolster_as_it_dies(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let dies = ability.trigger().is_some_and(|t| {
        matches!(t.subject, Subject::This)
            && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
    });
    if !dies
        || !has_effect(ability, &|e| {
            matches!(e, Effect::Keyword(KeywordEffect::Bolster { .. }))
        })
    {
        return None;
    }
    let mut opening = opening_for(def, ability, "die beside a creature to bolster");
    opening.permanent(P0, WEARER);
    opening.admit(def, WEARER);
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// What an effect counts among the permanents "you control", when it is all it reads.
fn counted(ability: &Ability) -> Option<Filter> {
    let filter = find(ability, |e| match *e {
        Effect::Draw {
            player: Players::You,
            count: Amount::Count(objects),
        }
        | Effect::GainLife {
            player: Players::You,
            amount: Amount::Count(objects),
        } => match *objects {
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            } => Some(filter),
            _ => None,
        },
        _ => None,
    })?;
    let mut yours = false;
    filter.walk(&mut |node| {
        yours |= matches!(
            node,
            Node::Filter(Filter::Whose(
                Players::You | Players::YouAnd(Players::EachTeammate)
            ))
        );
    });
    yours.then_some(filter)
}

/// Give player 0 two of the permanents an effect counts and the opponent none. The usual
/// positions have none of a creature with a counter or an attacking one, or as many for each
/// player, and then a count for the other player is the same.
fn count_own_permanents(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let filter = counted(ability)?;
    let (mut attacking, mut counter) = (false, None);
    filter.walk(&mut |node| match node {
        Node::Filter(Filter::Attacking) => attacking = true,
        Node::Filter(&Filter::WithCounter(kind)) => {
            counter = Some(kind.unwrap_or(CounterKind::PlusOne));
        }
        _ => {}
    });
    let crew = def.front().abilities.iter().position(|a| {
        has_effect(a, &|_| true)
            && (a.cost().parts().iter())
                .any(|part| matches!(part, CostPart::Chosen(CostAction::Tap, _)))
    });
    let mut opening = opening_for(def, ability, "count two permanents of one player's");
    for _ in 0..2 {
        let permanent = if attacking {
            attacker(def, &opening, filter, P0)?
        } else if let Some(kind) = counter {
            let creature = find_safe_permanent(def, |c| {
                c.front().types.contains(Types::CREATURE) && !present(&opening, c.name)
            })?;
            Permanent::new(creature).counters(kind, 1)
        } else {
            let card = find_safe_permanent(def, |c| {
                !c.front().types.contains(Types::LAND)
                    && !present(&opening, c.name)
                    && matches(filter, c, P0, Zone::Battlefield)
            })?;
            Permanent::new(card)
        };
        add_permanent(&mut opening, def, P0, permanent);
    }
    if let Some(crew) = crew.and_then(|crew| u8::try_from(crew).ok()) {
        opening.permanent(P0, names::HILL_GIANT);
        opening.admit(def, names::HILL_GIANT);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, crew)));
    }
    if attacking {
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers));
    }
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Start the source with three of the counters that an activated ability of its counts.
fn count_own_counters(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    if ability.kind() != AbilityKind::Activated {
        return None;
    }
    let mut kind = None;
    ability.walk(&mut |node| {
        if let Node::Amount(&Amount::Counters(Objects::This, counted)) = node {
            kind = Some(counted);
        }
    });
    let kind = kind.filter(|&kind| kind != CounterKind::Loyalty)?;
    let mut opening = opening_for(def, ability, "count three counters on the source");
    let setup = &mut opening.start.setup.players[P0.index()];
    let mut permanents = setup.permanents.to_vec();
    let source = permanents.iter_mut().find(|p| p.card == def.name)?;
    *source = source.counters(kind, 3);
    setup.permanents = Vec::leak(permanents);
    if !prepare(def, ability, &mut opening) || !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Bring about a trigger with "you may pay [mana]", once with the lands for that payment and
/// once with only lands that cannot pay it, which a cost of any mana would accept.
fn pay_for_a_trigger(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    let trigger = ability.trigger().filter(|t| {
        matches!(
            t.event,
            TriggerEvent::Dies | TriggerEvent::Casts | TriggerEvent::Enters
        )
    });
    let cost = find(ability, |e| match *e {
        Effect::MayPay {
            player: Players::You,
            cost,
        } if cost.parts().is_empty() && cost.mana.generic == 0 => Some(cost.mana),
        _ => None,
    });
    let (Some(_), Some(cost)) = (trigger, cost) else {
        return;
    };
    for (label, paid) in [
        ("pay for a trigger", true),
        ("fail to pay for a trigger", false),
    ] {
        let mut opening = opening_for(def, ability, label);
        if paid {
            // Casting the card may tap these lands for its generic mana first.
            for _ in 0..=def.front().cost.generic {
                add_mana_lands(&mut opening, P0, cost);
            }
        }
        if !reach(def, i, ability, &mut opening) {
            return;
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Cast a back face that costs hybrid mana, such as an Adventure, with the lands for it. The
/// usual lands are counted from the colored symbols alone.
fn cast_the_hybrid_back_face(def: &'static CardDef) -> Option<Opening> {
    let ix = def.printed_face_ixs().find(|&ix| ix != FaceIx::FRONT)?;
    let face = def.face(ix);
    let spell = face.spell_ability()?;
    if !face.cost.hybrid.has_pairs() || !spell.targets().is_empty() || spell.modes().is_some() {
        return None;
    }
    let mut opening = bare(def, Place::Hand, "cast the back face for its hybrid mana");
    let lands = lands_for_mana_spent(face.cost, ManaCost::NONE)?;
    let setup = &mut opening.start.setup.players[P0.index()];
    setup.permanents = Vec::leak([setup.permanents, &lands].concat());
    opening.stimuli.extend([
        Stimulus::Try(Action::cast_face(P0, def.name, ix)),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Counter a spell of the opponent's with a spell whose effect depends on a permanent player 0
/// controls, while they control one.
fn counter_with_a_permanent(def: &'static CardDef, out: &mut Vec<Opening>) {
    let Some(filter) = def.front().spell_ability().and_then(|spell| {
        find(spell, |e| match *e {
            Effect::If {
                condition:
                    Condition::Compare(
                        Amount::Count(Objects::All {
                            zone: Zone::Battlefield,
                            filter,
                        }),
                        ..,
                    ),
                ..
            } => Some(*filter),
            _ => None,
        })
    }) else {
        return;
    };
    let Some(card) = [props::FLIER.card, props::ARTIFACT.card]
        .into_iter()
        .find(|card| {
            CARDS
                .get(card)
                .is_some_and(|c| matches(filter, c, P0, Zone::Battlefield))
        })
    else {
        return;
    };
    for mut opening in spell_target_openings(def) {
        opening.label = format!("{} beside {card}", opening.label);
        opening.permanent(P0, card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Destroy a land whose own trigger creates tokens or draws cards.
fn create_as_a_land_dies(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let dies = ability
        .trigger()
        .is_some_and(|t| t.event == TriggerEvent::Dies && matches!(t.subject, Subject::This));
    if !dies || !def.front().types.contains(Types::LAND) {
        return None;
    }
    let mut opening = opening_for(def, ability, "destroy the land");
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Cast a spell that targets a card in a graveyard and then reads how many permanents its
/// caster controls, with just enough of them. The positions with such a card lack the
/// permanents, and the ones with the permanents lack the card.
fn count_beside_a_graveyard_target(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
) -> Option<Opening> {
    let target = (ability.targets().iter()).find(|t| t.kind == TargetKind::GraveyardCard)?;
    let (filter, count) = find(ability, |e| match *e {
        Effect::If {
            condition:
                Condition::Compare(
                    Amount::Count(Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    }),
                    Comparison::AtLeast,
                    Amount::Fixed(count @ 1..=4),
                ),
            ..
        } => Some((*filter, count)),
        _ => None,
    })?;
    if ability.kind() != AbilityKind::Spell {
        return None;
    }
    let mut opening = opening_for(
        def,
        ability,
        format!("target a graveyard card beside {count} counted permanents"),
    );
    opening.graveyard_target(def, target.filter);
    let card = find_safe_permanent(def, |c| matches(filter, c, P0, Zone::Battlefield))?;
    for _ in 0..count {
        add_permanent(&mut opening, def, P0, Permanent::new(card));
    }
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Cast the source, then hit a player with a creature that was there before it, for a trigger
/// that puts counters on the source. A card with vanishing or echo that starts on the
/// battlefield plays its upkeep first, and may be gone before anything attacks. The play goes
/// on past the next upkeep, which takes one of the counters.
fn grow_after_casting(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let trigger = ability.trigger()?;
    let Subject::A(filter) = trigger.subject else {
        return None;
    };
    if !matches!(trigger.event, TriggerEvent::DealsDamage { .. })
        || !early(def, IN_PLAY)
        || !has_effect(ability, &|e| {
            matches!(
                e,
                Effect::AddCounters {
                    objects: Objects::This,
                    ..
                }
            )
        })
        || !CARDS
            .get(WEARER)
            .is_some_and(|c| matches(filter, c, P0, Zone::Battlefield))
    {
        return None;
    }
    let mut opening = bare(def, Place::Hand, "hit a player after casting the source");
    opening.permanent(P0, WEARER);
    opening.admit(def, WEARER);
    add_mana_lands(&mut opening, P0, def.front().cost);
    opening.cast(def, P0, def.name);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN + 2, TurnStep::Draw),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Spend all the red mana an attack trigger adds on Lightning Bolts, with one more in hand than
/// it pays for and no other source of mana. Mana left over at the end of a step shows nowhere.
fn spend_mana_from_an_attack(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let bolt = names::LIGHTNING_BOLT;
    let attacks = ability
        .trigger()
        .is_some_and(|t| t.event == TriggerEvent::Attacks && matches!(t.subject, Subject::This));
    let count = find(ability, |e| match *e {
        Effect::Mana(ManaGain::OfKind {
            kind: ManaColor::Red,
            amount: Amount::Fixed(count @ 1..=4),
            ..
        }) => Some(usize::from(count)),
        _ => None,
    })?;
    if !attacks || def.name == bolt {
        return None;
    }
    let mut opening = bare(def, IN_PLAY, "spend the mana an attack adds");
    let setup = &mut opening.start.setup.players[P0.index()];
    setup.permanents = Vec::leak(vec![Permanent::new(def.name)]);
    setup.hand = Vec::leak(vec![bolt; count + 1]);
    opening.admit(def, bolt);
    opening
        .stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers));
    for _ in 0..count {
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P0, bolt)),
            Stimulus::Aim(ME.targets_player(THEM)),
        ]);
    }
    opening.stimuli.extend([
        Stimulus::Act(Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: bolt,
            available: false,
        })),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Equip a creature and destroy another, for an Equipment that puts counters on the creature
/// wearing it as others die. `effects::equipment_other_dies_openings` names the front face,
/// which an Equipment with an Adventure does not have a name of its own for.
fn grow_the_wearer(def: &'static CardDef) -> Option<Opening> {
    if is_aura(def) || !def.front().name.is_empty() {
        return None;
    }
    let watches = def.front().abilities.iter().any(|a| {
        a.trigger().is_some_and(|t| {
            t.event == TriggerEvent::Dies
                && matches!(t.subject, Subject::A(_) | Subject::Another(_))
        }) && has_effect(a, &|e| {
            matches!(
                e,
                Effect::AddCounters {
                    objects: Objects::AttachedTo,
                    ..
                }
            )
        })
    });
    if !watches {
        return None;
    }
    let mut opening = worn(def, "equip a creature and destroy another");
    wear(def, &mut opening).then_some(())?;
    opening.permanent(P0, props::FLIER.card);
    opening.permanent(P0, names::PLAINS);
    opening.permanent(P0, names::PLAINS);
    opening.cast(def, P0, names::GET_LOST);
    opening.aim(P0, props::FLIER.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
