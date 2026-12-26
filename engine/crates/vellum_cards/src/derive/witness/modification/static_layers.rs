//! Late openings for static abilities: static conditions (equipped, hand-size thresholds,
//! controlled-permanent counts), negative-toughness Auras, token lords, and Equipment static
//! grants and keyword removals. Kept separate from temporary-modification openings and appended
//! at the end of [`super::modification_openings`] so earlier scenario numbers stay unchanged.

use vellum_card::words::Words;
use vellum_card::{
    AbilityKind, Amount, CardDef, Comparison, Condition, CounterKind, FaceIx, Filter, Keywords,
    Modification, Node, Objects, Players, PtSigns, Subtype,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};

use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, matches, plain_cards, source_name};
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    static_condition_openings(def, out);
    static_negative_aura_openings(def, out);
    static_token_lord_openings(def, out);
    equipment_static_openings(def, out);
    hand_shrink_static_openings(def, out);
}

fn filter_has_token(filter: Filter) -> bool {
    let mut found = false;
    filter.walk(&mut |node| {
        if matches!(node, Node::Filter(Filter::Token)) {
            found = true;
        }
    });
    found
}

/// Find the equip ability index on an Equipment card face, if any.
fn equip_index(face: &vellum_card::Face) -> Option<u8> {
    face.abilities
        .iter()
        .enumerate()
        .find(|(_, a)| a.equips_a_creature())
        .and_then(|(i, _)| u8::try_from(i).ok())
}

/// Exercise static `LayerSpec` conditions on both outcomes (holding and not holding):
/// - `Condition::Is(Objects::This, Filter::Equipped)`: attach Equipment beside another creature,
///   then unequip/remove it; also test unequipped with a `+1/+1` counter to distinguish
///   `Filter::Equipped` from `Filter::Modified` and `Filter::WithCounter(None)`.
/// - `Zone::Hand` card-count thresholds (`Akki Underling`, `Deathmask Nezumi`): test both
///   `threshold - 1` and `threshold` cards in hand beside another creature.
/// - `Zone::Battlefield` count conditions (e.g. controlling a Token or a specific permanent):
///   test with a matching permanent on P0's battlefield and on P1's battlefield.
fn static_condition_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(face_ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for ability in def.face(face_ix).abilities {
            let Some(layer) = ability.layer() else {
                continue;
            };
            let Some(condition) = layer.condition else {
                continue;
            };
            match condition {
                Condition::Is(Objects::This, Filter::Equipped) => {
                    equipped_condition_openings(def, place, source, out);
                }
                Condition::Compare(
                    Amount::Count(Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: Players::You,
                        filter: Filter::Any,
                    }),
                    comparison,
                    Amount::Fixed(n),
                ) => {
                    hand_count_condition_openings(def, place, comparison, i32::from(n), out);
                }
                Condition::Compare(
                    Amount::Count(Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    }),
                    _,
                    Amount::Fixed(n),
                ) => {
                    battlefield_count_condition_openings(def, place, *filter, usize::from(n), out);
                }
                _ => {}
            }
        }
    }
}

