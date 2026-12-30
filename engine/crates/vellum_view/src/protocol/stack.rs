//! Spells and abilities as they appear on the stack, including their paid costs.

use vellum_engine::card::CardShape as Shape;
use vellum_engine::card::{
    Act, Amount, Behavior, CastingIx, CastingOption, CostKeyword, Door, Effect, FaceAbility,
    FaceIx, Measure, ReducingKeyword, RewritingKeyword, TriggerEvent, Words,
};
use vellum_engine::layout::Queue;
use vellum_engine::stacks::TriggerBatch as _;
use vellum_engine::state::{AbilityTarget, Pending, StackEntry};
use vellum_engine::table::Capability;
use vellum_engine::{CardId, GameTable, Layout, Observation, SlotId, UnsignedNumber as _};

use super::build::{ability_order, name};
use super::{DoorSide, ObjectId, PaidCost, StackItem, TargetRef, side};

/// Keep one marker for a spell kicked twice, but name each paid cost so a player can
/// tell which abilities will trigger ([CR 702.33d]).
///
/// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
fn kicker(face: &vellum_card::Face, costs: vellum_card::Castings) -> PaidCost {
    let is_kicker = |option: &CastingOption| matches!(option, CastingOption::Kicker { .. });
    if face
        .casting
        .iter()
        .copied()
        .filter(is_kicker)
        .nth(1)
        .is_none()
    {
        return PaidCost::Kicker;
    }
    let costs = costs
        .listed(face)
        .filter(is_kicker)
        .map(|option| super::costs::option_cost(option, face).mana)
        .collect::<Vec<_>>()
        .join(" ");
    PaidCost::KickerWith { costs }
}

/// The costs the spell `e` was cast with: a flashback cost, which is an alternative cost
/// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)), or else the options of
/// its face that were paid.
fn paid_costs<L: Layout>(
    t: &GameTable,
    e: &StackEntry<L>,
    flashback: bool,
    squad: impl Fn() -> Option<PaidCost>,
) -> Vec<PaidCost> {
    let face = t.def(e.card()).face(e.face());
    if flashback {
        let mut paid = vec![PaidCost::Flashback];
        paid.extend(e.costs().listed(face).filter_map(|option| match option {
            CastingOption::Replicate { .. } => Some(PaidCost::Replicate),
            CastingOption::Squad(_) | CastingOption::SquadCost(_) => squad(),
            _ => None,
        }));
        paid.extend(conspired(t, e));
        return paid;
    }
    let mut kicked = false;
    let mut paid: Vec<_> = e
        .costs()
        .paid(face, t.keyed_grants())
        .filter_map(|option| match option {
            CastingOption::Kicker { .. } => (!kicked).then(|| {
                kicked = true;
                kicker(face, e.costs())
            }),
            CastingOption::Offspring(_) => Some(PaidCost::Offspring),
            CastingOption::Impending { .. } => Some(PaidCost::Impending),
            CastingOption::Awaken { .. } => Some(PaidCost::Awaken),
            CastingOption::Rewritten { keyword, .. } => Some(match keyword {
                RewritingKeyword::Overload => PaidCost::Overload,
                RewritingKeyword::Cleave => PaidCost::Cleave,
            }),
            CastingOption::Evoke { .. } => Some(PaidCost::Evoke),
            CastingOption::Replicate { .. } => Some(PaidCost::Replicate),
            CastingOption::Squad(_) | CastingOption::SquadCost(_) => squad(),
            CastingOption::Gift => Some(PaidCost::Gift),
            // Without the article: "Dragon beheld".
            CastingOption::Additional { .. } | CastingOption::AdditionalForFlash { .. } => {
                super::rules_text::optionally_beheld(option).map(|what| PaidCost::Beheld {
                    what: (what.split_once(' ')).map_or(what.clone(), |(_, noun)| noun.to_owned()),
                })
            }
            CastingOption::Keyed { keyword, .. }
            | CastingOption::KeyedParts { keyword, .. } => Some(match keyword {
                CostKeyword::Spectacle => PaidCost::Spectacle,
                CostKeyword::Surge => PaidCost::Surge,
                CostKeyword::WebSlinging => PaidCost::WebSlinging,
                CostKeyword::Sneak => PaidCost::Sneak,
                CostKeyword::JumpStart => PaidCost::JumpStart,
                CostKeyword::Mayhem => PaidCost::Mayhem,
                CostKeyword::Freerunning => PaidCost::Freerunning,
                CostKeyword::Prowl => PaidCost::Prowl,
                CostKeyword::BeamMeUp { .. } => PaidCost::BeamMeUp,
            }),
            CastingOption::Reduced {
                keyword: ReducingKeyword::Harmonize,
                ..
            } => Some(PaidCost::Harmonize),
            // No keyword names it, so Arena tags nothing: Force of Will cast for its
            // alternative cost is a plain Force of Will on the stack. A mutating spell
            // shows its target instead.
            CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            // Tagged once below, however many instances were paid for ([`conspired`]).
            | CastingOption::Conspire
            | CastingOption::AlternativeFrom { .. }
            | CastingOption::Dash(_)
            | CastingOption::Warp { .. }
            | CastingOption::Escape { .. }
            // The flashback replacement on the spell tags it, printed or granted.
            | CastingOption::Flashback { .. }
            | CastingOption::FlashbackMinX { .. }
            | CastingOption::Mutate { .. }
            | CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Miracle(_)
            // No tag until each mechanism is built.
            | CastingOption::Madness(_)
            | CastingOption::Foretell(_)
            | CastingOption::Blitz { .. }
            | CastingOption::Reduced {
                keyword: ReducingKeyword::Emerge | ReducingKeyword::Offering,
                ..
            }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_) | CastingOption::MoreThanMeetsTheEye(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. }
            | CastingOption::Bargain
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::Evidence(_) | CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_) | CastingOption::FlashUntilCleanup
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Multikicker(_)
            | CastingOption::ReducingSacrifice { .. } | CastingOption::OptionalSacrificeMany { .. } | CastingOption::ReducingExileFromHand { .. } | CastingOption::ReducingExileFromGraveyard { .. } | CastingOption::ReducingTap { .. } | CastingOption::Assist | CastingOption::RemoveCountersForReduction { .. }
            | CastingOption::Aftermath => None,
        })
        .collect();
    if e.costs().pays_escape(face, t.keyed_grants()) {
        paid.push(PaidCost::Escape);
    }
    paid.extend(conspired(t, e));
    paid
}

