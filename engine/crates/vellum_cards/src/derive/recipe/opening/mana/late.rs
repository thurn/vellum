//! Payments that isolate one mana source after the original numbered scenarios.

use vellum_card::definition::Shape;
use vellum_card::words::Words;
use vellum_card::{
    Ability, ActionSet, AlsoPays, Amount, CardDef, CostPart, FaceIx, Kinds, ManaColor, ManaCost,
    ManaRestriction, ManaSet, Objects, Players, Term, Types, Zone,
};
use vellum_card::{
    AbilityKind, Behavior, Comparison, Condition, Effect, Filter, Modification, Subtype,
};
use vellum_engine::{CardTable, TurnStep};
use vellum_scenario::{Action, Assertion, P0, Permanent};

use super::{Opening, battlefield_mana, lands_for_mana_spent, spend, spent_kinds_at};
use crate::derive::play::Stimulus;
use crate::derive::position::partners::counted_permanent;
use crate::derive::position::{Place, TURN};
use crate::{names, props};

pub(in crate::derive) fn late_mana_openings(
    cards: &CardTable,
    def: &'static CardDef,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    // Where both faces are lands, start with the back face already up and no other source for the
    // spell.
    if def.shape == Shape::Modal
        && def.front().types.contains(Types::LAND)
        && def.face(FaceIx::BACK).types.contains(Types::LAND)
    {
        openings.extend(spent_kinds_at(
            cards,
            def,
            [Place::Battlefield(FaceIx::BACK)],
        ));
    }
    for (index, grant) in def.front().grants.iter().enumerate() {
        if let Some((color, _)) = super::payment(grant, &[])
            && let Some(out) = grant_opening(def, index, color)
        {
            spend(cards, def, out, color, 0, &mut openings);
        }
    }
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        for (i, ability) in def.face(f).abilities.iter().enumerate() {
            if !battlefield_mana(ability) {
                continue;
            }
            if let [
                Term {
                    amount: Amount::Count(objects),
                    kinds: Kinds::Fixed(colors),
                    ..
                },
            ] = ability.product()
            {
                // Generic activation costs use Plains. Ask for another color
                // so that those lands cannot pay for the spell on their own.
                let color = ManaColor::ALL
                    .into_iter()
                    .filter(|&c| colors & ManaSet::one(c).colors != 0)
                    .min_by_key(|&c| !ability.cost().mana.is_zero() && c == ManaColor::White);
                let Some(color) = color else { continue };
                for count in [1, 2] {
                    let label = format!("spend mana from ability {i} with {count} other cards");
                    let mut out = Opening::new(def, place, label);
                    if !counted(&mut out, def, ability, objects, count) {
                        continue;
                    }
                    if color == ManaColor::Colorless {
                        // There may be no spell costing just {C}. Show the pool directly.
                        let ix = u8::try_from(i).expect("a face has fewer than 256 abilities");
                        out.stimuli
                            .push(Stimulus::Try(Action::activate(P0, def.face_name(f), ix)));
                        openings.push(out);
                    } else {
                        spend(cards, def, out, color, 0, &mut openings);
                    }
                }
            } else if let Some(Condition::Compare(
                Amount::Count(objects),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )) = ability.condition()
                && let Some((color, _)) = super::payment(ability, &[])
            {
                let mut out = Opening::new(
                    def,
                    place,
                    format!("meet the count for ability {i} and spend {color:?} mana"),
                );
                if counted(&mut out, def, ability, objects, 1) {
                    spend(cards, def, out, color, 0, &mut openings);
                }
            }
        }
    }
    tapped_openings(cards, def, false, &mut openings);
    openings
}

/// [`tapped_openings`] for the mana abilities that also sacrifice their source, as "{1}, {T},
/// Sacrifice this artifact: Add one mana of any color" does. They come after every other mana
/// opening, so no scenario's number changes.
pub(in crate::derive) fn tapped_sacrifice_openings(
    cards: &CardTable,
    def: &'static CardDef,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    tapped_openings(cards, def, true, &mut openings);
    openings
}