fn equipped_condition_openings(
    def: &'static CardDef,
    place: Place,
    source: &'static str,
    out: &mut Vec<Opening>,
) {
    if def.name == props::EQUIPMENT.card {
        return;
    }
    // 1) Attach Equipment to `def` beside another creature (`StaticAffected`, `StaticModification`).
    let mut equipped = Opening::new(def, place, "equip to satisfy static equipped condition");
    equipped.permanent(P0, props::EQUIPMENT.card);
    equipped.admit(def, props::EQUIPMENT.card);
    equipped.permanent(P0, props::VANILLA.card);
    equipped.admit(def, props::VANILLA.card);
    equipped.stimuli.push(Stimulus::Try(Action::activate(
        P0,
        props::EQUIPMENT.card,
        1,
    )));
    equipped.aim(P0, source);
    equipped.stimuli.push(Stimulus::Keep);
    out.push(equipped);

    // 2) Attach then remove Equipment with Shatter (both outcomes in one play).
    if def.name != names::SHATTER {
        let mut removed = Opening::new(
            def,
            place,
            "equip then remove equipment to drop static equipped condition",
        );
        removed.permanent(P0, props::EQUIPMENT.card);
        removed.admit(def, props::EQUIPMENT.card);
        removed.permanent(P0, names::MOUNTAIN);
        removed.stimuli.push(Stimulus::Try(Action::activate(
            P0,
            props::EQUIPMENT.card,
            1,
        )));
        removed.aim(P0, source);
        removed.cast(def, P0, names::SHATTER);
        removed.aim(P0, props::EQUIPMENT.card);
        removed.stimuli.push(Stimulus::Keep);
        out.push(removed);
    }

    // 3) Unequipped with a +1/+1 counter: distinguishes `Filter::Equipped` from
    //    `Filter::Modified` and `Filter::WithCounter(None)`.
    let mut countered = Opening::new(
        def,
        place,
        "unequipped with a +1/+1 counter against static equipped condition",
    );
    let permanents = countered.start.setup.players[P0.index()]
        .permanents
        .iter()
        .map(|&p| {
            if p.card == source {
                p.counters(CounterKind::PlusOne, 1)
            } else {
                p
            }
        })
        .collect();
    countered.start.setup.players[P0.index()].permanents = Vec::leak(permanents);
    countered.stimuli.push(Stimulus::Keep);
    out.push(countered);
}