/// The one tag of a spell cast with conspire, printed or given by a rule change, whatever the number
/// of its instances that were paid for.
fn conspired<L: Layout>(t: &GameTable, e: &StackEntry<L>) -> Option<PaidCost> {
    let face = t.def(e.card()).face(e.face());
    (e.costs().paid(face, t.keyed_grants()))
        .any(|option| matches!(option, CastingOption::Conspire))
        .then_some(PaidCost::Conspire)
}

/// A spell or ability on the stack as the viewer of `obs` sees it. Whether a flashback
/// cost was paid for a spell is the game's to say while the spell is on the stack.
pub(super) fn stack_item<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
) -> StackItem {
    stack_item_read(t, obs, e, obs.entry_words(e))
}

/// [`stack_item`] for an entry whose text reads through `words`: the text changes it read
/// through as an event said it, which the state may have forgotten since.
pub(super) fn stack_item_read<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    words: Words,
) -> StackItem {
    let flashback = e
        .spell()
        .is_some_and(|spell| vellum_engine::flashback_paid(obs.shown(), spell));
    stack_item_cast(t, obs, e, flashback, None, words)
}

/// The squad payment of the spell in `slot`: `repeated` when its cast announced the count, or else the
/// count the live spell holds
/// ([CR 702.157a](https://yawgatog.com/resources/magic-rules/#R702157a)).
fn squad_paid<L: Layout>(
    obs: Observation<'_, L>,
    slot: L::Slot,
    repeated: Option<u64>,
) -> Option<PaidCost> {
    let count = repeated.unwrap_or_else(|| obs.shown().times_kicked(slot).to_u64());
    (count > 0).then_some(PaidCost::SquadWith { count })
}

/// The plate of the squad trigger `ability`, "Squad 2", whose X is the times the cost was paid
/// ([CR 702.157a](https://yawgatog.com/resources/magic-rules/#R702157a)).
fn squad_text<L: Layout>(e: &StackEntry<L>, ability: &vellum_card::Ability) -> Option<String> {
    ability.is_squad().then(|| {
        let count = i64::try_from(e.x.to_u64()).unwrap_or(i64::MAX);
        crate::english().format(&vellum_messages::Msg::prompt_squad_confirm(count))
    })
}

