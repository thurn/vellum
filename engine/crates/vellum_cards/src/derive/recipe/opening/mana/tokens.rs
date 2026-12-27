//! Opening positions for tokens created by a card's spells, triggers or activated abilities.

use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Condition, CostAction, CounterKind, Effect,
    FaceIx, Filter, Keywords, ManaColor, ManaCost, ManaSet, Measure, Modification, Objects, Span,
    Subject, Tally, TargetKind, TriggerEvent, Types,
};
use vellum_engine::{CardTable, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick};
use vellum_scenario_types::ME;

use super::super::super::ability_costs::{admit_spare, spare_sources};
use super::{Opening, lands_for_mana_spent, payment, reflect, spend_with, taps_and_sacrifices};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{CARDS, names, props};

/// Play the ability that creates the token, then spend the mana it makes.
pub(super) fn token_opening(
    def: &'static CardDef,
    token: &CardDef,
    double: bool,
    color: ManaColor,
) -> Option<Opening> {
    let label = format!("create {} and spend its mana", token.name);
    let lands = |cost| maker_lands(cost, double, color);
    let mut out = make_token(def, token, label, &lands, usize::from(double), &[])?;
    if double {
        reflect(&mut out, def);
    }
    Some(out)
}

/// Append openings for spend-restricted mana abilities on created tokens (such as Powerstone
/// tokens whose `{C}` cannot cast nonartifact spells), using an activated `{C}` ability on a
/// permanent from `cards` so colour swaps, amount increases, tap drops and sacrifice swaps are
/// all observable under `Seen::ByOracles`.
pub(super) fn append_extra_token_product_openings(
    cards: &CardTable,
    def: &'static CardDef,
    openings: &mut Vec<Opening>,
) {
    for &token in def.tokens {
        for ability in token.front().abilities {
            if ability.kind() != AbilityKind::Mana || ability.spend().is_none() {
                continue;
            }
            let Some((color, _)) = payment(ability, &[]) else {
                continue;
            };
            if color == ManaColor::Colorless
                && let Some(out) = restricted_spell(cards, def, token, ability)
            {
                openings.push(out);
            }
            if color == ManaColor::Colorless
                && let Some((spender, spender_ix)) = colorless_ability_spender(cards, def)
            {
                let activations = created_token_count(def, token, spender) + own_colorless(def);
                let label = format!("create {} and activate a colorless ability", token.name);
                let double = taps_and_sacrifices(ability);
                let lands = |cost| maker_lands(cost, double, color);
                let extra = [Permanent::new(spender)];
                if let Some(mut out) =
                    make_token(def, token, label, &lands, usize::from(double), &extra)
                {
                    out.admit(def, spender);
                    if double {
                        reflect(&mut out, def);
                    }
                    for _ in 0..activations {
                        out.stimuli
                            .push(Stimulus::Try(Action::activate(P0, spender, spender_ix)));
                    }
                    out.stimuli
                        .push(Stimulus::Act(ME.can_activate(spender, false)));
                    out.stimuli.push(Stimulus::Keep);
                    openings.push(out);
                }
                continue;
            }
            if let Some(out) = token_opening(def, token, taps_and_sacrifices(ability), color) {
                spend_with(cards, def, out, color, 0, ability.spend(), openings);
            }
        }
    }
}

/// An ability payment never checks the restriction on spells. Ask for a
/// noncreature spell that needs one more mana than the lands can pay after
/// the token untaps. A restriction changed to creature spells then stops it.
fn restricted_spell(
    cards: &CardTable,
    def: &'static CardDef,
    token: &CardDef,
    ability: &Ability,
) -> Option<Opening> {
    let restriction = ability.spend()?;
    let mut out = token_opening(def, token, false, ManaColor::Colorless)?;
    let lands = out.start.setup.players[P0.index()]
        .permanents
        .iter()
        .filter(|p| {
            cards
                .get(p.card)
                .is_some_and(|c| c.face(p.face).types.contains(Types::LAND))
        })
        .count();
    let price = ManaCost::generic(u8::try_from(lands + 1).ok()?);
    let spell = super::restricted_card(cards, def, price, restriction)?;
    out.label = format!("cast a spell with restricted mana from {}", token.name);
    out.cast(def, P0, spell);
    out.stimuli.push(Stimulus::Announce);
    Some(out)
}

