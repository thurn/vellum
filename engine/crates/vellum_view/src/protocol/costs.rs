//! The parts of a candidate's name that say what it costs: how a cast pays ("with kicker {2}",
//! "for exile a blue card") and an activated ability's cost as Oracle text writes it
//! ("{W}, {T}, Remove a story counter"). Each is a message from
//! `data/words/en-US/prompts-candidates.ftl`; mana symbols and loyalty costs are passed as text.

use vellum_card::{CounterKind, FlashbackCost, Removed};
use vellum_engine::card::{
    CastingOption, Castings, Colors, Cost, CostAction, CostKeyword, CostPart, Face, FaceIx,
    ManaCost, Measure, ReducingKeyword, RewritingKeyword,
};
use vellum_engine::filter::Filter;
use vellum_engine::{GameTable, Layout, Observation};
use vellum_messages::{Arg, Msg};

use super::candidates::mana_text;
use super::{CastingCost, CastingName};

/// `cost` with what static abilities add to a loyalty cost of the object in `slot`, so that the
/// loyalty symbol says the total (see [CR 606.5]). A "−X" stays as it is.
///
/// [CR 606.5]: https://yawgatog.com/resources/magic-rules/#R6065
pub(super) fn total_loyalty<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    cost: Cost,
) -> Cost {
    let Some(printed) = cost.loyalty_change() else {
        return cost;
    };
    let added = obs.controller_or_owner(slot).map_or(0, |player| {
        vellum_engine::loyalty_added(obs.shown(), t, player, slot)
    });
    if added == 0 {
        return cost;
    }
    let total = i64::from(printed).saturating_add(added);
    let total = total.clamp(i8::MIN.into(), i8::MAX.into());
    Cost::loyalty(i8::try_from(total).unwrap_or(printed))
}

/// The cost of casting the card in `slot` face down, named by its keyword ([CR 702.37a]): "You
/// may cast this card as a 2/2 face-down creature with no text, no name, no subtypes, and no
/// mana cost by paying {3} rather than paying its mana cost." Megamorph and disguise say the same.
///
/// [CR 702.37a]: https://yawgatog.com/resources/magic-rules/#R70237a
pub(super) fn face_down_cost<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> CastingCost {
    CastingCost {
        kind: face_down_option(t, obs, slot)
            .map_or(CastingName::Morph, |(option, _)| option.into()),
        mana: mana_text(ManaCost::generic(3)),
    }
}

/// The option that casts the card in `slot` face down, and the face the spell then has.
pub(super) fn face_down_option<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<(CastingOption, FaceIx)> {
    let options = t.def(obs.card(slot)?).face(FaceIx::FRONT).casting;
    (options.iter()).find_map(|&option| Some((option, option.face_down_cast()?.1)))
}

/// The flashback cost that casting the card in `slot` as `face` with `costs` pays, if an effect
/// gave the card flashback: a permission on this incarnation of the card, or a static ability.
/// None for a cast with escape, retrace or a cost the face lists for a cast from a graveyard,
/// each its own way to cast the card even when an effect also gave it flashback.
pub(super) fn granted_flashback<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Option<ManaCost> {
    if costs.pays_escape(face, t.keyed_grants())
        || costs.retraces()
        || costs
            .paid(face, t.keyed_grants())
            .any(CastingOption::from_graveyard)
    {
        return None;
    }
    // An effect that gave it flashback of generic mana says that much, and wins over one that gave
    // it flashback for its mana cost, as the rules have it.
    let permitted = obs
        .cast_permissions()
        .filter(|p| p.card.slot == slot && p.terms.player == obs.viewer() && p.terms.is_flashback())
        // A cast for a cost with colored mana names that cost itself.
        .filter(|p| !matches!(p.terms.status, vellum_card::PermitStatus::FlashbackFor(_)))
        .map(|p| {
            p.terms
                .is_free()
                .then(|| ManaCost::generic(p.terms.increase))
        })
        .reduce(Option::or);
    if let Some(generic) = permitted {
        return Some(generic.unwrap_or(face.cost));
    }
    let cost = vellum_engine::granted_flashback(obs.shown(), t, obs.viewer(), slot)?;
    match cost {
        FlashbackCost::ItsManaCost => Some(face.cost),
        FlashbackCost::Generic(n) => Some(ManaCost::generic(n)),
        FlashbackCost::Mana(_) => None,
    }
}