fn stack_targets<L: Layout>(obs: Observation<'_, L>, e: &StackEntry<L>) -> Vec<TargetRef> {
    // An ability target whose ability has left the stack names nothing to show.
    e.targets
        .iter()
        .filter_map(
            |target| match (target.as_player(), target.as_object(), target.as_ability()) {
                (Some(player), _, _) => Some(TargetRef::Player {
                    player: side(obs, player),
                }),
                (None, Some(o), _) => Some(TargetRef::Object {
                    slot: ObjectId(o.slot.num()),
                }),
                (None, None, Some(AbilityTarget::At(place))) => Some(TargetRef::Ability {
                    place: u16::try_from(place).expect("a stack place fits"),
                }),
                (None, None, Some(AbilityTarget::Gone)) => None,
                (None, None, None) => unreachable!("a target is a player, an object or an ability"),
            },
        )
        .collect()
}

/// The X of the ability `e`. That of one whose cost revealed a chosen value stands for the value,
/// and is no number the card names, and neither is what an ability reads of the mana spent on it
/// or of the permanents that its cost tapped or unattached from. Nor is the number of creatures
/// tapped to pay for a crew ability.
fn named_x<L: Layout>(e: &StackEntry<L>, ability: &vellum_engine::card::Ability) -> u64 {
    if ability.cost().reveals_secret().is_some()
        || ability.reads_each_paid()
        || (e.activation_spent() != 0 && ability.reads_activation_mana())
        || ability.unattached_from().is_some()
        || ability.is_crew()
    {
        0
    } else {
        e.x.to_u64()
    }
}

/// The X of the spell `e`. One that reads the total mana value of the X cards its cost discarded
/// keeps that total in its place once it is cast, one that counts what its cost took keeps the
/// number there, and one that sacrifices half of its caster's permanents keeps that half. None of
/// them is an X the card names.
fn spell_x<L: Layout>(t: &GameTable, obs: Observation<'_, L>, e: &StackEntry<L>) -> u64 {
    let shown = obs.shown();
    let face = t.def(e.card()).face(e.face());
    if (face.additional_cost.iter()).any(|part| part.halved().is_some()) {
        return 0;
    }
    let being_cast = matches!(shown.pending(), Pending::Casting(_))
        && (shown.stack().last()).is_some_and(|top| top.spell() == e.spell());
    if being_cast {
        return e.x.to_u64();
    }
    let mut reads_paid = false;
    if let Some(ability) = e.ability_in(t).filter(|ability| ability.names_paid()) {
        ability.walk(&mut |node| {
            reads_paid |= matches!(
                node,
                vellum_card::Node::Amount(
                    Amount::ManaValue(vellum_card::Objects::Paid(vellum_card::CostAction::Discard))
                        | Amount::Count(vellum_card::Objects::Paid(_))
                )
            );
        });
    }
    if reads_paid { 0 } else { e.x.to_u64() }
}

/// A room keeps its name with its effect on the stack.
/// A reflexive trigger shares the paragraph of the effect that creates it. The phone
/// would show only the source's battlefield face without the trigger's own words.
/// [CR 603.12](https://yawgatog.com/resources/magic-rules/#R60312): "These reflexive
/// triggered abilities follow the rules for delayed triggered abilities".
///
/// A designation's reminder card can combine or reorder triggers. CR 727.2 lists three,
/// including “At the beginning of the upkeep of the player who has the initiative, that
/// player ventures into Undercity,” but the card prints only two paragraphs. Both cases
/// need the actual trigger's text on the stack.
fn needs_trigger_text(shape: Shape, ability: &vellum_engine::card::Ability) -> bool {
    ability.room_of().is_some()
        || ability.trigger().is_some_and(|trigger| {
            matches!(shape, Shape::Designation(_)) || trigger.event == TriggerEvent::Reflexive
        })
}

/// A storm trigger copies the spell once per spell cast before it.
fn is_storm(ability: &vellum_card::Ability) -> bool {
    matches!(
        ability.body(),
        Behavior::Data(Effect::CopySpell {
            count: Amount::SpellsCastBefore,
            ..
        })
    )
}

