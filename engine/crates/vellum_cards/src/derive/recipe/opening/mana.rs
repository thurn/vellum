//! Opening positions for mana abilities, mana production replacements and mana-spent
//! conditions.

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, Condition, Cost, CostAction, Effect, FaceIx, Filter,
    Kinds, ManaColor, ManaCost, ManaRestriction, ManaSet, Subject, Term, TriggerEvent, Types,
};
use vellum_engine::{CardTable, TurnStep, Zone};
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::ME;

use super::super::ability_costs::{admit_spare, spare_sources};
use super::{Opening, matches};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{CARDS, names, props};

/// For each kind of mana a free mana ability of the card makes, a card whose mana cost is one
/// symbol of that kind, cast with the card as player 0's only mana source and left on the
/// stack. The ability pays for it only if it makes that kind, so a product with that kind
/// swapped for another leaves the spell uncast: the scenario fails. Spending is how the
/// oracles see a choice of kinds ("Add {R} or {G}", "one mana of any color"), since a scenario
/// action names an ability, not the kind its controller chooses. The label names the mana
/// color rather than the chosen witness spell so adding another eligible card to the pool does
/// not rename the generated scenario or its recording.
pub(in crate::derive) fn spent_kind_openings(
    cards: &CardTable,
    def: &'static CardDef,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(face) = place else {
            continue;
        };
        let mut kinds = 0u8;
        for ability in def.face(face).abilities {
            if ability.kind() == AbilityKind::Mana
                && ability.cost().mana.is_zero()
                && let [
                    Term {
                        kinds: Kinds::Fixed(colors),
                        ..
                    },
                ] = ability.product()
            {
                kinds |= colors;
            }
        }
        for color in ManaColor::ALL {
            if kinds & ManaSet::one(color).colors == 0 {
                continue;
            }
            let Some(spell) = spell_for(cards, def, color, 0) else {
                continue;
            };
            let mut opening = Opening::new(def, place, format!("spend {color:?} mana"));
            opening.fund(def, &[]);
            opening.cast(def, P0, spell);
            // Whether it could be cast is the question; what it does would only add questions.
            opening.stimuli.push(Stimulus::Hold);
            openings.push(opening);
        }
        // Append openings for multi-term and spend-restricted free mana abilities so
        // existing scenario numbers stay stable.
        let mut multi_kinds = 0u8;
        for ability in def.face(face).abilities {
            if ability.kind() != AbilityKind::Mana || !ability.cost().mana.is_zero() {
                continue;
            }
            let terms = ability.product();
            if terms.len() > 1 {
                for term in terms {
                    if let Kinds::Fixed(colors) = term.kinds {
                        multi_kinds |= colors;
                    }
                }
            }
            if let Some(restriction) = ability.spend() {
                let mut restricted_kinds = 0u8;
                for term in terms {
                    if let Kinds::Fixed(colors) = term.kinds {
                        restricted_kinds |= colors;
                    }
                }
                for color in ManaColor::ALL {
                    if restricted_kinds & ManaSet::one(color).colors == 0 {
                        continue;
                    }
                    let Some(spell) =
                        spell_for_restriction(cards, def, color, 0, Some(restriction))
                    else {
                        continue;
                    };
                    if spell_for(cards, def, color, 0) == Some(spell) {
                        continue;
                    }
                    let mut opening =
                        Opening::new(def, place, format!("spend restricted {color:?} mana"));
                    opening.fund(def, &[]);
                    opening.cast(def, P0, spell);
                    opening.stimuli.push(Stimulus::Hold);
                    openings.push(opening);
                }
            }
        }
        for color in ManaColor::ALL {
            let bit = ManaSet::one(color).colors;
            if multi_kinds & bit == 0 || kinds & bit != 0 {
                continue;
            }
            let Some(spell) = spell_for(cards, def, color, 0) else {
                continue;
            };
            let mut opening = Opening::new(def, place, format!("spend {color:?} mana"));
            opening.fund(def, &[]);
            opening.cast(def, P0, spell);
            opening.stimuli.push(Stimulus::Hold);
            openings.push(opening);
        }
    }
    openings
}