/// A permanent in `cards` (other than `def`) with a battlefield activated ability costing
/// `{C}` and no tap, sacrifice or targeting requirements, so `{C}` mana from a restricted
/// source can be spent on it repeatedly until exhausted.
pub(in crate::derive) fn colorless_ability_spender(
    cards: &CardTable,
    def: &CardDef,
) -> Option<(&'static str, u8)> {
    let mut symbols = [0; 6];
    symbols[ManaColor::Colorless.index()] = 1;
    let colorless_one = ManaCost::new(0, symbols);
    let every_card: &CardTable = &CARDS;
    let fallback = if std::ptr::eq(cards, every_card) {
        &[][..]
    } else {
        crate::derive::partner_cards()
    };
    cards.cards().iter().chain(fallback).find_map(|card| {
        if card.name == def.name || card.faces.len() != 1 {
            return None;
        }
        let front = card.front();
        if !front
            .types
            .intersects(Types::CREATURE.union(Types::ARTIFACT))
        {
            return None;
        }
        let ix = front.abilities.iter().position(|a| {
            a.kind() == AbilityKind::Activated
                && a.zones().contains(Zone::Battlefield)
                && a.cost().mana == colorless_one
                && a.cost().parts().is_empty()
                && a.targets().is_empty()
                && a.condition().is_none()
        })?;
        Some((card.name, u8::try_from(ix).ok()?))
    })
}

/// How many {C} the card adds beside its tokens. A token that enters tapped untaps in player
/// 0's next untap step, and so does the land that made it, as Hall of Tagsin does.
fn own_colorless(def: &CardDef) -> u8 {
    let makes = |a: &Ability| {
        a.kind() == AbilityKind::Mana
            && a.cost().mana.is_zero()
            && a.produces() == ManaSet::one(ManaColor::Colorless)
    };
    let front = def.front();
    u8::from(front.types.contains(Types::LAND) && front.abilities.iter().any(makes))
}

/// How many copies of `token` player 0 expects `make_token` to create, with the creature
/// `spender` on their side.
fn created_token_count(def: &CardDef, token: &CardDef, spender: &str) -> u8 {
    let count = std::cell::Cell::new(1u8);
    for face in def.faces {
        for ability in face.abilities {
            let Behavior::Data(effect) = ability.body() else {
                continue;
            };
            effect.any(&|e| {
                if let Some((_, made, Amount::Fixed(n))) = e.created_tokens()
                    && made.name == token.name
                    && n > 0
                {
                    count.set(n);
                    return true;
                }
                false
            });
            // "For each other creature you control": the one `make_token` adds, and `spender`.
            let creature = |card: &CardDef| card.front().types.contains(Types::CREATURE);
            if needs_other_creature_count(ability, token)
                && CARDS.get(spender).is_some_and(creature)
            {
                count.set(2);
            }
        }
    }
    count.get()
}

/// For each activated ability of a token the card creates that costs a fixed amount of mana,
/// play the ability that creates the token with the lands to pay for both, then activate the
/// token's ability. Nothing else ever activates such a token, so nothing showed what its
/// ability costs, who it affects or how much it does: Food's "{2}, {T}, Sacrifice this token:
/// You gain 3 life", whose life total the snapshot shows.
pub(in crate::derive) fn token_activation_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for &token in def.tokens {
        for (index, ability) in token.front().abilities.iter().enumerate() {
            let price = ability.cost().mana;
            if ability.kind() != AbilityKind::Activated
                || !ability.zones().contains(Zone::Battlefield)
                || price.x != 0
            {
                continue;
            }
            let Some(extra) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            let label = format!("create {} and activate its ability {index}", token.name);
            let lands = |cost| maker_lands(cost, false, ManaColor::White);
            let Some(mut out) = make_token(def, token, label, &lands, 0, &extra) else {
                continue;
            };
            out.stimuli
                .push(Stimulus::Try(Action::activate(P0, token.name, index)));
            openings.push(out);
        }
    }
    // Append spare-mana, tapped-token and no-target openings after exact ones so existing
    // scenario numbers stay stable.
    append_token_activation_contrasts(def, &mut openings);
    openings
}