/// The N of a crew or saddle ability. Another ability may have a cost measured in total power, whose
/// words say so.
fn mount_power(ability: &vellum_card::Ability) -> Option<u8> {
    match ability.cost().measure() {
        Some(Measure::TotalPower(power))
            if ability.is_crew() || ability.saddle_value().is_some() =>
        {
            Some(power)
        }
        _ => None,
    }
}

/// [`stack_item`] for a spell known to have been cast for a flashback cost or not, as its
/// cast said.
pub(super) fn stack_item_cast<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    flashback: bool,
    repeated: Option<u64>,
    words: Words,
) -> StackItem {
    let targets = stack_targets(obs, e);
    let source = e.object().map(|r| ObjectId(r.slot.num()));
    if let Some(spell) = e.spell() {
        return StackItem::Spell {
            slot: source.expect("a spell's card"),
            targets,
            x: spell_x(t, obs, e),
            paid: paid_costs(t, e, flashback, || squad_paid(obs, spell.slot, repeated)),
            taps_to_pay: vellum_engine::waterbends(obs.shown(), t, e).then_some(true),
            count: e.batch.count(),
        };
    }
    let def = t.def(e.card());
    let (door, up, id) = door_with(t, e);
    let face = def.face(up);
    let (index, granted, (triggered, nth), ability) = if let Some(id) = id {
        let (index, list, granted) = match id {
            FaceAbility::Own(i) => (i.get(), face.abilities, false),
            FaceAbility::Grant(i) => (i.get(), face.grants, true),
        };
        (index, granted, ability_order(list, index), face.ability(id))
    } else {
        let vellum_engine::state::StackItem::Triggered { of, .. } = e.item else {
            unreachable!("a casting option creates a triggered ability")
        };
        let ability = of.ability.of_face(face);
        (of.ability.number(), false, (true, 0), ability)
    };
    let (chapter, chapters) = chapter_numbers(e, face, ability).unzip();
    // Both Mobilize triggers use the keyword and count
    // (G-0349Izc0U 3:24.0 and 3:32.5).
    let text = if let Some(FaceAbility::Own(index)) = id
        && let Some(label) = vellum_card_text::mobilize_trigger_label(face, index)
    {
        Some(label)
    } else if let Some(label) = backup_label(e, ability) {
        Some(label)
    } else if let Some(label) = vellum_card_text::outlast_label(ability) {
        Some(label)
    } else if chapter.is_some() || needs_trigger_text(def.shape, ability) {
        // A chapter's badge has its number, so its plate drops it; a room keeps its name.
        let mut text = vellum_card_text::render_ability_of_read(def, up, ability, &words);
        let symbols = chapter
            .and(text.split_once(" — "))
            .map(|(s, _)| s.len() + " — ".len());
        text.drain(..symbols.unwrap_or(0));
        Some(text)
    } else if let Some(id) = id {
        super::exchanged_text::on_the_stack(t, obs, e, (up, id), &words)
            .or_else(|| super::rules_text::unprinted_read(t, e.card(), up, id, &words))
    } else {
        Some(vellum_card_text::render_ability_read(ability, &words))
    };
    let crew = mount_power(ability);
    // The crew ability on Arena's stack shows just its keyword and cost (UrGalw_f35w 57:11.5),
    // station's only "Station" (`lD1ugQMKlDo 1:04:13.0`, `T3rHEyTB-xw 5:20.7`), and the storm
    // trigger's only "Storm" (`3SEgIYXJgdQ 44:47.5`, `G-0349Izc0U 11:59.0`).
    let text = if (crew.is_some() && !granted) || ability.is_station() || is_storm(ability) {
        Some(vellum_card_text::render_ability_read(ability, &words))
    } else {
        text
    };
    // Exalted's and battle cry's plates say only their keyword, "Exalted"
    // (`krskVfn2v5Q 32:38.0`, `IACoyoys7w8 21:19.0`) and "Battle cry" (`3sEoP_s4DQE 57:20.5`).
    // Flanking, bushido and frenzy, not in the recordings, follow them.
    // Equipment triggers likewise read "For Mirrodin!" (UrGalw_f35w 39:07.0) or
    // "Living weapon" (0VsYGs88NXA 18:30.5), without the reminder.
    // Firebending's says "Firebending 2" (`Z7v8MeRXmR0 9:25.5`).
    let text = vellum_card_text::trigger_keyword_label(ability, &words).or(text);
    let counters = vellum_engine::sacrifice_x(obs.shown(), e, ability)
        .map(vellum_engine::UnsignedNumber::to_u64);
    let text = ability_x_text(def, e, ability, &words, text, counters);
    let rules = || vellum_card_text::render_ability_of_read(def, up, ability, &words);
    let text = activation_text(ability, triggered, e.activation_spent(), text, rules);
    let counted = squad_text(e, ability).or_else(|| replicate_text(def, e.face(), ability));
    let (source, name, title, text) = earthbend_plate(t, obs, e).map_or_else(
        || (source, ability_name(t, obs, e), None, text),
        |(land, name, words)| (land, name, Some("Earthbend".to_owned()), Some(words)),
    );
    let (speed, (title, text)) = inherent_plate(t, obs, e, &name, (title, text));
    let controller = side(obs, e.controller());
    let text = counted.or_else(|| plate_text(t, obs, e, face)).or(text);
    let activator = (!triggered && ability.is_for_others()).then_some(controller);
    let text = activator_text(obs, activator, text, rules);
    StackItem::Ability {
        source,
        ability: index,
        granted,
        name,
        triggered,
        taps_to_pay: matches!(
            ability.cost().measure(),
            Some(Measure::ForGeneric(_) | Measure::ForGenericX)
        )
        .then_some(true),
        chapter,
        chapters,
        crew,
        related_object: related_trigger_object(obs, e, ability),
        door,
        cycling: ability.is_cycling(),
        firebending: ability.is_firebending(),
        station: ability.is_station(),
        speed,
        nth,
        text,
        title,
        controller,
        targets,
        x: counters.unwrap_or_else(|| named_x(e, ability)),
        count: e.batch.count(),
    }
}