/// `parts` joined by `join`, first to last, or None when there are none.
fn chain(parts: Vec<Msg>, join: fn(Msg, Msg) -> Msg) -> Option<Msg> {
    parts
        .into_iter()
        .rev()
        .reduce(|rest, first| join(first, rest))
}

/// Parts of a cost, as Oracle text joins them: "{2}, exile a blue card".
fn cost_parts(parts: Vec<Msg>) -> Msg {
    chain(parts, Msg::prompt_candidate_cost_and).unwrap_or_default()
}

/// Cycling is "[Cost], Discard this card" ([CR 702.29a]). A free alternative
/// replaces only the first part. Show {0} even when the discard is all that remains.
///
/// [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
pub(super) fn cycling_cost(cost: Cost) -> Msg {
    let payment = cost
        .parts()
        .strip_suffix(&[CostPart::DISCARD])
        .unwrap_or_default();
    Msg::prompt_candidate_cost_and(
        whole_cost(cost.mana, payment),
        Msg::prompt_candidate_discard_this(),
    )
}

/// The mana and the parts of an alternative cost: "{B}, pay 2 life", "exile a blue card", or
/// "{0}" for one that asks for nothing.
fn whole_cost(cost: ManaCost, parts: &'static [CostPart]) -> Msg {
    let mut words = Vec::new();
    if cost != ManaCost::NONE || parts.is_empty() {
        words.push(Msg::literal(mana_text(cost)));
    }
    words.extend(parts.iter().map(|part| match part {
        CostPart::Life(n) => Msg::prompt_candidate_life(Arg::Number((*n).into())),
        // A discard an effect asks for rather than the mana cost.
        CostPart::Chosen(CostAction::Discard, _) => Msg::prompt_candidate_discard_card(),
        CostPart::Chosen(CostAction::PutOnTop, _) => Msg::prompt_candidate_put_on_top(),
        // "Collect evidence 10", which an effect lets the caster do rather than pay the mana cost.
        part if let Some(need) = part.evidence() => {
            Msg::prompt_candidate_collect_evidence(i64::from(need))
        }
        part => exile_text(part).unwrap_or_else(|| Msg::literal(part_text(part))),
    }));
    cost_parts(words)
}

/// The card renderer's rules text for paying `part`, "return an Island you control to its owner's
/// hand": card text, which is data.
fn part_text(part: &'static CostPart) -> String {
    if let CostPart::PayCounters(kind, n) = part {
        return vellum_card_text::counter_payment(*kind, *n);
    }
    let cost = Cost::of(ManaCost::NONE, std::slice::from_ref(part));
    lowercase_first(&vellum_card_text::render_cost(&cost))
}

/// `text` with its first letter in lower case, as a cost reads in the middle of a label.
fn lowercase_first(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(chars).collect()
    })
}

/// Show the mana of the selected option in both the chooser and its label. These
/// options can change the total without changing the mana printed on the card.
pub(super) fn preview<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    (face, costs): (FaceIx, Castings),
    option: CastingOption,
) -> Option<String> {
    if !matches!(
        option,
        CastingOption::Dash(_)
            | CastingOption::FromGraveyard {
                parts: [CostPart::ManaForOthersInGraveyard(_)],
                ..
            }
    ) && CastingName::from(option) != CastingName::Evidence
    {
        return None;
    }
    total_mana(t, obs, slot, (face, costs))
}

