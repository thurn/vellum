//! The facts of casting options, targets, mana and library choices.

use serde::Serialize;
use serde_json::Value;
use vellum_card::KeepEffect;
use vellum_card::{
    Ability, ChoiceEffect, Effect, Face, FlashbackCost, GrantedKeyword, GraveyardKeyword, Taken,
};

use super::{
    CastingFacts, CastingOption, CostFacts, Instruction, ManaColor, ManaCost, ManaFacts, ManaSet,
    TargetFacts, TargetSpec, cost_facts, part_facts, variant,
};

/// `None` for a cost of nothing.
pub(crate) fn casting_facts(bit: usize, option: CastingOption) -> CastingFacts {
    CastingFacts {
        bit,
        // A keyed or reduced way is named by its keyword (`CostKeyword`, `ReducingKeyword`):
        // "Surge", "JumpStart", "Emerge", "Harmonize".
        keyword: match option {
            CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } => {
                variant(&keyword)
            }
            CastingOption::Reduced { keyword, .. } => variant(&keyword),
            // Overload and cleave are named by their keyword (`RewritingKeyword`).
            CastingOption::Rewritten { keyword, .. } => variant(&keyword),
            _ => variant(&option.option_kind()),
        },
        alternative: option.is_alternative(),
        conditional: matches!(
            option,
            CastingOption::Alternative {
                condition: Some(_),
                ..
            } | CastingOption::AlternativeAsInstant {
                condition: Some(_),
                ..
            }
        ),
        counters_among: (option.parts().iter())
            .filter(|part| part.removes_counters_among())
            .map(part_facts)
            .collect(),
        cost: CostFacts {
            mana: mana_text(option.cost()),
            parts: option.parts().iter().map(part_facts).collect(),
        },
        turn_up: option
            .face_down_cast()
            .and_then(|(cost, _)| cost_facts(&cost)),
        ability: match option {
            CastingOption::Rewritten { ability, .. } => Some(format!("Own {}", ability.get())),
            _ => None,
        },
    }
}

pub(crate) fn target_facts(spec: &TargetSpec) -> TargetFacts {
    TargetFacts {
        kind: variant(&spec.kind),
        count: spec.count,
        optional: spec.optional,
        count_x: spec.up_to_x || spec.exactly_x,
        other: spec.other,
        distinct: spec.distinct,
    }
}

const COLORS: [(ManaColor, &str); 6] = [
    (ManaColor::White, "W"),
    (ManaColor::Blue, "U"),
    (ManaColor::Black, "B"),
    (ManaColor::Red, "R"),
    (ManaColor::Green, "G"),
    (ManaColor::Colorless, "C"),
];

pub(crate) fn mana_facts(mana: ManaSet) -> ManaFacts {
    ManaFacts {
        colors: COLORS
            .iter()
            .filter(|(color, _)| mana.includes(*color))
            .map(|(color, _)| variant(color))
            .collect(),
        amount: mana.amount,
    }
}

/// A mana cost in Scryfall's notation, as "{X}{2}{W}{U}" or "{1}{W/B}{W/B}", as the card
/// renderer writes it; `None` for no mana at all.
pub(crate) fn mana_text(cost: ManaCost) -> Option<String> {
    (!cost.is_zero()).then(|| vellum_card_text::mana_text(cost))
}