/// Arena adds "(Double strike)" below "Backup 1" when the target is announced
/// (`UrGalw_f35w` 59:59.83–1:00:00.17). Only another creature gains the keywords
/// ([CR 702.165a](https://yawgatog.com/resources/magic-rules/#R702165a)): "If that's another
/// creature, it also gains the non-backup abilities of this creature printed below this one
/// until end of turn." Compare the objects including their incarnations.
fn backup_label<L: Layout>(
    entry: &StackEntry<L>,
    ability: &vellum_card::Ability,
) -> Option<String> {
    let (count, grants) = ability.as_backup()?;
    let target = entry.targets.as_slice().first()?.as_object()?;
    if entry.source() == Some(target) {
        return None;
    }
    let mut keywords = vellum_card::Keywords::NONE;
    for grant in grants {
        if let vellum_card::Modification::AddKeywords(added) = grant {
            keywords = keywords.union(*added);
        }
    }
    if keywords.is_empty() {
        return None;
    }
    let names = vellum_card_text::render_keywords(keywords).join(", ");
    Some(format!("Backup {count}\n({names})"))
}

/// The title and words of speed's inherent ability on the stack. No card prints it, so they are
/// those of Arena's card for it (`4KQXE9AfCUs` 24:38.5).
const SPEED_TITLE: &str = "Start Your Engines!";
const SPEED_TEXT: &str = "Whenever one or more opponents lose life during your turn, if your speed is less than 4, \
                          increase your speed by 1. This ability triggers only once each turn.";

/// Inherent abilities supply their own title and text. The speed trigger also
/// shows the speed its controller will reach.
fn inherent_plate<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    name: &str,
    plate: (Option<String>, Option<String>),
) -> (Option<u8>, (Option<String>, Option<String>)) {
    if let Some(rules) = radiation_text(t, e.card()) {
        return (None, (Some(name.to_owned()), Some(rules.to_owned())));
    }
    if t.speed_card::<L>() != Some(e.card()) {
        return (None, plate);
    }
    let speed = obs.shown().speed(e.controller()).saturating_add(1).min(4);
    let said = (Some(SPEED_TITLE.to_owned()), Some(SPEED_TEXT.to_owned()));
    (Some(speed), said)
}

/// The same ability appears in the trigger order and on the stack. No card prints
/// its text, so both places address the player who has the counters ([CR 729.1]):
/// “For each nonland card milled this way, that player loses 1 life and removes
/// one rad counter from themselves.”
///
/// [CR 729.1]: https://yawgatog.com/resources/magic-rules/#R7291
pub(super) fn radiation_text(t: &GameTable, card: impl CardId) -> Option<&'static str> {
    (t.can(Capability::Radiation) && t.radiation_card() == Some(card)).then_some(
        "At the beginning of your precombat main phase, if you have one or more rad counters, \
         mill that many cards. For each nonland card milled this way, you lose 1 life and \
         remove one rad counter from yourself.",
    )
}