/// The public cards paid by a non-mana alternative from the top of a graveyard.
pub(super) fn graveyard_cost_caption<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    option: CastingOption,
) -> Option<String> {
    let CastingOption::Alternative {
        cost: ManaCost::NONE,
        parts: [part @ CostPart::ExileTopOfGraveyard { .. }],
        ..
    } = option
    else {
        return None;
    };
    let player = obs.viewer();
    let cards = vellum_engine::graveyard_top_cost_cards(
        obs.shown(),
        t,
        player,
        Some(slot),
        part,
        &obs.words_of(slot),
    )?;
    let names: Vec<_> = obs
        .graveyard(player)
        .iter()
        .rev()
        .filter(|&&card| cards.contains(card))
        .map(|&card| super::name(t, obs, card))
        .collect::<Option<_>>()?;
    Some(names.join("\n"))
}

/// The buyback payment as the casting chooser names it.
pub(super) fn priced_buyback<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    selection: (FaceIx, Castings),
    option: CastingOption,
) -> CastingOption {
    let price = |cost| {
        vellum_engine::buyback_price(obs.shown(), t, obs.viewer(), slot, selection, cost)
            .unwrap_or(cost)
    };
    match option {
        CastingOption::Buyback(cost) => CastingOption::Buyback(price(cost)),
        CastingOption::BuybackParts { cost, parts } => CastingOption::BuybackParts {
            cost: price(cost),
            parts,
        },
        _ => option,
    }
}

/// The mana shown on the card in a casting chooser.
pub(super) fn total_mana<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    selection: (FaceIx, Castings),
) -> Option<String> {
    let cost = vellum_engine::changed_cost_with(obs.shown(), t, obs.viewer(), slot, selection)?;
    Some(vellum_card_text::mana_text(
        cost.map_generic(|n| u32::try_from(n).unwrap_or(u32::MAX)),
    ))
}