/// A card in `cards`, other than `def`, costing `generic` plus one symbol of `color`. A
/// creature with the fewest abilities, else any card with the fewest, the first in the table
/// among equals. When `cards` overrides [`CARDS`], the overriding cards are checked ahead of
/// [`CARDS`] so a test can supply an alternate witness without losing the rest of the pool.
fn spell_for(
    cards: &CardTable,
    def: &CardDef,
    color: ManaColor,
    generic: u8,
) -> Option<&'static str> {
    spell_for_restriction(cards, def, color, generic, None)
}

fn spell_for_restriction(
    cards: &CardTable,
    def: &CardDef,
    color: ManaColor,
    generic: u8,
    restriction: Option<&ManaRestriction>,
) -> Option<&'static str> {
    let mut symbols = [0; 6];
    symbols[color.index()] = 1;
    let cost = ManaCost::new(generic, symbols);
    let fallback = if std::ptr::eq(cards, &raw const CARDS) {
        &[][..]
    } else {
        CARDS.cards()
    };
    cards
        .cards()
        .iter()
        .chain(fallback)
        .filter(|card| {
            card.name != def.name
                && card.faces.len() == 1
                && card.front().cost == cost
                && restriction.is_none_or(|r| matches(r.cast, card, P0, Zone::Hand))
        })
        .min_by_key(|card| {
            let front = card.front();
            (
                !front.types.contains(Types::CREATURE),
                front.abilities.len(),
            )
        })
        .map(|card| card.name)
}

/// Try a priced mana ability with several outputs directly. A spell's payment
/// may use a free ability of the same source and never reach the priced one.
pub(in crate::derive) fn priced_mana_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(face) = place else {
            continue;
        };
        for (index, ability) in def.face(face).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Mana
                || ability.cost().mana.is_zero()
                || !matches!(
                    ability.product(),
                    [Term { kinds: Kinds::Fixed(colors), .. }] if colors.count_ones() > 1
                )
            {
                continue;
            }
            let mut opening = Opening::new(def, place, format!("tap ability {index} for mana"));
            let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, def.name, index)));
            openings.push(opening);
        }
    }
    openings
}

pub(super) fn threshold_replacement(
    def: &'static CardDef,
    place: Place,
    filter: Filter,
    minimum: u8,
) -> Option<Opening> {
    let (land, ability) = CARDS.cards().iter().copied().find_map(|land| {
        if land.name == def.name
            || !land.front().types.contains(Types::LAND)
            || !matches(filter, land, P0, Zone::Battlefield)
        {
            return None;
        }
        land.front()
            .abilities
            .iter()
            .enumerate()
            .find(|(_, ability)| {
                ability.kind() == AbilityKind::Mana
                    && ability.cost() == &Cost::TAP
                    && ability.produces().amount >= minimum
                    && ability.produces().colors.is_power_of_two()
            })
            .map(|(index, _)| (land.name, index))
    })?;
    let mut out = Opening::new(
        def,
        place,
        "tap a land that makes enough mana to be replaced",
    );
    out.permanent(P0, land);
    out.admit(def, land);
    out.stimuli.push(Stimulus::Try(Action::activate(
        P0,
        land,
        u8::try_from(ability).ok()?,
    )));
    Some(out)
}

/// Cast with only the lands needed for a mana-spent condition. Extra lands would let an oracle
/// choose a different payment, even when Vellum can replay its own choice.
pub(in crate::derive) fn spent_mana_openings(def: &'static CardDef) -> Vec<Opening> {
    let face = def.front();
    let mut costs = Vec::new();
    face.abilities
        .iter()
        .filter_map(|ability| match ability.condition() {
            Some(&Condition::SpentMana(cost)) if !costs.contains(&cost) => {
                costs.push(cost);
                Some(cost)
            }
            _ => None,
        })
        .filter_map(|cost| {
            let lands = lands_for_mana_spent(face.cost, cost)?;
            let mut opening = Opening::new(def, Place::Hand, format!("cast spending {cost:?}"));
            opening.start.setup.players[P0.index()].permanents = Vec::leak(lands);
            opening.stimuli.push(Stimulus::Try(ME.casts(def.name)));
            Some(opening)
        })
        .collect()
}