/// What a dig takes, as the oracle exporter reads it: a count for "put [n] of them into your
/// hand", `"MayReveal"` for "you may reveal a [filter] card from among them and put it into
/// your hand", and the parts of any other choice.
#[allow(clippy::too_many_lines)] // One arm for each way of taking cards.
pub(crate) fn take_fact(take: Taken) -> Value {
    match take {
        Taken::None => Value::from(0),
        // The two older shapes keep their facts, which the oracle exporter reads.
        Taken::Choose(choose) if choose.is_into_hand() => Value::from(choose.count),
        Taken::Choose(choose) if choose.is_may_reveal_into_hand() => Value::from("MayReveal"),
        Taken::Choose(choose) => serde_json::json!({
            "count": choose.count,
            "up_to": choose.up_to,
            "to": format!("{:?}", choose.to),
        }),
        Taken::ChooseAmount(choose, amount) => serde_json::json!({
            "count": format!("{amount:?}"),
            "up_to": choose.up_to,
            "to": format!("{:?}", choose.to),
        }),
        Taken::ChooseLooked(choose) => serde_json::json!({
            "count": choose.count,
            "up_to": choose.up_to,
            "to": format!("{:?}", choose.to),
            "looked": true,
        }),
        Taken::ChooseRevealed(choose) => serde_json::json!({
            "count": choose.count,
            "up_to": choose.up_to,
            "to": format!("{:?}", choose.to),
            "revealed": true,
        }),
        Taken::ChooseTotal(choose) => serde_json::json!({
            "count": u8::MAX,
            "up_to": true,
            "to": format!("{:?}", choose.to),
            "total": choose.total,
        }),
        Taken::ChooseRevealedTotal { choice, budget } => serde_json::json!({
            "count": choice.count,
            "up_to": choice.up_to,
            "to": format!("{:?}", choice.to),
            "total": format!("{budget:?}"),
            "revealed": true,
        }),
        // Each pick with the parts of a lone one.
        Taken::ChooseThen(first, then) => serde_json::json!({
            "first": take_fact(Taken::Choose(first)),
            "then": take_fact(Taken::Choose(then)),
        }),
        Taken::ChooseThenRevealed(first, then) => serde_json::json!({
            "first": take_fact(Taken::Choose(first)),
            "then": take_fact(Taken::Choose(then)),
            "revealed": true,
        }),
        Taken::ChooseElse(first, otherwise) => serde_json::json!({
            "first": take_fact(Taken::Choose(first)),
            "else": take_fact(Taken::Choose(otherwise)),
        }),
        Taken::PutIf { base, instead, .. } => {
            serde_json::json!({ "base": base, "instead": instead })
        }
        Taken::OneOfEachThenOne {
            kinds,
            first,
            others,
        } => serde_json::json!({
            "one_of_each_then_one": if let vellum_card::Filter::AnyOf(kinds) = *kinds { kinds.len() } else { 1 },
            "first": take_fact(Taken::OneOfEach(kinds, first)),
            "others": take_fact(Taken::OneOfEach(kinds, others)),
            "revealed": true,
        }),
        Taken::OneOfEach(kinds, to) => serde_json::json!({
            "one_of_each": if let vellum_card::Filter::AnyOf(kinds) = *kinds { kinds.len() } else { 1 },
            "up_to": true,
            "to": format!("{to:?}"),
            "revealed": true,
        }),
        Taken::OneOfEachLooked(kinds) => serde_json::json!({
            "one_of_each": if let vellum_card::Filter::AnyOf(kinds) = *kinds { kinds.len() } else { 1 },
            "up_to": true,
            "to": "Hand",
        }),
        Taken::MayTakeRevealed(_) => Value::from("MayTakeRevealed"),
        Taken::RevealAllMatching { to, .. } => Value::from(format!("RevealAllMatching {to:?}")),
        Taken::RandomRevealed { to, .. } => Value::from(format!("RandomRevealed {to:?}")),
        Taken::RevealMayCastFreeAtMost(amount) => {
            Value::from(format!("RevealMayCastFreeAtMost {amount:?}"))
        }
        Taken::MayCastFreeBelow(amount) => Value::from(format!("MayCastFreeBelow {amount:?}")),
        Taken::MayCastFree => Value::from("MayCastFree"),
        Taken::RevealMayCastBelowOrHand(amount) => {
            Value::from(format!("RevealMayCastBelowOrHand {amount:?}"))
        }
        // The pick of the cards to exile, with the parts of a lone one.
        Taken::ExileThenShare { max, .. } => serde_json::json!({
            "count": max,
            "up_to": true,
            "to": "Exile",
            "shared": true,
        }),
        Taken::OneOfEachType => Value::from("OneOfEachType"),
        Taken::OneOfEachColorPair => Value::from("OneOfEachColorPair"),
        Taken::OneOfEachCastNoncreatureType => Value::from("OneOfEachCastNoncreatureType"),
        Taken::ExiledOneOfEachType => Value::from("ExiledOneOfEachType"),
        Taken::IntoHand(amount) => Value::from(format!("{amount:?}")),
        Taken::Alternate { .. } => Value::from("Alternate"),
        Taken::FaceDownPile { .. } => Value::from("FaceDownPile"),
        Taken::ExiledFaceDownPile { .. } => Value::from("ExiledFaceDownPile"),
        Taken::RevealedPiles { .. } => Value::from("RevealedPiles"),
        Taken::OneFromRevealedPileRestBottom { .. } => Value::from("OneFromRevealedPileRestBottom"),
        Taken::SeparatedBy { .. } => Value::from("SeparatedBy"),
        Taken::OpponentSeparatesPiles => Value::from("OpponentSeparatesPiles"),
        Taken::FaceDown(1) => Value::from("ExileFaceDown"),
        Taken::FaceDown(n) => serde_json::json!({ "face_down": n }),
        Taken::SearchOneOfTwoPiles { separator } => {
            serde_json::json!({ "search_one_of_two_piles": format!("{separator:?}") })
        }
        Taken::ExiledPiles { chooser } => {
            serde_json::json!({ "exiled_piles": format!("{chooser:?}") })
        }
    }
}