/// How a cast paying the options in `options` reads after "Cast <name>", so that the casts of
/// one card tell apart, or None when it reads as a plain cast
/// ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b): "If the spell has
/// alternative or additional costs that will be paid as it's being cast ... the player
/// announces their intentions to pay any or all of those costs").
pub(super) fn casting_options(
    options: impl Iterator<Item = (CastingOption, Option<String>)>,
) -> Option<Msg> {
    let mana = |cost: ManaCost| mana_text(cost);
    let parts = options
        .filter_map(|(option, total)| {
            Some(match option {
                // "Kicker—Sacrifice a creature": the cost as Oracle text writes it, lowercased
                // after "with kicker" as evoke's exiled card is.
                CastingOption::Kicker { cost, parts, .. } if !parts.is_empty() => {
                    let text = vellum_card_text::render_cost(&Cost::of(cost, parts));
                    Msg::prompt_candidate_with_kicker(lowercase_first(&text))
                }
                CastingOption::Kicker { cost, .. } => Msg::prompt_candidate_with_kicker(mana(cost)),
                CastingOption::StickerKicker(cost) => {
                    Msg::prompt_candidate_with_sticker_kicker(mana(cost))
                }
                CastingOption::Offspring(cost) => Msg::prompt_candidate_with_offspring(mana(cost)),
                CastingOption::Additional {
                    cost: ManaCost::NONE,
                    parts: [part @ CostPart::Chosen(CostAction::PutCounters(_, n), _)],
                } if *part == CostPart::blight(*n) => Msg::prompt_candidate_with_blight(i64::from(*n)),
                CastingOption::Dash(cost) => {
                    Msg::prompt_candidate_with_dash(total.unwrap_or_else(|| mana(cost)))
                }
                CastingOption::FromGraveyard { .. } if let Some(mana) = total => {
                    Msg::prompt_candidate_for(rules_text(mana))
                }
                // "{B}, pay 2 life", as Timeline Culler's.
                CastingOption::Warp { cost, parts } => {
                    Msg::prompt_candidate_with_warp(whole_cost(cost, parts))
                }
                CastingOption::Miracle(cost) => Msg::prompt_candidate_with_miracle(mana(cost)),
                CastingOption::Awaken { cost, .. } => Msg::prompt_candidate_with_awaken(mana(cost)),
                CastingOption::Impending { cost, counters } => {
                    Msg::prompt_candidate_with_impending(Arg::Number(counters.into()), mana(cost))
                }
                CastingOption::Rewritten { keyword, cost, .. } => match keyword {
                    RewritingKeyword::Overload => Msg::prompt_candidate_with_overload(mana(cost)),
                    RewritingKeyword::Cleave => Msg::prompt_candidate_with_cleave(mana(cost)),
                },
                CastingOption::Evoke { cost, parts } => {
                    let mut words = Vec::new();
                    if cost != ManaCost::NONE {
                        words.push(Msg::literal(mana(cost)));
                    }
                    words.extend(parts.iter().filter_map(exile_text));
                    Msg::prompt_candidate_with_evoke(cost_parts(words))
                }
                CastingOption::Alternative { cost, parts, .. }
                | CastingOption::AlternativeAsInstant { cost, parts, .. }
                | CastingOption::FromGraveyardAlt { cost, parts } => {
                    Msg::prompt_candidate_for(whole_cost(cost, parts))
                }
                CastingOption::AlternativeFrom { cost, .. }
                | CastingOption::FromGraveyardAltExiled { cost, .. } => {
                    Msg::prompt_candidate_for(whole_cost(cost, &[]))
                }
                // "For sacrifice a Food": the cost as Oracle text writes it. A card that may be cast
                // by foraging has a cast for each way to forage, and only this tells them apart. A
                // keyword whose cost is an action says it so too: "for return a blue creature".
                CastingOption::FromGraveyard {
                    parts: parts @ [_, ..],
                    ..
                }
                | CastingOption::KeyedParts { parts, .. } => {
                    let text = vellum_card_text::render_cost(&Cost::of(ManaCost::NONE, parts));
                    Msg::prompt_candidate_for(lowercase_first(&text))
                }
                // CR 702.138a: escape lets a player cast a card from their graveyard for its
                // escape cost, whether printed or granted.
                CastingOption::Escape { .. } => Msg::prompt_candidate_with_escape(),
                // CR 702.34a: a printed flashback cost reads as granted flashback does.
                CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. } => {
                    Msg::prompt_candidate_with_flashback()
                }
                CastingOption::Mutate { cost, .. } => Msg::prompt_candidate_with_mutate(mana(cost)),
                CastingOption::Buyback(cost) => Msg::prompt_candidate_with_buyback(mana(cost)),
                CastingOption::BuybackParts { cost, parts } => {
                    let text = vellum_card_text::render_cost(&Cost::of(cost, parts));
                    Msg::prompt_candidate_with_buyback(lowercase_first(&text))
                }
                CastingOption::Squad(cost) => Msg::prompt_candidate_with_squad(mana(cost)),
                CastingOption::SquadCost(cost) => {
                    let text = vellum_card_text::render_cost(cost);
                    Msg::prompt_candidate_with_squad(lowercase_first(&text))
                }
                CastingOption::Gift => Msg::prompt_candidate_with_gift(),
                CastingOption::Conspire => Msg::prompt_candidate_with_conspire(),
                CastingOption::Keyed { keyword, cost } => match keyword {
                    CostKeyword::Spectacle => Msg::prompt_candidate_with_spectacle(mana(cost)),
                    CostKeyword::Surge => Msg::prompt_candidate_with_surge(mana(cost)),
                    CostKeyword::WebSlinging => {
                        Msg::prompt_candidate_with_web_slinging(mana(cost))
                    }
                    CostKeyword::Sneak => Msg::prompt_candidate_with_sneak(mana(cost)),
                    CostKeyword::JumpStart => Msg::prompt_candidate_with_jump_start(),
                    CostKeyword::Mayhem => Msg::prompt_candidate_with_mayhem(mana(cost)),
                    CostKeyword::Freerunning => {
                        Msg::prompt_candidate_with_freerunning(mana(cost))
                    }
                    CostKeyword::Prowl => Msg::prompt_candidate_with_prowl(mana(cost)),
                    CostKeyword::BeamMeUp { .. } => Msg::prompt_candidate_with_beam_me_up(mana(cost)),
                },
                CastingOption::Reduced {
                    keyword: ReducingKeyword::Harmonize,
                    cost,
                    ..
                } => Msg::prompt_candidate_with_harmonize(mana(cost)),
                CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. } => Msg::prompt_candidate_face_down(),
                CastingOption::Repeated(cost) | CastingOption::MoreThanMeetsTheEye(cost) => Msg::prompt_candidate_for(mana(cost)),
                CastingOption::Fuse | CastingOption::Replicate { .. }
                | CastingOption::ReducingSacrifice { .. } | CastingOption::OptionalSacrificeMany { .. } | CastingOption::ReducingExileFromHand { .. } | CastingOption::ReducingExileFromGraveyard { .. } | CastingOption::ReducingTap { .. } | CastingOption::Assist | CastingOption::RemoveCountersForReduction { .. }
                // No label until each mechanism is built and its words are chosen.
                | CastingOption::Madness(_) | CastingOption::MadnessPaying { .. }
                | CastingOption::Foretell(_)
                | CastingOption::Blitz { .. }
                | CastingOption::Reduced {
                    keyword: ReducingKeyword::Emerge | ReducingKeyword::Offering,
                    ..
                }
                | CastingOption::Bestow { .. }
                | CastingOption::Disturb(_)
                | CastingOption::FromExile
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { parts: [], .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::Bargain
                | CastingOption::Casualty(_)
                | CastingOption::CasualtyX { .. }
                | CastingOption::Evidence(_)
                | CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_)
                | CastingOption::Additional { .. }
                | CastingOption::AdditionalForFlash { .. } | CastingOption::FlashUntilCleanup
                | CastingOption::Entwine { .. }
                | CastingOption::Multikicker(_)
                // The half is cast only from a graveyard, and only this way.
                | CastingOption::Aftermath => return None,
                CastingOption::Prototype { .. } => Msg::prompt_candidate_prototyped(),
            })
        })
        .collect();
    chain(parts, Msg::prompt_candidate_joined)
}