pub(in crate::derive::recipe) fn lands_for_mana_spent(
    price: ManaCost,
    required: ManaCost,
) -> Option<Vec<Permanent>> {
    if required.hybrid.has_pairs() || required.total(0) > price.total(0) {
        return None;
    }
    let mut paid = price.symbols.map(usize::from);
    let minimum = required.symbols.map(usize::from);
    for (colors, count) in price.hybrid.pairs() {
        for _ in 0..count {
            let color = (0..paid.len())
                .filter(|&color| colors & (1 << color) != 0)
                .max_by_key(|&color| minimum[color].saturating_sub(paid[color]))?;
            paid[color] += 1;
        }
    }
    // Any remaining required color can pay part of the generic cost.
    let missing: usize = paid
        .iter()
        .zip(minimum)
        .map(|(&paid, minimum)| minimum.saturating_sub(paid))
        .sum();
    let spare = usize::from(price.generic).checked_sub(missing)?;
    for (paid, minimum) in paid.iter_mut().zip(minimum) {
        *paid = (*paid).max(minimum);
    }
    paid[ManaColor::White.index()] += spare;
    let names = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::STRIP_MINE,
    ];
    Some(
        names
            .into_iter()
            .zip(paid)
            .flat_map(|(land, count)| std::iter::repeat_n(Permanent::new(land), count))
            .collect(),
    )
}

/// A payment makes the chosen kind observable even when activation at priority
/// cannot name that kind. The basic lands that usually fund a scenario must not
/// be able to pay for the spell instead.
pub(in crate::derive) fn product_openings(
    cards: &CardTable,
    def: &'static CardDef,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        let face = def.face(f);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Mana {
                continue;
            }
            let price = ability.cost().mana;
            let sacrificed = taps_and_sacrifices(ability);
            if price.is_zero() && !sacrificed {
                continue;
            }
            let others = if sacrificed { face.abilities } else { &[] };
            let Some((color, generic)) = payment(ability, others) else {
                continue;
            };
            let Some(lands) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            let mut out = Opening::new(def, place, format!("spend the mana from ability {index}"));
            out.fund(def, &lands);
            if sacrificed {
                reflect(&mut out, def);
            } else {
                // Select the priced ability before the payer can use a free one.
                let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
                out.stimuli
                    .push(Stimulus::Try(Action::activate(P0, face.name, index)));
            }
            spend(cards, def, out, color, generic, &mut openings);
        }
        for grant in face.grants {
            let Some((color, _)) = payment(grant, &[]) else {
                continue;
            };
            let mut out = Opening::new(def, place, format!("spend granted {color:?} mana"));
            // A grant to creatures, artifacts or lands needs a recipient. The
            // basic land can make the required color only through the grant.
            let land = if color == ManaColor::Blue {
                names::PLAINS
            } else {
                names::ISLAND
            };
            out.fund(
                def,
                &[
                    Permanent::new(props::VANILLA.card),
                    Permanent::new(props::ARTIFACT.card),
                    Permanent::new(land),
                ],
            );
            if face.abilities.iter().any(|a| a.kind() == AbilityKind::Mana) {
                // Keep the grantor from paying with its own mana ability.
                let mine = &mut out.start.setup.players[P0.index()];
                let mut board = mine.permanents.to_vec();
                for source in board.iter_mut().filter(|p| p.card == def.name) {
                    source.tapped = true;
                }
                mine.permanents = Vec::leak(board);
            }
            spend(cards, def, out, color, 0, &mut openings);
        }
    }
    for &token in def.tokens {
        for ability in token.front().abilities {
            if let Some((color, _)) = payment(ability, &[])
                && let Some(out) = token_opening(def, token, taps_and_sacrifices(ability), color)
            {
                spend(cards, def, out, color, 0, &mut openings);
            }
        }
    }
    // Append openings for multi-term and spend-restricted priced/sacrificed mana abilities
    // so existing scenario numbers stay stable.
    append_extra_product_openings(cards, def, &mut openings);
    openings
}