/// A cost of mana a rule change gives spells, its keyword named as in [`CastingFacts`], or as its
/// [`GrantedKeyword`] where no keyword names it.
#[derive(Debug, Serialize)]
pub struct KeyedFacts {
    pub keyword: String,
    pub mana: String,
    /// How many other cards an escape that an effect gives exiles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exiles: Option<u8>,
}

/// The beam me up that `face`'s static abilities give cards in a graveyard, its mana left empty as
/// the mana cost of the face cast, and the miracle they give cards in a hand.
fn card_keyword_facts(face: &Face) -> impl Iterator<Item = KeyedFacts> {
    (face.abilities.iter())
        .filter_map(vellum_card::Ability::layer)
        .flat_map(|spec| spec.modifications)
        .filter_map(|part| {
            let (keyword, mana) = if let vellum_card::Modification::GrantBeamMeUp { .. } = part {
                ("BeamMeUp", String::new())
            } else if let vellum_card::Modification::GrantMiracle(cost) = part {
                ("Miracle", mana_text(*cost).unwrap_or_default())
            } else if let vellum_card::Modification::GrantMiracleReduced(_) = part {
                ("Miracle", String::new())
            } else {
                return None;
            };
            Some(KeyedFacts {
                keyword: keyword.to_owned(),
                mana,
                exiles: None,
            })
        })
}

/// The costs of mana `face`'s rule changes give spells or cards in a hand, the beam me up its
/// static abilities give cards in a graveyard, and the miracle they give cards in a hand.
pub(crate) fn keyed_facts(face: &Face) -> Vec<KeyedFacts> {
    let rules = face.abilities.iter().filter_map(vellum_card::Ability::rule);
    rules
        .filter_map(|rule| {
            let grant = rule.what.keyed_grant()?;
            Some(KeyedFacts {
                keyword: match grant.keyword {
                    GrantedKeyword::Keyed(keyword) => variant(&keyword),
                    GrantedKeyword::Warp
                    | GrantedKeyword::Evoke
                    | GrantedKeyword::Blitz { .. }
                    | GrantedKeyword::Cost
                    | GrantedKeyword::CostFrom(_)
                    | GrantedKeyword::FreeFrom(_)
                    | GrantedKeyword::LifeForManaValueFrom(_)
                    | GrantedKeyword::Evidence(_)
                    | GrantedKeyword::Foretell
                    | GrantedKeyword::Suspend
                    | GrantedKeyword::BeamMeUp { .. }
                    | GrantedKeyword::Madness
                    | GrantedKeyword::Miracle
                    | GrantedKeyword::MiracleReduced(_)
                    | GrantedKeyword::Escape(_)
                    | GrantedKeyword::Flashback
                    | GrantedKeyword::EscapeAt(_)
                    | GrantedKeyword::ManaValue => variant(&grant.keyword),
                },
                mana: mana_text(grant.cost).unwrap_or_default(),
                exiles: None,
            })
        })
        .chain(card_keyword_facts(face))
        .chain(card_escape_facts(face))
        .chain(card_flashback_facts(face))
        .collect()
}