/// The casting `option` of `face` with its mana, the gift it promises, or with its whole cost
/// where a flashback, kicker, warp or bestow cost has parts that are not mana.
pub(super) fn option_cost(option: CastingOption, face: &Face) -> CastingCost {
    // Counters alone, as "by paying {E} rather than paying their mana costs" asks.
    if let CastingOption::Alternative {
        cost: ManaCost::NONE,
        parts: &[CostPart::PayCounters(kind, count)],
        ..
    }
    | CastingOption::AlternativeAsInstant {
        cost: ManaCost::NONE,
        parts: &[CostPart::PayCounters(kind, count)],
        ..
    } = option
    {
        return for_counters(kind, count, None).0;
    }
    let mana = match option {
        CastingOption::Flashback { cost, parts }
        | CastingOption::FlashbackMinX { cost, parts, .. }
        | CastingOption::Kicker { cost, parts, .. }
        | CastingOption::Warp { cost, parts }
        | CastingOption::Bestow { cost, parts }
        | CastingOption::BuybackParts { cost, parts }
            if !parts.is_empty() =>
        {
            vellum_card_text::render_cost(&Cost::of(cost, parts))
        }
        CastingOption::SquadCost(cost) => vellum_card_text::render_cost(cost),
        CastingOption::Gift => vellum_card_text::render_gift(face).unwrap_or_default(),
        CastingOption::Additional { .. } | CastingOption::AdditionalForFlash { .. }
            if let Some(what) = super::rules_text::optionally_beheld(option) =>
        {
            what
        }
        CastingOption::Additional {
            cost: ManaCost::NONE,
            parts:
                &[
                    CostPart::Choose(
                        objects @ vellum_card::Objects::All {
                            zone: vellum_card::Zone::Hand,
                            ..
                        },
                    ),
                ],
        } => {
            // The view distinguishes a reveal. Saved casts still call it an additional cost.
            return CastingCost {
                kind: CastingName::Reveal,
                mana: vellum_card_text::render_choosable(*objects, &vellum_card::Words::NONE)
                    .unwrap_or_default(),
            };
        }
        _ if option.cost() == ManaCost::NONE => String::new(),
        _ => mana_text(option.cost()),
    };
    CastingCost {
        kind: option.into(),
        mana,
    }
}

