//! A face's rules text: its paragraphs in Oracle's order, each on its own line.

mod anchors;
mod casting;
mod chapters;
mod cleave;
mod intrinsic;
mod merged;
mod printed_word;
mod single;
use crate::cost::CastingKind;
pub use anchors::render_anchor;
use casting::casting_line;
pub(super) use casting::dashed_cost;
pub use casting::render_given_up;
pub use chapters::render_chapter;
use intrinsic::{adds_lost_intrinsic_mana, intrinsic_line};
use merged::merged;
use printed_word::with_flavor_word;
#[cfg(test)]
pub(super) use single::render_worded;
pub use single::{
    render_ability, render_ability_of, render_ability_of_read, render_ability_read,
    render_activation_of, render_granted_ability,
};

use super::Ctx;
use super::abilities::{mode_of_shared, part_of_keyword, permissions_using};
use super::effects::says_nothing;
use super::words::{capitalized, keywords, list, mana_set, mana_text};
use crate::CastingIx;
use crate::ability::{Ability, AbilityKind};
use crate::characteristics::{Keywords, Types};
use crate::continuous::Governed;
use crate::cost::{CastingOption, Castings, Cost};
use crate::definition::{CardDef, Face, FaceIx};
use crate::effect::Objects;
use crate::effect::{Amount, Effect, Players};
use crate::ids::ZoneSet;
use crate::mana::{ManaColor, ManaSet};
use crate::trigger::Subject;
use crate::words::Words;

const OBJECT_COST_KEYWORDS: Keywords = Keywords::CONVOKE.union(Keywords::DELVE);
const SEPARATE_KEYWORD_LINES: Keywords = Keywords::DEVOID.union(Keywords::ASCEND);