/// The flashback for a cost with colored mana that `face`'s effects give a card in a graveyard.
fn card_flashback_facts(face: &Face) -> Vec<KeyedFacts> {
    let costs = std::cell::RefCell::new(Vec::new());
    for effect in face.abilities.iter().flat_map(Ability::data_effects) {
        effect.any(&|part| {
            if let Effect::GainGraveyardCast {
                keyword: GraveyardKeyword::Flashback(FlashbackCost::Mana(cost)),
                ..
            } = part
            {
                costs.borrow_mut().push(KeyedFacts {
                    keyword: "Flashback".to_owned(),
                    mana: mana_text(*cost).unwrap_or_default(),
                    exiles: None,
                });
            }
            false
        });
    }
    costs.into_inner()
}

/// The escape that `face`'s effects give a card in a graveyard: its mana, left empty where it is
/// the mana cost of the card cast.
fn card_escape_facts(face: &Face) -> Option<KeyedFacts> {
    let effects = face.abilities.iter().flat_map(Ability::data_effects);
    let found = std::cell::Cell::new(None);
    for effect in effects {
        effect.any(&|part| {
            if let Effect::Modify { modifications, .. } = part
                && let [modification] = modifications
                && let Some(grant) = vellum_card::KeyedGrant::of_escape(modification)
            {
                found.set(Some(grant));
            }
            found.get().is_some()
        });
    }
    found.get().map(|grant| KeyedFacts {
        keyword: "Escape".to_owned(),
        mana: mana_text(grant.cost).unwrap_or_default(),
        exiles: match grant.keyword {
            GrantedKeyword::Escape(n) | GrantedKeyword::EscapeAt(n) => Some(n),
            _ => None,
        },
    })
}

/// A keyword with an additional cost that a rule change gives spells ([`vellum_card::AddedKeyword`]).
/// A game's keywords take the options past a face's list in turn, in the order of `rank`.
#[derive(Debug, Serialize)]
pub struct AddedFacts {
    pub rank: u16,
    /// Whether only a permanent spell can have it.
    pub permanent: bool,
    pub option: CastingFacts,
}

/// The keywords with an additional cost that `face`'s rule changes give spells.
pub(crate) fn added_facts(face: &Face) -> Vec<AddedFacts> {
    (face.abilities.iter())
        .filter_map(vellum_card::Ability::rule)
        .filter_map(|rule| rule.what.added_keyword())
        .map(|keyword| AddedFacts {
            rank: keyword.rank(),
            permanent: matches!(keyword, vellum_card::AddedKeyword::Offspring(_)),
            option: casting_facts(0, keyword.option()),
        })
        .collect()
}

/// What each mode of `ability` targets, or nothing where no mode has a target.
pub(super) fn mode_targets(ability: &Ability) -> Vec<Vec<TargetFacts>> {
    let modes = ability.modes().map_or(&[][..], |modal| modal.modes);
    if modes.iter().all(|mode| mode.targets.is_empty()) {
        return Vec::new();
    }
    modes
        .iter()
        .map(|mode| mode.targets.iter().map(target_facts).collect())
        .collect()
}

/// How many permanents each player keeps under a [`ChoiceEffect::ChooseByTypeSacrificeRest`].
pub(crate) fn kept(effect: &Effect, out: &mut Instruction) {
    if let Effect::Choice(ChoiceEffect::ChooseByTypeSacrificeRest { types, .. })
    | Effect::Keep(
        KeepEffect::ByType { types, .. } | KeepEffect::DestroyRestByType { types, .. },
    ) = effect
    {
        out.keep_categories = Some(types.len());
    }
}