/// A cast from the top of a library for `life` rather than the mana cost (CR 118.9), with the
/// words of the `others` chosen for it: the cost, and how the cast reads after "Cast <name>".
pub(super) fn for_life(life: u8, others: Option<Msg>) -> (CastingCost, Msg) {
    let cost = CastingCost {
        kind: CastingName::ForLife,
        mana: format!("{life} life"),
    };
    let paid = Msg::prompt_candidate_for(Msg::prompt_candidate_life(Arg::Number(life.into())));
    let words = match others {
        Some(others) => Msg::prompt_candidate_joined(others, paid),
        None => paid,
    };
    (cost, words)
}

/// Text the card renderer wrote for a payment: card text, which is data.
fn rules_text(text: String) -> Msg {
    Msg::literal(text)
}

/// A cast for `count` counters of `kind` rather than the mana cost (CR 118.9), with the words of the
/// `others` chosen for it, as [`for_life`] gives them.
pub(super) fn for_counters(
    kind: CounterKind,
    count: u8,
    others: Option<Msg>,
) -> (CastingCost, Msg) {
    let mana = crate::prompt::wording::counters_asked(kind, count);
    let paid = Msg::prompt_candidate_for(rules_text(mana.clone()));
    let words = match others {
        Some(others) => Msg::prompt_candidate_joined(others, paid),
        None => paid,
    };
    let cost = CastingCost {
        kind: CastingName::ForCounters,
        mana,
    };
    (cost, words)
}

/// The life that casting the card in `slot` from the viewer's graveyard costs beside its other
/// costs (CR 118.8), if a permission asks for some.
pub(super) fn graveyard_life<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<CastingCost> {
    let life = vellum_engine::graveyard_life_cost(obs.shown(), t, obs.viewer(), slot)?;
    Some(CastingCost {
        kind: CastingName::Additional,
        mana: format!("{life} life"),
    })
}

/// A part of a cost that exiles a card, in a label: "exile a blue card".
fn exile_text(part: &CostPart) -> Option<Msg> {
    let CostPart::Chosen(CostAction::Exile, chosen) = part else {
        return None;
    };
    Some(match chosen.filter {
        // The label shows the card's text as printed, as its rendered rules text does.
        Filter::ColorWords(colors) => {
            Msg::prompt_candidate_exile_colored(color_words(colors.read(&vellum_card::Words::NONE)))
        }
        _ => Msg::prompt_candidate_exile_card(),
    })
}

/// A set of colors as card text names them, joined with "or": "blue", "white or blue".
fn color_words(colors: Colors) -> Msg {
    let named: [(Colors, fn() -> Msg); 5] = [
        (Colors::WHITE, Msg::prompt_candidate_white),
        (Colors::BLUE, Msg::prompt_candidate_blue),
        (Colors::BLACK, Msg::prompt_candidate_black),
        (Colors::RED, Msg::prompt_candidate_red),
        (Colors::GREEN, Msg::prompt_candidate_green),
    ];
    let mut words = named
        .into_iter()
        .filter(|&(c, _)| colors.contains(c))
        .map(|(_, word)| Arg::from(word()));
    // The message takes five colors; one it does not name is empty, which its list leaves out.
    let mut next = || words.next().unwrap_or_else(|| Arg::from(""));
    Msg::prompt_candidate_colors(next(), next(), next(), next(), next())
}

