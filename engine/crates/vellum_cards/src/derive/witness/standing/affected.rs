//! Openings that show which permanents a static ability changes, and by how much: a permanent
//! that only the printed filter accepts beside the source, a creature that survives "-2/-2",
//! and a permanent that stays because its own "when you control no artifacts" doesn't happen.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Comparison, Condition, CounterKind, Effect,
    Filter, Keywords, LayerSpec, Modification, Node, Objects, Protection, PtSigns, Subtype,
    TriggerEvent, Types, Zone,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Permanent};

use super::board::{self, add};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place};
use crate::derive::recipe::{self, Opening, source_name};
use crate::{names, props};

pub(super) fn openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let face = match place {
        Place::Battlefield(ix) => def.face(ix),
        Place::Hand => {
            shrunk_by_an_aura(def, out);
            return;
        }
        _ => return,
    };
    for ability in face.abilities {
        if let Some(layer) = ability.layer() {
            if layer.condition.is_none() {
                let mut opening =
                    Opening::new(def, place, "beside permanents its filter tells apart");
                if beside(&mut opening, def, layer) {
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
            protected_blocker(def, place, layer, out);
            grown_by_counters(def, place, layer, out);
        }
        if let Some(trigger) = ability.trigger() {
            if let TriggerEvent::State(condition) = trigger.event {
                out.extend(state_not_reached(def, place, condition));
            }
            if has(ability, &|e| matches!(e, Effect::Proliferate)) {
                counter_to_add_to(def, place, trigger, out);
            }
            if makes_a_counting_token(ability) {
                for mut opening in recipe::event_openings(def, place, *trigger) {
                    opening.label = format!("{} beside one more creature", opening.label);
                    opening.permanent(P0, props::GREEN_CREATURE.card);
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
        }
    }
}

fn has(ability: &Ability, wanted: &impl Fn(&Effect) -> bool) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if effect.any(wanted))
}

/// What the ability gives and what it takes from toughness.
fn changes(layer: &LayerSpec) -> (Keywords, i8) {
    let mut keywords = Keywords::NONE;
    let mut lowered = 0;
    for modification in layer.modifications {
        match *modification {
            Modification::AddKeywords(given) => keywords = keywords.union(given),
            Modification::ModifyPt(_, toughness) => lowered = lowered.min(toughness),
            _ => {}
        }
    }
    (keywords, lowered)
}

/// Put beside the source a permanent that `layer` affects and that each neighbour of its filter
/// leaves alone, and for each neighbour that affects it too one that only the neighbour does.
/// The permanent lacks the keywords the ability gives, and survives one more -1/-1 than it
/// takes. False when nothing was added.
pub(super) fn beside(opening: &mut Opening, def: &CardDef, layer: &LayerSpec) -> bool {
    let Some((filter, _)) = board::permanents(layer.affected) else {
        return false;
    };
    let (filter, counter) = board::without_counter(filter);
    let (keywords, lowered) = changes(layer);
    let mut wanted = Vec::new();
    if !keywords.is_empty() {
        wanted.push(board::lacking(keywords));
    }
    if lowered < 0 {
        wanted.push(Filter::Types(Types::CREATURE));
        wanted.push(board::toughness(Comparison::AtLeast, 2 - lowered));
    }
    let Some(partners) = board::partners(def, filter, &wanted) else {
        return false;
    };
    for (player, mut permanent) in std::iter::once(partners.matching).chain(partners.near) {
        if let Some(kind) = counter {
            permanent = permanent.counters(kind, 1);
        }
        add(opening, def, player, permanent);
    }
    true
}

/// "White creatures you control have protection from black": such a creature blocks a black
/// creature that would deal it lethal damage, and stays on the battlefield because that damage
/// is prevented (CR 702.16e). The attacker is the opponent's one creature.
fn protected_blocker(
    def: &'static CardDef,
    place: Place,
    layer: &LayerSpec,
    out: &mut Vec<Opening>,
) {
    let Some((filter, _)) = board::permanents(layer.affected) else {
        return;
    };
    for modification in layer.modifications {
        let Modification::AddProtection(Protection::ColorWords(words)) = *modification else {
            continue;
        };
        let colors = words.read(&Words::NONE);
        for &(color, name, attacker, ..) in super::PROTECTION_CASES {
            if !colors.contains(color) || def.name == attacker {
                continue;
            }
            let wanted = [
                Filter::Types(Types::CREATURE),
                board::toughness(Comparison::AtMost, 2),
            ];
            let Some(partners) = board::partners(def, filter, &wanted) else {
                continue;
            };
            let (player, blocker) = partners.matching;
            if player != P0 {
                continue;
            }
            let label = format!("block a lone {name} attacker with {}", blocker.card);
            let mut opening = Opening::new(def, place, label);
            add(&mut opening, def, P0, blocker);
            board::retain(&mut opening, P1, |p| !board::is_creature(p));
            add(&mut opening, def, P1, Permanent::new(attacker));
            opening.stimuli.extend([
                Stimulus::PassUntil(LAST_TURN, TurnStep::EndOfCombat),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// "Equipped creature gets +1/+1 for each charge counter on this Equipment": the Equipment
/// starts with two counters, and player 0 attaches it.
fn grown_by_counters(
    def: &'static CardDef,
    place: Place,
    layer: &LayerSpec,
    out: &mut Vec<Opening>,
) {
    let counter = layer.modifications.iter().find_map(|m| match m {
        Modification::ModifyPtBy {
            power: Amount::Counters(Objects::This, kind),
            ..
        } => Some(*kind),
        _ => None,
    });
    let equip = def
        .front()
        .abilities
        .iter()
        .position(Ability::equips_a_creature);
    let (Objects::AttachedTo, Some(kind), Some(equip)) = (layer.affected, counter, equip) else {
        return;
    };
    let Ok(equip) = u8::try_from(equip) else {
        return;
    };
    let mut opening = Opening::new(def, place, "attach with two counters on the source");
    board::count_on_source(&mut opening, def, place, kind, 2);
    opening.permanent(P0, props::GREEN_CREATURE.card);
    let source = source_name(def, place);
    opening
        .stimuli
        .push(Stimulus::Try(Action::activate(P0, source, equip)));
    opening.aim(P0, props::GREEN_CREATURE.card);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// "Enchanted creature gets -1/-1 for each Swamp you control": the Aura enchants a 2/10, which
/// survives with a power and toughness that show the count.
fn shrunk_by_an_aura(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    let shrinks = front.abilities.iter().filter_map(Ability::layer).any(|l| {
        l.affected == Objects::AttachedTo
            && l.modifications.iter().any(|m| {
                matches!(
                    m,
                    Modification::ModifyPtBy {
                        signs: PtSigns::Minus,
                        ..
                    }
                )
            })
    });
    let large = names::INDOMITABLE_ANCIENTS;
    if !shrinks || !board::has_subtype(front, Subtype::Aura) || def.name == large {
        return;
    }
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "enchant a creature that survives the count",
    );
    add(&mut opening, def, P1, Permanent::new(large));
    // A count of the cards in "your" hand differs from one of the opponent's only where the
    // hands differ in size.
    let counts_hands = front.abilities.iter().any(|a| {
        let mut found = false;
        a.walk(&mut |node| {
            found |= matches!(
                node,
                Node::Objects(Objects::InZoneOf {
                    zone: Zone::Hand,
                    ..
                })
            );
        });
        found
    });
    if counts_hands {
        let setup = &mut opening.start.setup.players[P1.index()];
        setup.hand = Vec::leak([setup.hand, &[names::ISLAND; 2]].concat());
    }
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.aim(P0, large);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// "When you control no artifacts, sacrifice this creature": with an artifact, the source stays
/// and its own characteristics are seen (CR 603.8).
fn state_not_reached(
    def: &'static CardDef,
    place: Place,
    condition: &Condition,
) -> Option<Opening> {
    let Condition::Compare(
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        Comparison::Equal,
        Amount::Fixed(0),
    ) = condition
    else {
        return None;
    };
    let (player, partner) = board::partners(def, *filter, &[])?.matching;
    let mut opening = Opening::new(def, place, format!("beside {}", partner.card));
    add(&mut opening, def, player, partner);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Proliferate changes nothing where no permanent or player has a counter (CR 701.34a), so the
/// trigger happens while a creature has one.
fn counter_to_add_to(
    def: &'static CardDef,
    place: Place,
    trigger: &vellum_card::Trigger,
    out: &mut Vec<Opening>,
) {
    for mut opening in recipe::event_openings(def, place, *trigger) {
        opening.label = format!("{} beside a counter", opening.label);
        let countered = Permanent::new(props::GREEN_CREATURE.card);
        let countered = countered.counters(CounterKind::PlusOne, 1);
        add(&mut opening, def, P0, countered);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Whether `ability` creates a token whose power or toughness counts permanents. The number of
/// artifacts and the number of creatures can be the same as it appears, so one more creature
/// tells them apart.
fn makes_a_counting_token(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Triggered
        && has(ability, &|effect| {
            let Effect::CreateTokens { token, .. } = effect else {
                return false;
            };
            token.front().abilities.iter().any(|a| {
                a.layer().is_some_and(|layer| {
                    layer.modifications.iter().any(|m| {
                        matches!(
                            m,
                            Modification::ModifyPtBy {
                                power: Amount::Count(_),
                                ..
                            }
                        )
                    })
                })
            })
        })
}