/// A card's rules text in Oracle's style: each face's text ([`render_face`]), a blank line
/// between faces.
pub fn render(def: &CardDef) -> String {
    def.printed_face_ixs()
        .map(|face| render_face(def, face))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// One face's rules text, a paragraph to a line: its additional cost, the casting options
/// printed first (kicker, offspring, impending), its keyword abilities, its abilities in the
/// order the definition writes them, and the casting options printed last (overload,
/// evoke). A cleave spell's two texts are one paragraph, with the bracketed words. A Rust
/// body renders as "[custom ability]".
pub fn render_face(def: &CardDef, face: FaceIx) -> String {
    render_face_read(def, face, &Words::NONE)
}

/// [`render_face`] with the face's color words and subtypes read through `words`: the text of
/// an object whose text a text-changing effect changed ([CR 612.1]), as "protection from
/// red" reads "protection from blue" once "red" reads "blue".
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
pub fn render_face_read(def: &CardDef, face: FaceIx, words: &Words) -> String {
    render_face_with(def, face, words, None)
}

/// Text for a casting choice that omits a printed "rather than pay" paragraph, or the line of
/// the morph, megamorph or disguise that would cast the card face down.
/// The full printed face can be used when all of these alternative costs are shown.
pub fn render_cast_choice(
    def: &CardDef,
    face: FaceIx,
    costs: Castings,
    words: &Words,
) -> Option<String> {
    def.face(face)
        .casting
        .iter()
        .enumerate()
        .any(|(index, &option)| omitted_alternative(Some(costs), index, option))
        .then(|| render_face_with(def, face, words, Some(costs)))
}

fn omitted_alternative(costs: Option<Castings>, index: usize, option: CastingOption) -> bool {
    (matches!(
        option,
        CastingOption::Alternative { .. } | CastingOption::AlternativeFrom { .. }
    ) || option.face_down_cast().is_some())
        && costs.is_some_and(|costs| {
            !costs.contains(CastingIx::new(
                u8::try_from(index).expect("at most four options"),
            ))
        })
}

fn render_face_with(def: &CardDef, face: FaceIx, words: &Words, costs: Option<Castings>) -> String {
    if def.shape == crate::definition::Shape::Designation(crate::PlayerDesignation::CitysBlessing) {
        return "You have the city's blessing for the rest of the game.".to_owned();
    }
    let fuse = def.shape.has_fuse() && !face.is_face_down() && face != FaceIx::FUSED;
    let name = def.face_name(face);
    let face = def.face(face);
    let mut ctx = Ctx::of_face(face, name);
    ctx.words = *words;
    ctx.of_card(def);
    let combined = face.keywords.contains(OBJECT_COST_KEYWORDS);
    // Oracle places haste after the cast trigger on creatures whose other keyword is devoid.
    let trailing_haste = face.keywords == Keywords::DEVOID.union(Keywords::HASTE)
        && face.abilities.iter().any(|ability| {
            ability.trigger().is_some_and(|trigger| {
                trigger.event.is_cast() && matches!(trigger.subject, Subject::This)
            })
        });
    let (mut lines, keyword_line) =
        opening_paragraphs(&mut ctx, face, costs, combined, trailing_haste);
    let overloaded: Vec<usize> = face
        .casting
        .iter()
        .filter_map(|option| option.ability().map(crate::AbilityIx::index))
        .collect();
    let mut previous: Option<&Ability> = None;
    // The mana the mana abilities on the last line add between them.
    let mut mana: Option<ManaSet> = None;
    let (lost_bits, gained_bits) = intrinsic_mana_changes(face, words);
    // How many of the next abilities the last line already says.
    let mut said = 0;
    for (index, ability) in face.abilities.iter().enumerate() {
        if said > 0 {
            said -= 1;
            previous = Some(ability);
            continue;
        }
        if let Some((text, spoken)) = (ctx.attached_identity(&face.abilities[index..]))
            .or_else(|| ctx.attached_otherwise(&face.abilities[index..]))
        {
            lines.push(with_flavor_word(face, index, text));
            said = spoken - 1;
            mana = None;
            previous = Some(ability);
            continue;
        }
        if !(printed(ability) || ctx.whenever_cast_with_its_mana(ability))
            || overloaded.contains(&index)
            || combined && ability.forbids_spending_mana()
            || super::block_keywords::said_by_keywords(face, ability)
            || super::abilities::counters::said_by_counter_keyword(face, ability)
        {
            continue;
        }
        // Partner with's line says the trigger listed after it.
        if previous.is_some_and(super::abilities::says_the_next) {
            previous = Some(ability);
            continue;
        }
        if lost_bits != 0 && adds_lost_intrinsic_mana(ability, lost_bits) {
            if gained_bits != 0 {
                lines.push(intrinsic_line(&mut ctx, ability, gained_bits));
            }
            mana = None;
            previous = Some(ability);
            continue;
        }
        if let (Some(run), Some(before), Some(last)) = (mana, previous, lines.last_mut())
            && let Some(both) = one_mana_line(run, before, ability)
        {
            *last = format!("{}: Add {}.", ctx.cost_text(ability.cost()), mana_set(both));
            mana = Some(both);
            previous = Some(ability);
            continue;
        }
        mana = (ability.kind() == AbilityKind::Mana).then(|| ability.produces());
        if previous.is_some_and(|one| under_one_condition(&mut ctx, face, one, ability, &mut lines))
        {
            previous = Some(ability);
            continue;
        }
        let shared = previous
            .filter(|before| ability.shares_paragraph() || merged::joins_unmarked(before, ability));
        match (
            shared.and_then(|before| merged(&mut ctx, before, ability)),
            lines.last_mut(),
        ) {
            // The first of the two may begin with a flavor word, which begins them both.
            (Some(text), Some(last)) => *last = with_flavor_word(face, index - 1, text),
            (None, Some(last)) if shared.is_some() => {
                last.push(' ');
                last.push_str(&ctx.paragraph(ability));
            }
            _ => {
                let text = ctx.paragraph(ability);
                let text = cleave::bracketed(&mut ctx, face, index, text);
                lines.push(with_flavor_word(face, index, text));
            }
        }
        previous = Some(ability);
    }
    reorder_opening(face, keyword_line, &mut lines);
    append_closing_paragraphs(&mut ctx, face, &mut lines, combined || trailing_haste, fuse);
    lines.join("\n")
}

/// "This land enters tapped." comes before "Indestructible" on a land, as on the artifact
/// lands.
fn indestructible_after_entering(face: &Face, lines: &mut [String]) {
    if !face.types.contains(Types::LAND) || face.keywords != Keywords::INDESTRUCTIBLE {
        return;
    }
    if let Some(at) = lines.iter().position(|line| line == "Indestructible")
        && lines
            .get(at + 1)
            .is_some_and(|next| next.starts_with("This ") && next.ends_with(" enters tapped."))
    {
        lines.swap(at, at + 1);
    }
}

/// The paragraphs Oracle text prints in another order than the definition gives them.
fn reorder_opening(face: &Face, keyword_line: Option<usize>, lines: &mut [String]) {
    indestructible_after_entering(face, lines);
    partner_before_keywords(keyword_line, lines);
    casting_changes_above_keywords(face, keyword_line, lines);
    cost_before_keywords(face, lines);
}

/// "Partner with [name]" comes before the keyword line.
fn partner_before_keywords(keyword_line: Option<usize>, lines: &mut [String]) {
    if let Some(at) = keyword_line
        && lines
            .get(at + 1)
            .is_some_and(|next| next.starts_with("Partner with "))
    {
        lines.swap(at, at + 1);
    }
}

/// "This spell costs {1} less to cast for each creature card in your graveyard." comes before
/// "Flying". "Flash" stays first.
fn cost_before_keywords(face: &Face, lines: &mut [String]) {
    let keywords = keywords(face.keywords);
    if keywords.is_empty() || face.keywords.contains(Keywords::FLASH) {
        return;
    }
    if lines.len() > 1
        && lines[0] == capitalized(&keywords.join(", "))
        && lines[1].contains("This spell costs ")
        && lines[1].contains(" less to cast for each ")
    {
        lines.swap(0, 1);
    }
}

/// Rewrites the last paragraph, which says `before`, to say `ability` too, when both hold
/// under one condition ([`Ctx::conditional_layer_and_rule`]). The ability word stays in front.
fn under_one_condition(
    ctx: &mut Ctx,
    face: &Face,
    before: &Ability,
    ability: &Ability,
    lines: &mut [String],
) -> bool {
    if merged::continues_paragraph(ctx, before, ability, lines) {
        return true;
    }
    let at = face.abilities.iter().position(|a| std::ptr::eq(a, before));
    let (Some(at), Some(last)) = (at, lines.last_mut()) else {
        return false;
    };
    let Some(both) = ctx.conditional_layer_and_rule(before, ability) else {
        return false;
    };
    *last = with_flavor_word(face, at, both);
    true
}

/// The keywords a Saga creature prints after its chapters: all but those that say how it is
/// cast, which are flash and the ones that help pay its cost.
fn keywords_after_chapters(face: &Face) -> Keywords {
    let saga_creature = face.types.contains(Types::CREATURE)
        && face.abilities.iter().any(|a| a.chapter_numbers().is_some());
    if saga_creature {
        (face.keywords)
            .minus(OBJECT_COST_KEYWORDS)
            .minus(Keywords::FLASH)
    } else {
        Keywords::NONE
    }
}

/// The rules text before the face's numbered abilities, in Oracle order.
fn opening_paragraphs(
    ctx: &mut Ctx,
    face: &Face,
    costs: Option<Castings>,
    combined: bool,
    trailing_haste: bool,
) -> (Vec<String>, Option<usize>) {
    let mut lines = Vec::new();
    let mut keyword_line = None;
    if let Some(condition) = face.cast_condition {
        lines.push(if face.cast_condition_of_flashback {
            let condition = ctx.condition(*condition);
            format!("This card has flashback only if {condition}.")
        } else {
            ctx.cast_restriction(*condition)
        });
    }
    if let Some(condition) = face.flash_if {
        lines.push(ctx.flash_permission(*condition));
    }
    // A spell with no mana cost to show its colors says them: "Awaken the Maelstrom is all
    // colors."
    if !face.has_mana_cost
        && face.colors == crate::Colors::ALL
        && face.types.intersects(Types::INSTANT.union(Types::SORCERY))
    {
        lines.push(format!("{} is all colors.", face.name));
    }
    if face.keywords.contains(Keywords::DEVOID) {
        lines.push("Devoid (This card has no color.)".to_owned());
    }
    // Gift is the first line, before an additional cost (Sazacap's Brew).
    lines.extend(ctx.gift_line(face));
    if !face.additional_cost.is_empty() {
        let actions = ctx.cost_actions(Cost::of_parts(face.additional_cost));
        let reminder = super::costs::blight_reminder(face.additional_cost)
            .map_or_else(String::new, |reminder| format!(" {reminder}"));
        lines.push(format!(
            "As an additional cost to cast this spell, {}.{reminder}",
            list(&actions, "and")
        ));
    }
    let mut kickers = face.casting.iter().filter_map(|&option| {
        if let CastingOption::Kicker { cost, .. } = option {
            Some(cost)
        } else {
            None
        }
    });
    let dual_kicker = match (kickers.next(), kickers.next()) {
        (Some(first), Some(second)) => Some((first, second)),
        _ => None,
    };
    let mut kicker_emitted = false;
    for (index, &option) in face.casting.iter().enumerate() {
        if face.casts_disturbed() {
            break;
        }
        if matches!(option, CastingOption::Kicker { .. })
            && let Some((first, second)) = dual_kicker
        {
            if !kicker_emitted {
                lines.push(format!(
                    "Kicker {} and/or {}",
                    mana_text(first),
                    mana_text(second)
                ));
                kicker_emitted = true;
            }
            continue;
        }
        if !omitted_alternative(costs, index, option)
            && let Some(line) = casting_line(ctx, face.types, option, true)
        {
            lines.push(line);
        }
    }
    if combined {
        lines.extend(
            face.abilities
                .iter()
                .filter(|a| a.forbids_spending_mana())
                .map(|a| ctx.paragraph(a)),
        );
        lines.push("Convoke, delve".to_owned());
    } else if !trailing_haste {
        let later = keywords_after_chapters(face);
        let shown = ctx
            .words
            .landwalk(face.keywords.minus(SEPARATE_KEYWORD_LINES).minus(later));
        push_keywords(&mut lines, shown);
        if !shown.minus(Keywords::FLASH).is_empty() {
            keyword_line = Some(lines.len() - 1);
        }
    }
    if face.keywords.contains(Keywords::ASCEND) {
        lines.push("Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)".to_owned());
    }
    (lines, keyword_line)
}

/// The intrinsic mana of its basic land types that the face has lost to a text change, and
/// what it has gained.
fn intrinsic_mana_changes(face: &Face, words: &Words) -> (u8, u8) {
    let printed_basics =
        crate::characteristics::BasicLandTypes::of(face.subtypes.read(&Words::NONE));
    let read_basics = crate::characteristics::BasicLandTypes::of(face.subtypes.read(words));
    (
        printed_basics.minus(read_basics).mana().intrinsic_mana(),
        read_basics.minus(printed_basics).mana().intrinsic_mana(),
    )
}

/// Cards print what changes casting them above their keyword line: "This spell costs {1} less
/// to cast if you attacked this turn." and "This spell can't be countered." come before
/// "Flying". Those abilities are the face's first, one line each.
fn casting_changes_above_keywords(face: &Face, keyword_line: Option<usize>, lines: &mut [String]) {
    let changes = (face.abilities.iter())
        .take_while(|ability| {
            ability.rule().is_some_and(|rule| {
                matches!(rule.what, Governed::SpellCosts { .. })
                    && ability.zones() == ZoneSet::STACK
                    || matches!(rule.what, Governed::Counter(Objects::This))
            })
        })
        .count();
    if let Some(at) = keyword_line
        && changes > 0
        && at + changes < lines.len()
    {
        lines[at..=at + changes].rotate_left(1);
    }
}

/// The rules text after the face's numbered abilities, in Oracle order.
fn append_closing_paragraphs(
    ctx: &mut Ctx,
    face: &Face,
    lines: &mut Vec<String>,
    trailing_keywords: bool,
    fuse: bool,
) {
    // A back face cast with disturb lists its front's options, which only the front prints.
    let printed = if face.casts_disturbed() {
        &[][..]
    } else {
        face.casting
    };
    let plain_graveyard = |option: &CastingOption| {
        matches!(
            option,
            CastingOption::FromGraveyard {
                only_if: None,
                parts: [],
                enters_with: None
            }
        )
    };
    let both = printed.iter().any(plain_graveyard)
        && printed
            .iter()
            .any(|option| matches!(option, CastingOption::FromExile));
    for &option in printed {
        if both && plain_graveyard(&option) {
            lines.push("You may cast this card from your graveyard or from exile.".to_owned());
            continue;
        }
        if both && matches!(option, CastingOption::FromExile) {
            continue;
        }
        if let Some(line) = casting_line(ctx, face.types, option, false) {
            lines.push(line);
        }
        // The line of an option that opens the text, as bestow's, has its permission here too.
        lines.extend(permissions_using(face, option));
    }
    for ability in face.abilities.iter().filter(|a| escapes_with(a)) {
        lines.push(ctx.paragraph(ability));
    }
    let trailing = if trailing_keywords {
        face.keywords.minus(OBJECT_COST_KEYWORDS)
    } else {
        keywords_after_chapters(face)
    };
    let rest = trailing.minus(SEPARATE_KEYWORD_LINES);
    push_keywords(lines, ctx.words.landwalk(rest));
    if fuse {
        lines.push("Fuse".to_owned());
    }
}

fn push_keywords(lines: &mut Vec<String>, flags: Keywords) {
    let mut keywords = keywords(flags);
    if keywords.first().is_some_and(|k| k == "flash") {
        keywords.remove(0);
        lines.push("Flash".to_owned());
    }
    if !keywords.is_empty() {
        lines.push(capitalized(&keywords.join(", ")));
    }
}

/// The line of [`Ability::MAYHEM_LAND`] with its reminder text, which says its condition.
pub(super) const MAYHEM_LAND: &str = "Mayhem (You may play this card from your graveyard if you discarded \
                           it this turn. Timing rules still apply.)";

/// A card's permission to be cast or, as a land, played from the ability's zone.
pub(super) fn self_cast_line(ability: &Ability) -> Option<String> {
    if let Some((zone, option)) = ability.self_cast_using() {
        return Some(super::abilities::cast_self_using(zone, option));
    }
    let (verb, zone) = match ability.self_play_zone() {
        Some(zone) => ("play", zone),
        None => ("cast", ability.self_cast_zone()?),
    };
    let from = if zone == crate::Zone::Exile {
        "exile".to_owned()
    } else {
        format!("your {}", super::filters::zone_name(zone))
    };
    Some(format!("you may {verb} this card from {from}"))
}

/// One mode as it appears on the card when the player chooses it.
pub fn render_mode(
    def: &CardDef,
    face: FaceIx,
    modal: &crate::Modal,
    mode: &crate::Mode,
    words: &Words,
) -> String {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    ctx.of_card(def);
    let text = mode_of_shared(mode, modal.shared.is_some())
        .or_else(|| ctx.mode_draw_and_lose_life(mode))
        .or_else(|| {
            let trigger = (def.face(face).abilities.iter())
                .find(|ability| ability.modes().is_some_and(|m| std::ptr::eq(m, modal)))
                .and_then(crate::Ability::trigger);
            Ctx::mode_gives_the_spell(trigger, mode)
        })
        .unwrap_or_else(|| ctx.paragraph(&mode.ability()));
    mode_line(mode, modal.tiered, text)
}

/// A mode's name, its cost and its instructions. The named Tiered format includes the cost
/// even for {0}; a named mode of another spell has no cost to show.
fn mode_line(mode: &crate::Mode, tiered: bool, text: String) -> String {
    if let Some(label) = mode.label
        && !tiered
        && mode.cost.is_empty()
    {
        format!("{label} — {text}")
    } else if mode.pawprints != 0 {
        format!("{} — {text}", "{P}".repeat(usize::from(mode.pawprints)))
    } else if let Some(label) = mode.label {
        format!("{label} — {} — {text}", mana_text(mode.cost))
    } else if tiered {
        format!("{} — {text}", mana_text(mode.cost))
    } else if !mode.cost.is_empty() {
        format!("+ {} — {text}", mana_text(mode.cost))
    } else {
        text
    }
}

/// The rules text of a modal spell on the stack after its choices have been announced.
pub fn render_chosen_modes(
    def: &CardDef,
    face: FaceIx,
    modal: &crate::Modal,
    picks: crate::ModePicks,
    words: &Words,
) -> String {
    if modal.choose == crate::ModeCount::ONE
        && !modal.tiered
        && !modal.spree
        && !modal.repeat
        && modal.extra.is_none()
    {
        let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
        ctx.words = *words;
        ctx.of_card(def);
        return ctx.modal(modal, modal.chosen(picks));
    }
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    let shared = ctx.shared_paragraph(modal);
    (shared.into_iter())
        .chain(
            modal
                .chosen(picks)
                .map(|mode| render_mode(def, face, modal, mode, words)),
        )
        .collect::<Vec<_>>()
        .join("\n")
}

impl Ctx {
    fn mode_draw_and_lose_life(&mut self, mode: &crate::Mode) -> Option<String> {
        // A mode that draws cards and loses life states the subject of both instructions.
        let Effect::Sequence(
            [
                Effect::Draw {
                    player: drawer,
                    count: count @ Amount::Fixed(_),
                },
                Effect::LoseLife {
                    player: loser,
                    amount: amount @ Amount::Fixed(_),
                },
            ],
        ) = mode.effect
        else {
            return None;
        };
        let subject = match (drawer, loser) {
            (Players::You, Players::You) => None,
            _ if *drawer == crate::effect::build::target_player() && drawer == loser => {
                Some("Target player")
            }
            _ => return None,
        };
        let cards = self.count_of(*count, "card", "cards");
        let life = self.quantity(*amount, "life");
        Some(match subject {
            Some(subject) => format!("{subject} draws {cards} and loses {life}."),
            None => format!("You draw {cards} and you lose {life}."),
        })
    }

    /// "Choose one. If [a condition], choose [more] instead." ([`crate::ExtraModes`]).
    fn extra_modes(&mut self, modal: &crate::Modal, extra: &crate::ExtraModes) -> String {
        let count = super::words::number(modal.choose.min);
        let condition = self.condition(extra.condition);
        let max_word = if modal.modes.len() == 2 && extra.max == 2 {
            "both".to_owned()
        } else {
            super::words::number(extra.max)
        };
        // With more than two modes, any number of them is "one or more".
        let any_number = extra.optional
            && count == "one"
            && modal.modes.len() > 2
            && usize::from(extra.max) == modal.modes.len();
        let choose = if modal.any_number_if_kicked() {
            "choose any number instead".to_owned()
        } else if any_number {
            "choose one or more instead".to_owned()
        } else if extra.optional {
            format!("you may choose {max_word} instead")
        } else {
            format!("choose {max_word} instead")
        };
        // A triggered ability's modes are chosen as it is put on the stack.
        // Whether you descended this turn can't stop being true, so no card says when.
        let descended = matches!(
            extra.condition,
            crate::Condition::Compare(Amount::Tally(_, crate::Tally::Descended, _), _, _)
        );
        let when = if self.trigger.is_some() || descended || modal.any_number_if_kicked() {
            ""
        } else {
            " as you cast this spell"
        };
        format!("Choose {count}. If {condition}{when}, {choose}.")
    }

    pub(super) fn modal(
        &mut self,
        modal: &crate::Modal,
        modes: impl IntoIterator<Item = &'static crate::Mode>,
    ) -> String {
        let count = super::words::number(modal.choose.min);
        if modal.choose.random
            && let Some(text) = self.random_tokens(modal)
        {
            return text;
        }
        let mut text = if modal.choose.random {
            "Choose one at random —".to_owned()
        } else if modal.choose.budget != 0 {
            format!(
                "Choose up to {} {{P}} worth of modes. You may choose the same mode more than once.",
                super::words::number(modal.choose.budget)
            )
        } else if modal.tiered {
            "Tiered".to_owned()
        } else if modal.spree {
            "Spree".to_owned()
        } else if let Some(&amount) = modal.choose.up_to
            && modal.extra.is_none()
        {
            if matches!(amount, Amount::Fixed(n) if usize::from(n) == modal.modes.len()) {
                "Choose any number —".to_owned()
            } else if let Amount::Fixed(n) = amount {
                format!("Choose up to {} —", super::words::number(n))
            } else if matches!(amount, Amount::Carried) {
                "Choose up to that many —".to_owned()
            } else {
                format!("Choose up to X, where X is {} —", self.amount(amount))
            }
        } else if modal.choose.unchosen {
            let when = if modal.choose.this_turn {
                " this turn"
            } else {
                ""
            };
            format!("Choose {count} that hasn't been chosen{when} —")
        } else if modal.choose.is_range() {
            // The two ranges `Malformed::ModeRange` admits: "one or both" of two modes and
            // "one or more" of more.
            let most = if modal.modes.len() == 2 {
                "both"
            } else {
                "more"
            };
            format!("Choose {count} or {most} —")
        } else if let Some(extra) = modal.extra {
            self.extra_modes(modal, extra)
        } else if modal.choose.or_none {
            format!("You may choose {count}.")
        } else if modal.repeat {
            format!("Choose {count}. You may choose the same mode more than once.")
        } else {
            format!("Choose {count} —")
        };
        if modal.choose.distinct_targets {
            text.push_str(" Each mode must target a different player.");
        }
        if modal.escalates() {
            text = format!(
                "Escalate {} (Pay this cost for each mode chosen beyond the first.)\n{text}",
                mana_text(modal.escalate)
            );
        }
        if let Some(shared) = self.shared_paragraph(modal) {
            text.push('\n');
            text.push_str(&shared);
        }
        // Spree's modes are printed with a plus sign before each cost instead of a bullet, and
        // modes chosen within a budget with their pawprints.
        let bullet = if modal.spree || modal.choose.budget != 0 {
            "\n"
        } else {
            "\n• "
        };
        let trigger = self.trigger;
        for mode in modes {
            text.push_str(bullet);
            let paragraph = mode_of_shared(mode, modal.shared.is_some())
                .or_else(|| self.mode_draw_and_lose_life(mode))
                .or_else(|| Self::mode_gives_the_spell(trigger, mode))
                .unwrap_or_else(|| self.paragraph_here(&mode.ability()));
            text.push_str(&mode_line(mode, modal.tiered, paragraph));
        }
        text
    }
}

/// The keyword line of casting option `option` of a face of `def`, as [`render_face`]
/// writes it, as "Morph {2}{W}{W}" or "Morph—Discard a card.": for a special action the
/// option allows later, as turning a face-down permanent face up for its morph cost, which
/// the face's printed text says only as that line. None for an option with no line, as fuse.
pub fn render_casting_option(def: &CardDef, face: FaceIx, option: CastingOption) -> Option<String> {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.of_card(def);
    let types = def.face(face).types;
    casting_line(&mut ctx, types, option, true)
        .or_else(|| casting_line(&mut ctx, types, option, false))
}

/// The keyword line of a face-down cast, "Morph {2}{W}{W}" or "Disguise—Discard a card.".
fn face_down_line(ctx: &mut Ctx, keyword: &str, cost: Cost) -> String {
    if cost.parts().is_empty() {
        format!("{keyword} {}", mana_text(cost.mana))
    } else {
        format!("{keyword}—{}.", capitalized(&ctx.cost_text(&cost)))
    }
}

/// `line`, a keyword with its cost, and the sentence that reduces the cost: "Disguise {5}{R}. This
/// cost is reduced by {1} for each instant and sorcery card in your graveyard."
fn reduced_line(ctx: &mut Ctx, line: &str, less: Amount) -> String {
    let line = line.trim_end_matches('.');
    let by = if let Amount::Count(objects) = less {
        format!("{{1}} for each {}", ctx.one_of_counted(*objects))
    } else {
        format!("{{X}}, where X is {}", ctx.amount(less))
    };
    format!("{line}. This cost is reduced by {by}.")
}

/// The mana two mana abilities add together, when Oracle text prints them as one: the same
/// cost, the same amount and no restriction, as "{T}: Add {W} or {U}." says either
/// ([CR 106.3](https://yawgatog.com/resources/magic-rules/#R1063)).
fn one_mana_line(run: ManaSet, before: &Ability, ability: &Ability) -> Option<ManaSet> {
    let plain = |a: &Ability| {
        a.kind() == AbilityKind::Mana
            && a.produces() != ManaSet::NONE
            && a.only_if_you_control().is_none()
            && a.spend().is_none()
            && a.after_mana().is_empty()
    };
    let produces = ability.produces();
    let colors = run.colors | produces.colors;
    // "{T}: Add {C}." stays a line of its own beside "{T}: Add one mana of any color.", which
    // doesn't say {C} ([`mana_set`]).
    let whole = ManaSet { colors, ..run };
    if ManaColor::ALL.iter().all(|&color| whole.includes(color)) {
        return None;
    }
    (plain(before)
        && plain(ability)
        && before.cost() == ability.cost()
        && run.amount == produces.amount)
        .then_some(ManaSet {
            colors,
            amount: produces.amount,
        })
}

/// "This creature escapes with a +1/+1 counter on it"
/// ([CR 702.138c](https://yawgatog.com/resources/magic-rules/#R702138c)): "An ability that
/// reads '[This permanent] escapes with [one or more of a kind of counter]' means 'If this
/// permanent escaped, it enters with [those counters]'" It is printed after the escape line.
fn escapes_with(ability: &Ability) -> bool {
    ability.condition() == Some(&crate::Condition::Paid(CastingKind::Escape))
        && matches!(
            ability.replacement(),
            Some(crate::Replacement {
                rewrite: crate::Rewrite::EntersWithCounters(..)
                    | crate::Rewrite::EntersWithChoiceOfCounters(_)
                    | crate::Rewrite::EntersWithCounterChoice { .. },
                ..
            })
        )
}

/// Whether an ability is printed as a paragraph of its own: not one a keyword line says
/// ([`part_of_keyword`]), a delayed ability an effect makes
/// ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)), the additional effect a shield
/// says ([`crate::Replacement::IF_PREVENTED`]), nor the spell ability
/// of a permanent spell, which says nothing.
fn printed(ability: &Ability) -> bool {
    // Rebound's delayed ability and enlist's reflexive trigger are each keyword's whole text.
    let delayed = ability.trigger().is_some_and(|trigger| trigger.delayed)
        && !ability.is_rebound()
        && !ability.is_enlist();
    let silent = ability.kind() == AbilityKind::Spell
        && says_nothing(ability.body())
        && ability.targets().is_empty()
        && ability.modes().is_none();
    // A Siege's intrinsic ability prints only its reminder text (see CR 310.12b).
    !(ability.is_escape()
        || escapes_with(ability)
        || ability.is_siege()
        || ability.is_miracle()
        || ability.is_foretell()
        || ability.is_madness()
        || ability.is_suspend_trigger()
        || part_of_keyword(ability)
        || delayed
        || ability.replacement() == Some(&crate::Replacement::IF_PREVENTED)
        || silent)
}