fn append_token_activation_contrasts(def: &'static CardDef, openings: &mut Vec<Opening>) {
    for &token in def.tokens {
        let token_face = token.front();
        let all_tap = token_face
            .abilities
            .iter()
            .filter(|a| a.kind() == AbilityKind::Activated && a.zones().contains(Zone::Battlefield))
            .all(|a| a.cost().does(CostAction::Tap));
        for (index, ability) in token_face.abilities.iter().enumerate() {
            let price = ability.cost().mana;
            if ability.kind() != AbilityKind::Activated
                || !ability.zones().contains(Zone::Battlefield)
                || price.x != 0
            {
                continue;
            }
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            // An explore over a land gives no +1/+1 counter, so a mutant that explores a
            // sacrificed token instead of its target looks the same unless a nonland is on top.
            if ability
                .data_effects()
                .any(|e| e.any(&|i| matches!(i, Effect::Explore(_))))
                && let Some(extra) = lands_for_mana_spent(price, ManaCost::NONE)
            {
                let label = format!(
                    "create {} and activate its ability {index} with a nonland on top",
                    token.name
                );
                let lands = |cost| maker_lands(cost, false, ManaColor::White);
                if let Some(mut out) = make_token(def, token, label, &lands, 0, &extra) {
                    let mut library = out.start.setup.players[P0.index()].library.to_vec();
                    library.insert(0, props::VANILLA.card);
                    out.start.setup.players[P0.index()].library = library.leak();
                    out.stimuli
                        .push(Stimulus::Try(Action::activate(P0, token.name, index)));
                    openings.push(out);
                }
            }
            if price.generic > 0
                && def.name != names::LEONIN_SCIMITAR
                && let Some(sources) = spare_sources(price)
            {
                let label = format!(
                    "create {} and spend one mana after ability {index}",
                    token.name
                );
                let lands = |cost| maker_lands(cost, false, ManaColor::White);
                if let Some(mut out) = make_token(def, token, label, &lands, 0, &sources) {
                    admit_spare(&mut out, def, &sources);
                    out.stimuli
                        .push(Stimulus::Try(Action::activate(P0, token.name, index)));
                    out.cast(def, P0, names::LEONIN_SCIMITAR);
                    out.stimuli.push(Stimulus::Quiet);
                    openings.push(out);
                }
            }
            // Tapping one of several creature tokens leaves another, which a card that gives
            // haste lets activate at once.
            let hasty_other = !token_face.types.contains(Types::ARTIFACT)
                && gives_haste(def)
                && makes_several(def, token);
            if all_tap
                && !hasty_other
                && ability.cost().does(CostAction::Tap)
                && let Some(mut extra) = lands_for_mana_spent(price, ManaCost::NONE)
            {
                // One activation taps one token, so several artifacts need Kill Switch.
                let several = token_face.types.contains(Types::ARTIFACT)
                    && def.name != names::KILL_SWITCH
                    && makes_several(def, token);
                let (tapper, price) = if several {
                    (names::KILL_SWITCH, 2)
                } else {
                    (names::ICY_MANIPULATOR, 1)
                };
                extra.push(Permanent::new(tapper));
                extra.extend(vec![Permanent::new(names::PLAINS); price]);
                let label = format!(
                    "create {}, tap it, and verify ability {index} cannot activate",
                    token.name
                );
                let lands = |cost| maker_lands(cost, false, ManaColor::White);
                if let Some(mut out) = make_token(def, token, label, &lands, 0, &extra) {
                    out.admit(def, tapper);
                    out.stimuli
                        .push(Stimulus::Try(Action::activate(P0, tapper, 0)));
                    if !several {
                        out.aim(P0, token.name);
                    }
                    out.stimuli
                        .push(Stimulus::Act(ME.can_activate(token.name, false)));
                    out.stimuli.push(Stimulus::Keep);
                    openings.push(out);
                }
            }
            append_token_no_target_opening(def, token, index, ability, openings);
        }
    }
}