fn append_extra_product_openings(
    cards: &CardTable,
    def: &'static CardDef,
    openings: &mut Vec<Opening>,
) {
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        let face = def.face(f);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Mana {
                continue;
            }
            let price = ability.cost().mana;
            let sacrificed = taps_and_sacrifices(ability);
            if price.is_zero() && !sacrificed {
                continue;
            }
            let Some(lands) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            let (label, color, generic, restriction) = if ability.produces() == ManaSet::NONE {
                let mut fixed_colors = 0u8;
                for term in ability.product() {
                    if let Kinds::Fixed(colors) = term.kinds {
                        fixed_colors |= colors;
                    }
                }
                let Some(color) = ManaColor::ALL
                    .into_iter()
                    .find(|&c| fixed_colors & ManaSet::one(c).colors != 0)
                else {
                    continue;
                };
                (
                    format!("spend the multi-term mana from ability {index}"),
                    color,
                    0,
                    ability.spend(),
                )
            } else if let Some(restriction) = ability.spend()
                && let others = if sacrificed { face.abilities } else { &[] }
                && let Some((color, generic)) = payment(ability, others)
                && spell_for_restriction(cards, def, color, generic, Some(restriction))
                    != spell_for(cards, def, color, generic)
            {
                (
                    format!("spend the restricted mana from ability {index}"),
                    color,
                    generic,
                    Some(restriction),
                )
            } else {
                continue;
            };
            let mut out = Opening::new(def, place, label);
            out.fund(def, &lands);
            if sacrificed {
                reflect(&mut out, def);
            } else {
                let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
                out.stimuli
                    .push(Stimulus::Try(Action::activate(P0, face.name, index)));
            }
            spend_with(cards, def, out, color, generic, restriction, openings);
        }
    }
}

/// When doubling mana from a source that sacrifices itself, ask for a color
/// its other abilities cannot make. If the colors coincide, require one more
/// mana than those abilities make even after doubling.
fn payment(ability: &Ability, others: &[Ability]) -> Option<(ManaColor, u8)> {
    if ability.kind() != AbilityKind::Mana {
        return None;
    }
    ManaColor::ALL
        .into_iter()
        .filter(|&color| ability.produces().includes(color))
        .map(|color| {
            let other = others
                .iter()
                .filter(|a| {
                    a.kind() == AbilityKind::Mana
                        && !a.cost().does(CostAction::Sacrifice)
                        && a.produces().includes(color)
                })
                .map(|a| 2 * a.produces().amount)
                .max()
                .unwrap_or(0);
            (color, other)
        })
        .min_by_key(|&(_, amount)| amount)
}

/// Play the ability that creates the token, then spend the mana it makes.
fn token_opening(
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
    // Append spare-mana and tapped-token openings after exact ones so existing scenario
    // numbers stay stable.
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
            if all_tap
                && ability.cost().does(CostAction::Tap)
                && let Some(mut extra) = lands_for_mana_spent(price, ManaCost::NONE)
            {
                extra.push(Permanent::new(names::ICY_MANIPULATOR));
                extra.push(Permanent::new(names::PLAINS));
                let label = format!(
                    "create {}, tap it, and verify ability {index} cannot activate",
                    token.name
                );
                let lands = |cost| maker_lands(cost, false, ManaColor::White);
                if let Some(mut out) = make_token(def, token, label, &lands, 0, &extra) {
                    out.admit(def, names::ICY_MANIPULATOR);
                    out.stimuli.push(Stimulus::Try(Action::activate(
                        P0,
                        names::ICY_MANIPULATOR,
                        0,
                    )));
                    out.aim(P0, token.name);
                    out.stimuli
                        .push(Stimulus::Act(ME.can_activate(token.name, false)));
                    out.stimuli.push(Stimulus::Keep);
                    openings.push(out);
                }
            }
        }
    }
    openings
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
        effect.any(
            &|e| matches!(e, Effect::CreateTokens { token: made, .. } if made.name == token.name),
        )
    };
    let Some((index, maker)) = face
        .abilities
        .iter()
        .enumerate()
        .find(|(_, a)| creates_token(a))
    else {
        // Also support Adventure or back-face spells that create the token when cast from hand.
        let back = def.faces.get(1)?;
        let has_spell = back
            .abilities
            .iter()
            .any(|a| a.kind() == AbilityKind::Spell && creates_token(a));
        if !has_spell {
            return None;
        }
        let mut out = Opening::new(def, Place::Hand, label);
        out.fund(def, &with_extra(&lands(back.cost)?));
        out.stimuli
            .push(Stimulus::Try(Action::cast_face(P0, def.name, FaceIx::BACK)));
        return Some(out);
    };
    let battlefield = Place::Battlefield(FaceIx::FRONT);
    let out = match (maker.kind(), maker.trigger().map(|t| (t.event, t.subject))) {
        (AbilityKind::Spell, _) | (_, Some((TriggerEvent::Enters, Subject::This))) => {
            let mut out = Opening::new(def, Place::Hand, label);
            out.fund(def, &with_extra(&lands(face.cost)?));
            out.cast(def, P0, def.name);
            out
        }
        (_, Some((TriggerEvent::Dies | TriggerEvent::Leaves, Subject::This))) => {
            let mut out = Opening::new(def, battlefield, label);
            let plains = [Permanent::new(names::PLAINS); 2];
            out.fund(def, &with_extra(&plains[saved..]));
            out.cast(def, P0, names::GET_LOST);
            out.aim(P0, def.name);
            out
        }
        (AbilityKind::Activated, _) => {
            let mut out = Opening::new(def, battlefield, label);
            out.fund(def, &with_extra(&lands(maker.cost().mana)?));
            out.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                def.name,
                u8::try_from(index).ok()?,
            )));
            out
        }
        (_, Some((TriggerEvent::Attacks | TriggerEvent::DealsDamage { .. }, subject))) => {
            let mut out = Opening::new(def, battlefield, label);
            if matches!(subject, Subject::AttachedTo) {
                let (equip, ability) = face
                    .abilities
                    .iter()
                    .enumerate()
                    .find(|(_, a)| a.is_equip())?;
                out.fund(def, &with_extra(&lands(ability.cost().mana)?));
                out.permanent(P0, props::VANILLA.card);
                out.stimuli.push(Stimulus::Try(Action::activate(
                    P0,
                    def.name,
                    u8::try_from(equip).ok()?,
                )));
            } else {
                out.fund(def, extra);
            }
            out.stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
            out
        }
        _ => return None,
    };
    Some(out)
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