/// The number of the chapter that `ability` of `face` triggered for, and the final chapter number
/// of its Saga. `None` when it is no chapter ability.
///
/// ([CR 715.2d]): “A Saga’s final chapter number is the greatest value among chapter abilities it
/// has. If a Saga somehow has no chapter abilities, its final chapter number is 0.” `face` is the
/// Saga as it triggered, wherever it is now.
///
/// [CR 715.2d]: https://yawgatog.com/resources/magic-rules/#R7152d
fn chapter_numbers<L: Layout>(
    e: &StackEntry<L>,
    face: &vellum_engine::card::Face,
    ability: &vellum_engine::card::Ability,
) -> Option<(u8, u8)> {
    let (first, last) = ability.chapter_numbers()?;
    let number = u8::try_from(e.info()?.amount.to_u64()).ok()?;
    if !(first..=last).contains(&number) {
        return None;
    }
    let all = face
        .abilities
        .iter()
        .filter_map(vellum_engine::card::Ability::chapter_numbers);
    Some((number, all.map(|(_, last)| last).fold(last, u8::max)))
}

/// Under [CR 113.7](https://yawgatog.com/resources/magic-rules/#R1137), "The source of an
/// ability is the object that generated it." A granted ability shows the recipient's face
/// on the stack, just as granted suspend shows the exiled card. Keep the definition's name
/// if the source has left or is hidden.
fn ability_name<L: Layout>(t: &GameTable, obs: Observation<'_, L>, e: &StackEntry<L>) -> String {
    let def = t.def(e.card());
    let given = (def.shape == Shape::Inherent
        || matches!(e.ability(), Some(FaceAbility::Grant(_))))
    .then(|| e.source().filter(|&source| obs.shown().is_current(source)))
    .flatten()
    .and_then(|source| name(t, obs, source.slot));
    given
        .unwrap_or_else(|| def.face_name(door_with(t, e).1))
        .to_owned()
}

/// The door of a Room that has the ability `e`, the face whose printed text says it, and the
/// ability on that face. With both doors unlocked the Room's face lists the abilities of both
/// halves, the left one's first, and each is printed on its own half. For any other source, the
/// face up and the ability as the entry names them.
fn door_with<L: Layout>(
    t: &GameTable,
    e: &StackEntry<L>,
) -> (Option<DoorSide>, FaceIx, Option<FaceAbility>) {
    let (def, up, id) = (t.def(e.card()), e.face(), e.ability());
    let Some(FaceAbility::Own(index)) = id.filter(|_| def.shape == Shape::Room) else {
        return (None, up, id);
    };
    let left = u8::try_from(def.front().abilities.len()).expect("a face of a few abilities");
    let (door, index) = match up {
        FaceIx::FUSED if index.get() >= left => (Door::Right, index.get() - left),
        FaceIx::BACK => (Door::Right, index.get()),
        _ => (Door::Left, index.get()),
    };
    (
        Some(door.into()),
        door.face(),
        Some(FaceAbility::own(index)),
    )
}

/// The Vehicle or Mount that the triggering creature helped crew or saddle.
fn related_trigger_object<L: Layout>(
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    ability: &vellum_engine::card::Ability,
) -> Option<ObjectId> {
    match ability.trigger().map(|trigger| trigger.event) {
        Some(TriggerEvent::Acts(acts)) if acts.has(Act::Crews) || acts.has(Act::Saddles) => e
            .info()
            .and_then(|info| info.object)
            .filter(|&object| obs.shown().is_current(object))
            .map(|object| ObjectId(object.slot.num())),
        _ => None,
    }
}