/// Whether a static ability of the card gives haste.
fn gives_haste(def: &CardDef) -> bool {
    def.faces.iter().any(|face| {
        face.abilities.iter().any(|ability| {
            ability.layer().is_some_and(|layer| {
                layer.modifications.iter().any(|modification| {
                    matches!(modification, Modification::AddKeywords(keywords)
                        if keywords.contains(Keywords::HASTE))
                })
            })
        })
    })
}

/// Whether the card may make more than one `token` before player 0 can tap one: an effect that
/// makes any number but one, or a combat damage trigger of a creature with double strike.
fn makes_several(def: &CardDef, token: &CardDef) -> bool {
    def.faces.iter().any(|face| {
        face.abilities.iter().any(|ability| {
            let Behavior::Data(effect) = ability.body() else {
                return false;
            };
            let deals_twice = face.keywords.contains(Keywords::DOUBLE_STRIKE)
                && ability
                    .trigger()
                    .is_some_and(|t| matches!(t.event, TriggerEvent::DealsDamage { .. }));
            effect.any(&|e| {
                e.created_tokens().is_some_and(|(_, made, count)| {
                    made.name == token.name && (deals_twice || count != Amount::Fixed(1))
                })
            })
        })
    })
}

fn append_token_no_target_opening(
    def: &'static CardDef,
    token: &CardDef,
    index: u8,
    ability: &Ability,
    openings: &mut Vec<Opening>,
) {
    let token_face = token.front();
    let price = ability.cost().mana;
    let requires_creature_target = ability.targets().iter().any(|spec| {
        !spec.optional
            && spec.kind == TargetKind::Permanent
            && spec.filter == Filter::Types(Types::CREATURE)
    });
    if !requires_creature_target || token_face.types.contains(Types::CREATURE) {
        return;
    }
    let Some(mut extra) = lands_for_mana_spent(price, ManaCost::NONE) else {
        return;
    };
    let def_is_creature = def.front().types.contains(Types::CREATURE);
    if def_is_creature {
        extra.push(Permanent::new(names::PLAINS));
        extra.push(Permanent::new(names::PLAINS));
    }
    let label = format!(
        "create {} with no creatures and verify ability {index} cannot activate",
        token.name
    );
    let lands = |cost| maker_lands(cost, false, ManaColor::White);
    let Some(mut out) = make_token(def, token, label, &lands, 0, &extra) else {
        return;
    };
    for setup in &mut out.start.setup.players {
        setup.permanents = Vec::leak(
            setup
                .permanents
                .iter()
                .copied()
                .filter(|p| {
                    p.card == def.name
                        || !CARDS
                            .get(p.card)
                            .is_some_and(|c| c.face(p.face).types.contains(Types::CREATURE))
                })
                .collect(),
        );
    }
    if def_is_creature {
        out.cast(def, P0, names::GET_LOST);
        out.aim(P0, def.name);
    }
    out.stimuli
        .push(Stimulus::Act(ME.can_activate(token.name, false)));
    out.stimuli.push(Stimulus::Keep);
    openings.push(out);
}

fn creates_tapped(ability: &Ability, token: &CardDef) -> bool {
    let Behavior::Data(effect) = ability.body() else {
        return false;
    };
    effect.any(&|e| {
        matches!(
            e,
            Effect::CreateTokens {
                token: made,
                arrival,
                ..
            } if made.name == token.name && arrival.tapped
        )
    })
}

fn needs_other_creature_count(ability: &Ability, token: &CardDef) -> bool {
    let Behavior::Data(effect) = ability.body() else {
        return false;
    };
    effect.any(&|e| {
        matches!(
            e,
            Effect::CreateTokens {
                token: made,
                count: Amount::Count(Objects::Other(_)),
                ..
            } if made.name == token.name
        )
    })
}