/// For each mana ability that costs mana and {T}, as "{1}, {T}: Add {W}{U}." does, a position with
/// its source tapped and the lands that pay its price, where the spell its mana would pay for
/// can't be cast. Without the {T} the ability could still be activated. With `sacrifices`, for
/// each whose cost is the sacrifice of its source as well.
fn tapped_openings(
    cards: &CardTable,
    def: &'static CardDef,
    sacrifices: bool,
    openings: &mut Vec<Opening>,
) {
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        for (i, ability) in def.face(f).abilities.iter().enumerate() {
            let price = ability.cost().mana;
            if !battlefield_mana(ability)
                || price.is_zero()
                || price.x != 0
                || ability.spend().is_some()
                || !match ability.cost().parts() {
                    [CostPart::TAP] => !sacrifices,
                    [CostPart::TAP, CostPart::SACRIFICE] | [CostPart::SACRIFICE, CostPart::TAP] => {
                        sacrifices
                    }
                    _ => false,
                }
            {
                continue;
            }
            let label = format!("cannot spend the mana of ability {i} while tapped");
            let mut out = Opening::new(def, place, label);
            out.start = out.start.at(TURN, P0, TurnStep::PrecombatMain);
            let Some(lands) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            let mut kinds = 0u8;
            let mut placed = false;
            for term in ability.product() {
                if let Kinds::Fixed(colors) = term.kinds {
                    kinds |= colors;
                }
                if let Amount::Count(objects) = term.amount {
                    placed = counted(&mut out, def, ability, objects, 1);
                }
            }
            if !placed {
                out.fund(def, &lands);
            }
            // The lands alone must not pay for the spell.
            let color = ManaColor::ALL.into_iter().find(|&color| {
                let kind = ManaSet::one(color).colors;
                kinds & kind != 0 && lands.iter().all(|land| land_kind(land.card) != color)
            });
            let Some(spell) = color.and_then(|color| super::spell_for(cards, def, color, 0)) else {
                continue;
            };
            let mine = &mut out.start.setup.players[P0.index()];
            mine.hand = Vec::leak([mine.hand, &[spell]].concat());
            let mut board = mine.permanents.to_vec();
            for source in board.iter_mut().filter(|p| p.card == def.name) {
                source.tapped = true;
            }
            mine.permanents = Vec::leak(board);
            out.admit(def, spell);
            out.stimuli = vec![
                Stimulus::Act(Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: spell,
                    available: false,
                })),
                Stimulus::Keep,
            ];
            openings.push(out);
        }
    }
}

/// The kind of mana a land that [`lands_for_mana_spent`] uses makes.
fn land_kind(land: &str) -> ManaColor {
    let basics = [
        (names::PLAINS, ManaColor::White),
        (names::ISLAND, ManaColor::Blue),
        (names::SWAMP, ManaColor::Black),
        (names::MOUNTAIN, ManaColor::Red),
        (names::FOREST, ManaColor::Green),
    ];
    (basics.into_iter())
        .find_map(|(name, color)| (name == land).then_some(color))
        .unwrap_or(ManaColor::Colorless)
}

/// Only the source can pay the spell. The other cards change the count even
/// when tapped. The final pool shows any mana left after paying one symbol.
fn counted(
    out: &mut Opening,
    def: &'static CardDef,
    ability: &Ability,
    objects: &Objects,
    count: u8,
) -> bool {
    let Some(mut funding) = lands_for_mana_spent(ability.cost().mana, ManaCost::NONE) else {
        return false;
    };
    let objects = match objects {
        Objects::Other(inner) => *inner,
        other => other,
    };
    match *objects {
        Objects::All {
            zone: Zone::Battlefield,
            filter,
        } => {
            if let Some(partner) = counted_permanent(def, filter) {
                funding.extend(std::iter::repeat_n(partner, usize::from(count)));
                out.admit(def, partner.card);
            } else if let Filter::All(parts) = filter
                && parts.contains(&Filter::Named(def.name))
                && let Some(types) = parts.iter().find(|f| matches!(f, Filter::Types(_)))
                && let Some(other) = counted_permanent(def, *types)
            {
                // Keep one differently named permanent to expose an omitted name
                // check. Vary the count with tapped copies so only the original
                // can pay the tap cost.
                funding.push(other);
                out.admit(def, other.card);
                funding.extend((1..count).map(|_| Permanent::new(def.name).tapped()));
            } else {
                return false;
            }
        }
        Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter,
        } => {
            if out.graveyard_cards(def, filter, count).is_none() {
                return false;
            }
        }
        _ => return false,
    }
    out.fund(def, &funding);
    true
}