/// Names the player who put a shared ability on the stack.
fn activator_text<L: Layout>(
    obs: Observation<'_, L>,
    activator: Option<super::Side>,
    text: Option<String>,
    rules: impl FnOnce() -> String,
) -> Option<String> {
    use vellum_messages::Msg;

    let Some(activator) = activator else {
        return text;
    };
    let who = if activator == super::Side::YOU {
        Msg::hud_notices_you()
    } else if obs.shown().seated().count() == 2 {
        Msg::hud_notices_opponent()
    } else {
        Msg::hud_shortcut_seat(i64::try_from(activator.index()).unwrap_or(i64::MAX))
    };
    let by = crate::english().format(&Msg::hud_stack_activated_by(who));
    let rules = text.unwrap_or_else(rules);
    Some(format!("{by}\n{rules}"))
}

/// Keep the colors spent with the ability that cares about them.
/// CR 602.2b: “The remainder of the process for activating an ability is
/// identical to the process for casting a spell listed in rules 601.2b–i.”
fn activation_text(
    ability: &vellum_card::Ability,
    triggered: bool,
    mask: u8,
    text: Option<String>,
    rules: impl FnOnce() -> String,
) -> Option<String> {
    if triggered || !ability.reads_activation_colors() {
        return text;
    }
    let symbols: String = ["{W}", "{U}", "{B}", "{R}", "{G}"]
        .into_iter()
        .enumerate()
        .filter_map(|(i, symbol)| (mask & (1 << i) != 0).then_some(symbol))
        .collect();
    let label = if symbols.is_empty() {
        vellum_messages::Msg::hud_inspector_no_colors_spent()
    } else {
        vellum_messages::Msg::hud_inspector_spent(symbols)
    };
    let rules = text.unwrap_or_else(rules);
    Some(format!("{rules}\n{}", crate::english().format(&label)))
}

/// A cycling trigger names the X paid for its cycling cost (`uzg_P976qhc` 31:11.5).
/// An enters trigger that reads the spell's X shows that value even when it is zero
/// (`iRr-GeSF0lI` 49:13.5, `MnhyzykajXw` 32:44.0).
fn ability_x_text<L: Layout>(
    def: &vellum_engine::card::CardDef,
    e: &StackEntry<L>,
    ability: &vellum_engine::card::Ability,
    words: &vellum_card::words::Words,
    text: Option<String>,
    counters: Option<u64>,
) -> Option<String> {
    let x = counters.unwrap_or_else(|| e.x.to_u64());
    let separator = match ability.trigger().map(|trigger| trigger.event) {
        None if counters.is_some() => '\n',
        Some(TriggerEvent::Cycles) if x != 0 => ' ',
        Some(
            TriggerEvent::Enters
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersUntapped,
        ) => {
            let mut reads_x = false;
            ability
                .walk(&mut |node| reads_x |= matches!(node, vellum_card::Node::Amount(Amount::X)));
            if !reads_x {
                return text;
            }
            '\n'
        }
        _ => return text,
    };
    let rules = text
        .unwrap_or_else(|| vellum_card_text::render_ability_of_read(def, e.face(), ability, words));
    Some(format!("X={x}{separator}{rules}"))
}

/// Arena's replicate ability shows the printed keyword and cost (`yvNZVakbnrQ 46:04.5`).
fn replicate_text(
    def: &vellum_engine::card::CardDef,
    face_ix: vellum_engine::card::FaceIx,
    ability: &vellum_engine::card::Ability,
) -> Option<String> {
    if !ability.is_replicate() {
        return None;
    }
    def.face(face_ix)
        .casting
        .iter()
        .copied()
        .find_map(|option| match option {
            CastingOption::Replicate { .. } | CastingOption::OptionalSacrificeMany { .. } => {
                vellum_card_text::render_casting_option(def, face_ix, option)
            }
            _ => None,
        })
}

/// The words an entry shows in place of its whole ability's: warp's, those of a keyword that
/// triggers on its cast, or those of the modes chosen for a modal ability.
fn plate_text<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
    face: &vellum_engine::card::Face,
) -> Option<String> {
    let on_cast = || {
        let vellum_engine::state::StackItem::Triggered { of, .. } = e.item else {
            return None;
        };
        super::keyword_line::cast_trigger(t, t.def(e.card()), e.face(), of.ability)
    };
    warp_trigger_text(t, e, face)
        .or_else(on_cast)
        .or_else(|| super::rules_text::entry_modes_text(t, obs, e))
}