fn needs_creature_died(ability: &Ability) -> bool {
    ability.condition().is_some_and(|cond| {
        cond.any(&|c| {
            matches!(
                *c,
                Condition::Compare(Amount::Tally(_, Tally::CreaturesDied, Span::ThisTurn), _, _,)
            )
        })
    })
}

fn needs_saddled(ability: &Ability) -> bool {
    ability.condition().is_some_and(|cond| {
        cond.any(&|c| matches!(*c, Condition::Is(Objects::This, Filter::Saddled)))
    })
}

/// Play the ability of `def` that creates `token`, funded by `lands` for its cost, with
/// `extra` beside them. A token in the initial setup would need the oracles to recognize its
/// definition outside that ability. `saved` is how many of the two Plains that pay for
/// removal on a creature that makes the token as it dies are left out.
fn make_token(
    def: &'static CardDef,
    token: &CardDef,
    label: String,
    lands: &dyn Fn(ManaCost) -> Option<Vec<Permanent>>,
    saved: usize,
    extra: &[Permanent],
) -> Option<Opening> {
    let with_extra = |lands: &[Permanent]| [lands, extra].concat();
    let face = def.front();
    let creates_token = |a: &Ability| {
        let Behavior::Data(effect) = a.body() else {
            return false;
        };
        effect.any(&|e| matches!(e.created_tokens(), Some((_, made, _)) if made.name == token.name))
    };
    let Some((index, maker)) = face
        .abilities
        .iter()
        .enumerate()
        .find(|(_, a)| creates_token(a))
    else {
        // Also support Adventure or back-face spells that create the token when cast from hand.
        let back = def.faces.get(1)?;
        let maker = back
            .abilities
            .iter()
            .find(|a| a.kind() == AbilityKind::Spell && creates_token(a))?;
        let mut out = Opening::new(def, Place::Hand, label);
        out.fund(def, &with_extra(&lands(back.cost)?));
        out.stimuli
            .push(Stimulus::Try(Action::cast_face(P0, def.name, FaceIx::BACK)));
        if creates_tapped(maker, token) {
            out.stimuli
                .push(Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain));
        }
        return Some(out);
    };
    let tapped = creates_tapped(maker, token);
    let battlefield = Place::Battlefield(FaceIx::FRONT);
    let mut out = match (maker.kind(), maker.trigger().map(|t| (t.event, t.subject))) {
        (AbilityKind::Spell, _)
        | (_, Some((TriggerEvent::Enters, Subject::This | Subject::ThisOr(_)))) => {
            let mut out = Opening::new(def, Place::Hand, label);
            let mut resources = with_extra(&lands(face.cost)?);
            if needs_other_creature_count(maker, token) {
                resources.push(Permanent::new(props::VANILLA.card));
            }
            out.fund(def, &resources);
            out.cast(def, P0, def.name);
            if maker.targets().iter().any(|t| t.kind == TargetKind::Player) {
                out.stimuli.push(Stimulus::Aim(Action::answer(
                    P0,
                    DecisionKind::Target,
                    Pick::Player { player: P1 },
                )));
            }
            out
        }
        (
            _,
            Some((TriggerEvent::Dies | TriggerEvent::Leaves, Subject::This | Subject::ThisOr(_))),
        ) => {
            let mut out = Opening::new(def, battlefield, label);
            let plains = [Permanent::new(names::PLAINS); 2];
            out.fund(def, &with_extra(&plains[saved..]));
            out.cast(def, P0, names::GET_LOST);
            out.aim(P0, def.name);
            out
        }
        (AbilityKind::Activated, _) => {
            make_activated_token(def, maker, index, label, lands, saved, extra)?
        }
        (_, Some((TriggerEvent::Attacks | TriggerEvent::DealsDamage { .. }, subject))) => {
            make_combat_token(def, maker, subject, label, lands, extra)?
        }
        _ => return None,
    };
    if tapped {
        out.stimuli
            .push(Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain));
    }
    Some(out)
}