/// Pay the cost of granting the ability first, leaving just its recipient
/// untapped. A land must not be able to pay the spell with its printed mana.
fn grant_opening(def: &'static CardDef, index: usize, color: ManaColor) -> Option<Opening> {
    let face = def.front();
    let grants = |mods: &[Modification]| {
        mods.iter()
            .any(|m| matches!(m, Modification::Grant(ix) if ix.index() == index))
    };
    let (affected, cast) = face.abilities.iter().find_map(|a| {
        if let Some(layer) = a.layer()
            && grants(layer.modifications)
        {
            return Some((layer.affected, false));
        }
        if a.kind() == AbilityKind::Spell
            && let Behavior::Data(Effect::Modify {
                objects,
                modifications,
                ..
            }) = a.body()
            && grants(modifications)
        {
            return Some((*objects, true));
        }
        None
    })?;
    let label = format!("spend {color:?} mana from the recipient of grant {index}");
    let host = props::VANILLA.card;
    let mut out = match affected {
        Objects::AttachedTo if face.subtypes.read(&Words::NONE).contains(Subtype::Aura) => {
            let mut out = Opening::new(def, Place::Hand, label);
            out.fund(def, &lands_for_mana_spent(face.cost, ManaCost::NONE)?);
            out.cast(def, P0, def.name);
            out
        }
        Objects::AttachedTo => {
            let (i, equip) = face
                .abilities
                .iter()
                .enumerate()
                .find(|(_, a)| a.equips_a_creature())?;
            let mut out = Opening::new(def, Place::Battlefield(FaceIx::FRONT), label);
            out.fund(
                def,
                &lands_for_mana_spent(equip.cost().mana, ManaCost::NONE)?,
            );
            out.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                def.name,
                u8::try_from(i).ok()?,
            )));
            out
        }
        Objects::All {
            zone: Zone::Battlefield,
            filter,
        } => {
            let land = if color == ManaColor::Blue {
                names::PLAINS
            } else {
                names::ISLAND
            };
            let recipient = [land, host, props::ARTIFACT.card]
                .into_iter()
                .find(|name| {
                    crate::CARDS
                        .get(name)
                        .is_some_and(|card| super::matches(filter, card, P0, Zone::Battlefield))
                })?;
            let mut out = if cast {
                let mut out = Opening::new(def, Place::Hand, label);
                out.fund(def, &lands_for_mana_spent(face.cost, ManaCost::NONE)?);
                out.cast(def, P0, def.name);
                out
            } else {
                let mut out = Opening::new(def, Place::Battlefield(FaceIx::FRONT), label);
                out.start.setup.players[P0.index()].permanents =
                    Vec::leak(vec![Permanent::new(def.name).tapped()]);
                out
            };
            out.permanent(P0, recipient);
            return Some(out);
        }
        _ => return None,
    };
    out.permanent(P0, host);
    out.aim(P0, host);
    Some(out)
}

/// For mana that can pay to turn creatures face up (including morph costs, not only manifested
/// creatures' mana costs): three off-color lands cast a morph creature face down, and only the
/// source can pay its colored morph cost to turn it face up.
pub(super) fn turn_creature_face_up_with_mana(
    def: &'static CardDef,
    place: Place,
    restriction: &ManaRestriction,
    terms: &[Term],
) -> Option<Opening> {
    let AlsoPays::SpecialActions(actions) = restriction.also else {
        return None;
    };
    if !actions.contains(ActionSet::TURN_CREATURE_FACE_UP)
        || actions == ActionSet::MANIFEST_MANA_COST
    {
        return None;
    }
    let mut kinds = 0u8;
    for term in terms {
        if let Kinds::Fixed(colors) = term.kinds {
            kinds |= colors;
        }
    }
    let (card, off_color_land) = [
        (ManaColor::Green, names::BRANCHSNAP_LORIAN, names::PLAINS),
        (ManaColor::Blue, names::SCORNFUL_EGOTIST, names::PLAINS),
    ]
    .into_iter()
    .find(|(color, _, _)| kinds & ManaSet::one(*color).colors != 0)
    .map(|(_, card, land)| (card, land))?;
    let mut out = Opening::new(
        def,
        place,
        "turn a morphed creature face up with restricted mana",
    );
    out.start = out.start.at(TURN - 2, P0, TurnStep::PrecombatMain);
    out.fund(
        def,
        &[
            Permanent::new(off_color_land),
            Permanent::new(off_color_land),
            Permanent::new(off_color_land),
        ],
    );
    out.hand(P0, card);
    out.admit(def, card);
    out.stimuli.extend([
        Stimulus::Try(Action::cast_face(P0, card, FaceIx::DOWN)),
        Stimulus::PassUntil(TURN, TurnStep::PrecombatMain),
        Stimulus::Try(Action::TurnFaceUp { player: P0, card }),
        Stimulus::Keep,
    ]);
    Some(out)
}