/// Arena uses warp's reminder words for its delayed trigger (`EyXrltZ1IBE` 5:48).
fn warp_trigger_text<L: Layout>(
    t: &GameTable,
    e: &StackEntry<L>,
    face: &vellum_engine::card::Face,
) -> Option<String> {
    let vellum_engine::state::StackItem::Triggered { of, info } = e.item else {
        return None;
    };
    let printed = || {
        face.casting.iter().enumerate().any(|(index, option)| {
            matches!(option, CastingOption::Warp { .. })
                && u8::try_from(index).is_ok_and(|index| {
                    of.ability
                        == vellum_engine::state::TriggeredAbility::from_casting(CastingIx::new(
                            index,
                        ))
                })
        })
    };
    if of.ability == vellum_engine::state::TriggeredAbility::exiled_spell_return() {
        return Some(
            "Return this card to your hand at the beginning of the next end step.".to_owned(),
        );
    }
    if of.ability.is_given_rebound() {
        return Some(
            "At the beginning of your next upkeep, you may cast this card from exile without \
             paying its mana cost."
                .to_owned(),
        );
    }
    if of.ability.is_myriad_exile() {
        // The words of myriad's reminder text. The card that has it may print none.
        return Some("Exile the tokens at end of combat.".to_owned());
    }
    if of.ability.is_given_blitz() {
        // The words of blitz's reminder text, since the card's own text has no blitz.
        return Some("Sacrifice this at the beginning of the next end step.".to_owned());
    }
    if of.ability.is_mobilize_sacrifice() {
        return Some("Sacrifice them at the beginning of the next end step.".to_owned());
    }
    if of.ability.is_given_miracle() {
        // The words of miracle's reminder text, since the card's own text has no miracle.
        let number = u8::try_from(info.amount.to_u64()).ok();
        let cost = number.and_then(|number| {
            let grant = t.keyed_grants().get(number)?;
            if grant.keyword == vellum_card::GrantedKeyword::Miracle {
                Some(grant.cost)
            } else if let vellum_card::GrantedKeyword::MiracleReduced(less) = grant.keyword {
                let face = t.def(of.card).face(of.face);
                face.has_mana_cost
                    .then(|| vellum_card::reduced_mana_cost(face.cost, less))
            } else {
                None
            }
        });
        return Some(match cost {
            Some(cost) => format!(
                "You may cast this card for its miracle cost ({}).",
                super::candidates::mana_text(cost)
            ),
            None => "You may cast this card for its miracle cost.".to_owned(),
        });
    }
    if of.ability.is_given_madness() {
        // The words of madness's reminder text, since the card's own text has no madness.
        return Some(
            "Cast this card for its madness cost or put it into your graveyard.".to_owned(),
        );
    }
    (of.ability.is_given_warp() || printed()).then(|| "Exile this at the beginning of the next end step. You may cast it from exile on a later turn.".to_owned())
}

/// The return names the land as it last appeared on the battlefield. A token may have
/// ceased to exist, or a card moved on again. Only point to the object the trigger carries,
/// never to a new occupant of its slot.
pub(super) fn earthbent_land<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
) -> Option<(Option<ObjectId>, &'static str)> {
    let vellum_engine::state::StackItem::Triggered { of, info } = e.item else {
        return None;
    };
    if !of.ability.is_earthbend() {
        return None;
    }
    let current = info.object.filter(|&land| obs.shown().is_current(land));
    let kept = u32::try_from(info.amount.to_u64()).ok()?;
    let land = t
        .name_kept_as(kept)
        .or_else(|| name(t, obs, current?.slot))?;
    Some((current.map(|land| ObjectId(land.slot.num())), land))
}

/// Earthbend's delayed ability, shown as MTG Arena shows it: over the picture of the land it
/// returns ([`earthbent_land`]), which it names as its source, under the title "Earthbend" and
/// with Arena's words for it (`IACoyoys7w8` 6:55.0, `IEXcjBn3BXk` 57:07.5, `Z7v8MeRXmR0` 8:29). Arena names the controller where these words
/// say "Opponent". `None` for every other entry.
fn earthbend_plate<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    e: &StackEntry<L>,
) -> Option<(Option<ObjectId>, String, String)> {
    let (source, land) = earthbent_land(t, obs, e)?;
    let whose = if side(obs, e.controller()) == super::Side::YOU {
        "your"
    } else {
        "Opponent's"
    };
    Some((
        source,
        land.to_owned(),
        format!(
            "When this dies or is exiled, return it to the battlefield tapped under {whose} control."
        ),
    ))
}