fn hand_count_condition_openings(
    def: &'static CardDef,
    place: Place,
    comparison: Comparison,
    threshold: i32,
    out: &mut Vec<Opening>,
) {
    let below = (threshold - 1).max(0);
    let at = threshold.max(0);
    let above = threshold + 1;
    let mut counts = vec![below, at];
    if !comparison.holds(at, threshold) {
        counts.push(above);
    }
    for count in counts {
        let count_usize = usize::try_from(count).unwrap_or(0);
        let mut opening = Opening::new(
            def,
            place,
            format!("static hand-count condition with {count} cards in hand"),
        );
        opening.permanent(P0, props::VANILLA.card);
        opening.admit(def, props::VANILLA.card);
        opening.start.setup.players[P0.index()].hand = Vec::leak(vec![names::ISLAND; count_usize]);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

fn battlefield_count_condition_openings(
    def: &'static CardDef,
    place: Place,
    filter: Filter,
    threshold: usize,
    out: &mut Vec<Opening>,
) {
    if filter_has_token(filter) && def.name != names::VITU_GHAZI_GUILDMAGE {
        for player in [P0, P1] {
            let mut opening = Opening::new(
                def,
                place,
                format!("create one token as {player} for static token condition"),
            );
            opening.own_turn(player);
            opening.permanent(P0, props::VANILLA.card);
            opening.admit(def, props::VANILLA.card);
            opening.permanent(player, names::VITU_GHAZI_GUILDMAGE);
            opening.admit(def, names::VITU_GHAZI_GUILDMAGE);
            opening.permanent(player, names::FOREST);
            opening.permanent(player, names::PLAINS);
            for _ in 0..4 {
                opening.permanent(player, names::ISLAND);
            }
            opening.stimuli.push(Stimulus::Try(Action::activate(
                player,
                names::VITU_GHAZI_GUILDMAGE,
                0,
            )));
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        return;
    }
    let partner = plain_cards()
        .chain(crate::derive::partner_cards().iter().map(|c| c.name))
        .filter(|&name| name != def.name)
        .find(|&name| {
            CARDS
                .get(name)
                .is_some_and(|card| matches(filter, card, P0, Zone::Battlefield))
        });
    let Some(partner) = partner else {
        return;
    };
    let count = threshold.max(1);
    for player in [P0, P1] {
        let mut opening = Opening::new(
            def,
            place,
            format!("static condition with {count} {partner} under {player}"),
        );
        opening.permanent(P0, props::VANILLA.card);
        opening.admit(def, props::VANILLA.card);
        for _ in 0..count {
            opening.permanent(player, partner);
        }
        opening.admit(def, partner);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// For an Aura with a static negative-toughness modification (`Dead Weight`, `Boon of Emrakul`,
/// `Enfeeblement`, etc.), enchant `Indomitable Ancients` (with extra `+1/+1` counters if needed)
/// so the enchanted creature survives `-(lowered + 1)` toughness and exposes the exact P/T delta.
fn static_negative_aura_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    if !front.subtypes.read(&Words::NONE).contains(Subtype::Aura)
        || def.name == names::INDOMITABLE_ANCIENTS
    {
        return;
    }
    let mut lowered = 0u8;
    for ability in front.abilities {
        let Some(layer) = ability.layer() else {
            continue;
        };
        for m in layer.modifications {
            if let Modification::ModifyPt(_, t) = *m
                && t < 0
            {
                lowered = lowered.max(t.unsigned_abs());
            }
        }
    }
    if lowered == 0 {
        return;
    }
    let counters = (lowered + 2).saturating_sub(10);
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "enchant large creature with negative-toughness aura",
    );
    let setup = &mut opening.start.setup.players[P1.index()];
    let mut permanents = setup.permanents.to_vec();
    permanents
        .push(Permanent::new(names::INDOMITABLE_ANCIENTS).counters(CounterKind::PlusOne, counters));
    setup.permanents = Vec::leak(permanents);
    opening.admit(def, names::INDOMITABLE_ANCIENTS);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.aim(P0, names::INDOMITABLE_ANCIENTS);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// For a static ability affecting creature tokens (`Intangible Virtue`, `Illness in the Ranks`,
/// `Virulent Plague`, `Phantom General`, etc.), create a 3/3 Centaur token for each player
/// (using `Vitu-Ghazi Guildmage`, so even `-2/-2` leaves a surviving 1/1 token) beside a
/// non-token creature (`props::VANILLA.card`) and an artifact (`props::ARTIFACT.card`).
fn static_token_lord_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::VITU_GHAZI_GUILDMAGE {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(face_ix) = place else {
            continue;
        };
        let has_token_layer = def.face(face_ix).abilities.iter().any(|ability| {
            ability.layer().is_some_and(|layer| {
                matches!(
                    layer.affected,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    } if filter_has_token(filter)
                )
            })
        });
        if !has_token_layer {
            continue;
        }
        for player in [P0, P1] {
            let mut opening = Opening::new(
                def,
                place,
                format!("create 3/3 token as {player} beside static token anthem"),
            );
            opening.own_turn(player);
            opening.permanent(P0, props::VANILLA.card);
            opening.admit(def, props::VANILLA.card);
            opening.permanent(player, names::VITU_GHAZI_GUILDMAGE);
            opening.admit(def, names::VITU_GHAZI_GUILDMAGE);
            opening.permanent(player, names::FOREST);
            opening.permanent(player, names::PLAINS);
            for _ in 0..4 {
                opening.permanent(player, names::ISLAND);
            }
            opening.stimuli.push(Stimulus::Try(Action::activate(
                player,
                names::VITU_GHAZI_GUILDMAGE,
                0,
            )));
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// For an Equipment with a static `Modification::Grant` (activated or triggered) or
/// `Modification::LoseKeywords`:
/// - Activated grant: equip to `props::VANILLA`, activate the granted ability, assert an
///   unequipped creature cannot activate it (`StaticAffected`), and in a second opening remove
///   the Equipment with `Shatter` and assert the granted ability is gone.
/// - Triggered grant: equip to `props::VANILLA` and go to combat (covering attack triggers).
/// - `LoseKeywords`: equip to `props::FLIER` so losing flying (or another keyword) is observed.
fn equipment_static_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    if !front
        .subtypes
        .read(&Words::NONE)
        .contains(Subtype::Equipment)
    {
        return;
    }
    let Some(equip_ix) = equip_index(front) else {
        return;
    };
    let mut has_activated_grant = false;
    let mut has_triggered_grant = false;
    let mut loses_keywords = false;
    for ability in front.abilities {
        let Some(layer) = ability.layer() else {
            continue;
        };
        if layer.affected != Objects::AttachedTo {
            continue;
        }
        for m in layer.modifications {
            match *m {
                Modification::Grant(ix) => {
                    if let Some(granted) = front.grants.get(ix.index()) {
                        match granted.kind() {
                            AbilityKind::Activated => has_activated_grant = true,
                            AbilityKind::Triggered => has_triggered_grant = true,
                            _ => {}
                        }
                    }
                }
                Modification::LoseKeywords(_) => loses_keywords = true,
                _ => {}
            }
        }
    }
    let place = Place::Battlefield(FaceIx::FRONT);
    if has_activated_grant {
        equipment_activated_grant_openings(def, place, equip_ix, out);
    }
    if has_triggered_grant {
        let mut attack = Opening::new(def, place, "equip creature and attack for granted trigger");
        attack.permanent(P0, props::VANILLA.card);
        attack.admit(def, props::VANILLA.card);
        attack
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, equip_ix)));
        attack.aim(P0, props::VANILLA.card);
        attack
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
        attack.stimuli.push(Stimulus::Keep);
        out.push(attack);
    }
    if loses_keywords {
        let mut flier = Opening::new(def, place, "equip flier to observe lost keyword");
        flier.permanent(P0, props::FLIER.card);
        flier.admit(def, props::FLIER.card);
        // Add extra lands in case the equip cost is high (e.g. Colossus Hammer's {8}).
        for _ in 0..4 {
            flier.permanent(P0, names::ISLAND);
        }
        flier
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, equip_ix)));
        flier.aim(P0, props::FLIER.card);
        flier.stimuli.push(Stimulus::Keep);
        out.push(flier);
    }
}