fn make_activated_token(
    def: &'static CardDef,
    maker: &Ability,
    index: usize,
    label: String,
    lands: &dyn Fn(ManaCost) -> Option<Vec<Permanent>>,
    saved: usize,
    extra: &[Permanent],
) -> Option<Opening> {
    let place = if maker.zones().contains(Zone::Battlefield) {
        Place::Battlefield(FaceIx::FRONT)
    } else if maker.zones().contains(Zone::Graveyard) {
        Place::Graveyard
    } else if maker.zones().contains(Zone::Hand) {
        Place::Hand
    } else if maker.zones().contains(Zone::Exile) {
        Place::Exile
    } else {
        return None;
    };
    let mut out = Opening::new(def, place, label);
    let mut funding = [lands(maker.cost().mana)?, extra.to_vec()].concat();
    let dies_first = needs_creature_died(maker);
    if dies_first {
        let plains = [Permanent::new(names::PLAINS); 2];
        funding.extend_from_slice(&plains[saved..]);
    }
    out.fund(def, &funding);
    if dies_first {
        out.cast(def, P0, names::GET_LOST);
        out.aim(P0, props::FLIER.card);
    }
    out.stimuli.push(Stimulus::Try(Action::activate(
        P0,
        def.name,
        u8::try_from(index).ok()?,
    )));
    Some(out)
}

fn make_combat_token(
    def: &'static CardDef,
    maker: &Ability,
    subject: Subject,
    label: String,
    lands: &dyn Fn(ManaCost) -> Option<Vec<Permanent>>,
    extra: &[Permanent],
) -> Option<Opening> {
    let face = def.front();
    let mut out = Opening::new(def, Place::Battlefield(FaceIx::FRONT), label);
    if matches!(subject, Subject::AttachedTo) {
        let (equip, ability) = face
            .abilities
            .iter()
            .enumerate()
            .find(|(_, a)| a.equips_a_creature())?;
        let funding = [lands(ability.cost().mana)?, extra.to_vec()].concat();
        out.fund(def, &funding);
        out.permanent(P0, props::VANILLA.card);
        out.stimuli.push(Stimulus::Try(Action::activate(
            P0,
            def.name,
            u8::try_from(equip).ok()?,
        )));
    } else if needs_saddled(maker) {
        let (saddle_ix, saddle) = face.abilities.iter().enumerate().find(|(_, a)| {
            a.kind() == AbilityKind::Activated
                && matches!(a.cost().measure(), Some(Measure::TotalPower(_)))
        })?;
        let Some(Measure::TotalPower(power)) = saddle.cost().measure() else {
            return None;
        };
        let mut funding = extra.to_vec();
        funding.push(
            Permanent::new(props::COLORLESS_CREATURE.card).counters(CounterKind::PlusOne, power),
        );
        out.fund(def, &funding);
        out.stimuli.push(Stimulus::Try(Action::activate(
            P0,
            def.name,
            u8::try_from(saddle_ix).ok()?,
        )));
    } else {
        out.fund(def, extra);
    }
    out.stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
    Some(out)
}

/// Play the ability of `def` that creates `token`, funded by lands for its cost, with `extra`
/// beside them ([`make_token`]).
pub(in crate::derive) fn make_token_beside(
    def: &'static CardDef,
    token: &CardDef,
    label: String,
    extra: &[Permanent],
) -> Option<Opening> {
    let lands = |cost| maker_lands(cost, false, ManaColor::White);
    make_token(def, token, label, &lands, 0, extra)
}

/// Double only as many lands as the first payment needs. Any surplus
/// generic payment must be in a different color from the token's spell.
fn maker_lands(mut cost: ManaCost, double: bool, color: ManaColor) -> Option<Vec<Permanent>> {
    if double {
        for count in &mut cost.symbols {
            cost.generic = cost.generic.saturating_sub(*count % 2);
            *count = count.div_ceil(2);
        }
        cost.generic = cost.generic.div_ceil(2);
        let other = if color == ManaColor::Blue {
            ManaColor::White
        } else {
            ManaColor::Blue
        };
        cost.symbols[other.index()] = cost.symbols[other.index()].checked_add(cost.generic)?;
        cost.generic = 0;
    }
    lands_for_mana_spent(cost, ManaCost::NONE)
}