/// An activation cost as Oracle text writes it: "{W}, {T}, Remove a story counter"
/// ([CR 602.1](https://yawgatog.com/resources/magic-rules/#R6021): "Activated abilities
/// have a cost and an effect. They are written as '[Cost]: [Effect.] [Activation
/// instructions (if any).]'"). A loyalty ability's cost is its loyalty symbol
/// ([CR 606.4](https://yawgatog.com/resources/magic-rules/#R6064)).
/// `exiles_permanent` says that its exile is of the permanent the ability is on
/// ([`vellum_card::Ability::exiles_permanent`]), not of a card in a graveyard. `granter` is the
/// name of what the ability is printed on, which a granted ability's cost may tap, exile or
/// sacrifice ([`CostPart::Granter`]).
///
/// `mounts` says that a cost measured in total power is a keyword's, crew's or saddle's.
/// `printed` words a part as the card's rules text does, for the parts with no message here.
pub(super) fn cost_text(
    cost: &Cost,
    exiles_permanent: bool,
    mounts: bool,
    granter: &str,
    printed: impl Fn(CostPart) -> Option<String>,
) -> Msg {
    if cost.is_loyalty() {
        // A minus sign, as printed, rather than a hyphen. A loyalty symbol is passed as text.
        return Msg::literal(match cost.loyalty_change() {
            None => "\u{2212}X".to_owned(),
            Some(0) => "0".to_owned(),
            Some(l) if l > 0 => format!("+{l}"),
            Some(l) => format!("\u{2212}{}", l.unsigned_abs()),
        });
    }
    let measure = cost.measure();
    if let Some(Measure::TotalPower(crew)) = measure
        && mounts
    {
        return Msg::prompt_candidate_crew(Arg::Number(crew.into()));
    }
    let mut parts = Vec::new();
    if matches!(measure, Some(Measure::ForGeneric(_) | Measure::ForGenericX)) {
        parts.push(Msg::prompt_candidate_waterbend(mana_text(cost.mana)));
    } else if cost.mana != ManaCost::NONE {
        parts.push(Msg::literal(mana_text(cost.mana)));
    }
    for part in cost.parts() {
        match *part {
            CostPart::PayCounters(..) | CostPart::PayCountersX(_)
                if let Some(paid) = vellum_card_text::own_counters_paid(part) =>
            {
                parts.push(rules_text(paid));
            }
            CostPart::Granter(action) => parts.push(match action {
                CostAction::RemoveCounters(Some(kind), Removed::All) => {
                    Msg::prompt_candidate_remove_all_granter(kind.name(), granter)
                }
                CostAction::Tap => Msg::prompt_candidate_tap_granter(granter),
                CostAction::Sacrifice => Msg::prompt_candidate_sacrifice_granter(granter),
                CostAction::Unattach => Msg::prompt_candidate_unattach_granter(granter),
                _ => Msg::prompt_candidate_exile_granter(granter),
            }),
            CostPart::UnattachFromSource(_) => parts.push(Msg::prompt_candidate_unattach()),
            CostPart::This(CostAction::Tap) => parts.push(Msg::literal("{T}")),
            CostPart::This(CostAction::Sacrifice) => {
                parts.push(Msg::prompt_candidate_sacrifice_this());
            }
            CostPart::EXILE if exiles_permanent => parts.push(Msg::prompt_candidate_exile_this()),
            CostPart::This(CostAction::Discard) => parts.push(Msg::prompt_candidate_discard_this()),
            part if part == CostPart::discard(Filter::Any) => {
                parts.push(Msg::prompt_candidate_discard_a_card());
            }
            CostPart::This(CostAction::RemoveCounter(Some(kind))) => {
                parts.push(Msg::prompt_candidate_remove_counter(kind.name()));
            }
            ref part if let Some(need) = part.evidence() => {
                parts.push(Msg::prompt_candidate_collect_evidence(i64::from(need)));
            }
            CostPart::This(CostAction::RemoveCounter(None)) => {
                parts.push(Msg::prompt_candidate_remove_any_counter());
            }
            CostPart::This(CostAction::RemoveCounters(Some(kind), removed)) => {
                parts.push(match removed {
                    Removed::Exactly(n) => {
                        Msg::prompt_candidate_remove_counters(Arg::Number(n.into()), kind.name())
                    }
                    Removed::X => Msg::prompt_candidate_remove_x_counters(kind.name()),
                    // Only an effect's payment takes `For`, which its own prompt asks.
                    Removed::AnyNumber | Removed::For(_) => {
                        Msg::prompt_candidate_remove_number_counters(kind.name())
                    }
                    Removed::All => Msg::prompt_candidate_remove_all_counters(kind.name()),
                });
            }
            CostPart::This(CostAction::RemoveCounters(None, Removed::Exactly(n))) => {
                parts.push(Msg::prompt_candidate_remove_any_counters(Arg::Number(
                    n.into(),
                )));
            }
            // Nothing more to name. The mana of the first three is in the total written above,
            // a restriction says how X is paid, and a loyalty symbol is the whole cost, which
            // returns above.
            CostPart::GenericMana(_)
            | CostPart::ItsManaCost
            | CostPart::ManaCostOf(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX => {}
            // Named so that a new kind of part is worded here or in the card's rules text.
            CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::GenericFor(_)
            | CostPart::ManaForEach(..)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::ExileTopOfGraveyard { .. }
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::PaidCardManaCost
            | CostPart::Choose(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => parts.extend(printed(*part).map(rules_text)),
        }
    }
    if parts.is_empty() {
        Msg::prompt_candidate_activate_free()
    } else {
        cost_parts(parts)
    }
}

/// Whether the object a cost takes says what X is: its filter compares a characteristic with X, or
/// it is casualty X's "a creature with power X", whose filter asks only that X isn't negative.
pub(super) fn settles_x(filter: Filter) -> bool {
    let not_negative = |part: &Filter| {
        part.stat_number(vellum_card::Stat::Power) == Some((vellum_card::Comparison::AtLeast, 0))
    };
    filter.equal_to_x().is_some()
        || matches!(filter, Filter::All(parts) if parts.iter().any(not_negative))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vellum_card::{Chosen, Types, Zone};

    #[test]
    fn an_activation_cost_names_the_card_it_discards() {
        const PARTS: &[CostPart] = &[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
            CostPart::SACRIFICE,
        ];
        let cost = Cost::of(ManaCost::generic(1), PARTS);
        assert_eq!(
            cost_text(&cost, false, false, "", |_| None),
            cost_parts(vec![
                Msg::literal("{1}"),
                Msg::literal("{T}"),
                Msg::prompt_candidate_discard_a_card(),
                Msg::prompt_candidate_sacrifice_this(),
            ])
        );
    }

    #[test]
    fn an_activation_cost_names_every_part_the_player_pays() {
        const fn one_creature(zone: Zone) -> Chosen {
            Chosen {
                zone,
                filter: Filter::Types(Types::CREATURE),
                other: false,
                measure: Measure::Count(1),
            }
        }
        const CREATURE: Chosen = one_creature(Zone::Battlefield);
        const CARD: Chosen = one_creature(Zone::Hand);
        const PARTS: &[CostPart] = &[
            CostPart::Chosen(CostAction::Sacrifice, CREATURE),
            CostPart::Chosen(CostAction::Discard, CARD),
            CostPart::Life(2),
            CostPart::LifeX,
            CostPart::DiscardHand,
            CostPart::Mill(1),
            CostPart::ExileTop(10),
            CostPart::This(CostAction::ReturnToHand),
        ];
        let cost = Cost::of(ManaCost::NONE, PARTS);
        let printed = |part| {
            let one = PARTS.iter().position(|p| *p == part)?;
            Some(vellum_card_text::render_cost(&Cost::of(
                ManaCost::NONE,
                &PARTS[one..=one],
            )))
        };
        assert_eq!(
            crate::english().format(&cost_text(&cost, false, false, "", printed)),
            "Sacrifice a creature, Discard a creature card, Pay 2 life, Pay X life, \
             Discard your hand, Mill a card, Exile the top ten cards of your library, \
             Return this spell to its owner's hand"
        );
    }
}