fn equipment_activated_grant_openings(
    def: &'static CardDef,
    place: Place,
    equip_ix: u8,
    out: &mut Vec<Opening>,
) {
    let mut active = Opening::new(def, place, "equip creature and activate granted ability");
    active.permanent(P0, props::VANILLA.card);
    active.admit(def, props::VANILLA.card);
    active.permanent(P0, props::GREEN_CREATURE.card);
    active.admit(def, props::GREEN_CREATURE.card);
    active
        .stimuli
        .push(Stimulus::Try(Action::activate(P0, def.name, equip_ix)));
    active.aim(P0, props::VANILLA.card);
    active.stimuli.push(Stimulus::Try(Action::activate_granted(
        P0,
        props::VANILLA.card,
        0,
    )));
    active.stimuli.push(Stimulus::Act(Action::assert(
        Assertion::ActivationAvailable {
            player: P0,
            card: props::GREEN_CREATURE.card,
            available: false,
        },
    )));
    active.stimuli.push(Stimulus::Keep);
    out.push(active);

    if def.name != names::SHATTER {
        let mut removed = Opening::new(
            def,
            place,
            "equip then remove equipment to lose granted ability",
        );
        removed.permanent(P0, props::VANILLA.card);
        removed.admit(def, props::VANILLA.card);
        removed.permanent(P0, names::MOUNTAIN);
        removed
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, equip_ix)));
        removed.aim(P0, props::VANILLA.card);
        removed.cast(def, P0, names::SHATTER);
        removed.aim(P0, def.name);
        removed.stimuli.push(Stimulus::Act(Action::assert(
            Assertion::ActivationAvailable {
                player: P0,
                card: props::VANILLA.card,
                available: false,
            },
        )));
        removed.stimuli.push(Stimulus::Keep);
        out.push(removed);
    }
}

/// For a creature with a static `ModifyPtBy` that shrinks it for each card in hand (such as
/// Dread Slag), start with 1 card in P0's hand so it survives with a non-zero shrink (exposing
/// the exact power/toughness multipliers) and attack into a blocker when it has trample.
fn hand_shrink_static_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    let has_hand_shrink = front.abilities.iter().any(|ability| {
        ability.layer().is_some_and(|layer| {
            layer.affected == Objects::This
                && layer.modifications.iter().any(|m| {
                    matches!(
                        m,
                        Modification::ModifyPtBy {
                            signs: PtSigns::Minus,
                            ..
                        }
                    )
                })
        })
    });
    if !has_hand_shrink {
        return;
    }
    let place = Place::Battlefield(FaceIx::FRONT);
    let mut opening = Opening::new(def, place, "static hand-shrink with one card in hand");
    opening.start.setup.players[P0.index()].hand = Vec::leak(vec![names::ISLAND]);
    if front.keywords.contains(Keywords::TRAMPLE) {
        opening.permanent(P1, props::VANILLA.card);
        opening.admit(def, props::VANILLA.card);
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
    }
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}