fn taps_and_sacrifices(ability: &Ability) -> bool {
    ability.cost().does(CostAction::Tap) && ability.cost().does(CostAction::Sacrifice)
}

/// A sacrificed source is gone in the snapshot. Doubling only mana made by
/// tapping makes the omitted tap visible as one less mana left after payment.
fn reflect(out: &mut Opening, def: &CardDef) {
    out.permanent(P0, names::MANA_REFLECTION);
    out.admit(def, names::MANA_REFLECTION);
}

fn spend(
    cards: &CardTable,
    def: &CardDef,
    out: Opening,
    color: ManaColor,
    generic: u8,
    openings: &mut Vec<Opening>,
) {
    spend_with(cards, def, out, color, generic, None, openings);
}

fn spend_with(
    cards: &CardTable,
    def: &CardDef,
    mut out: Opening,
    color: ManaColor,
    generic: u8,
    restriction: Option<&ManaRestriction>,
    openings: &mut Vec<Opening>,
) {
    if let Some(spell) = spell_for_restriction(cards, def, color, generic, restriction) {
        out.cast(def, P0, spell);
        out.stimuli.push(Stimulus::Hold);
        openings.push(out);
    }
}

impl Opening {
    /// Replace the usual lands with just the resources for this payment.
    /// Keep the source's face, counters and tapped state, and any non-mana permanents.
    pub(in crate::derive::recipe) fn fund(&mut self, def: &CardDef, resources: &[Permanent]) {
        let mine = &mut self.start.setup.players[P0.index()];
        let keep = |p: &Permanent| {
            p.card == def.name
                || CARDS.get(p.card).is_some_and(|card| {
                    let face = card.face(p.face);
                    !face.types.contains(Types::LAND)
                        && !face.abilities.iter().any(|a| a.kind() == AbilityKind::Mana)
                })
        };
        mine.permanents = Vec::leak(
            mine.permanents
                .iter()
                .copied()
                .filter(keep)
                .chain(resources.iter().copied())
                .collect(),
        );
        // The original setup may have named a cost partner we just removed.
        if !self.start.interaction.is_empty() {
            self.start.interaction = Vec::leak(
                self.start
                    .interaction
                    .iter()
                    .copied()
                    .filter(|name| mine.permanents.iter().any(|p| p.card == *name))
                    .collect(),
            );
        }
    }
}
