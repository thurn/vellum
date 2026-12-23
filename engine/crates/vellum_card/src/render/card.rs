//! A face's rules text: its paragraphs in Oracle's order, each on its own line.

mod casting;
mod cleave;
use casting::casting_line;
pub(super) use casting::dashed_cost;

use super::Ctx;
use super::abilities::{mode_of_shared, part_of_keyword, permissions_using, sentences};
use super::effects::says_nothing;
use super::identity::ATTACHED_IDENTITY;
use super::words::{capitalized, keywords, list, mana_set, mana_text};
use crate::CastingIx;
use crate::ability::{Ability, AbilityKind, Behavior};
use crate::characteristics::{Keywords, Types};
use crate::cost::{CastingOption, Castings, Cost};
use crate::definition::{CardDef, Face, FaceIx};
use crate::effect::{Amount, Effect, Players};
use crate::mana::ManaSet;
use crate::trigger::{Subject, TriggerEvent};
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

/// Text for a casting choice that omits a printed "rather than pay" paragraph.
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
    matches!(option, CastingOption::Alternative { .. })
        && costs.is_some_and(|costs| {
            !costs.contains(CastingIx::new(
                u8::try_from(index).expect("at most five options"),
            ))
        })
}

/// The paragraph `text` of the face's ability at `index`, after its flavor word if it has one
/// (see CR 207.2d), as Tonberry's "Chef's Knife — During your turn, ...". A chapter ability's
/// word follows its chapter symbols: "I, II — Heavenly Strike — Tap ...".
fn with_flavor_word(face: &Face, index: usize, text: String) -> String {
    match face
        .flavor_words
        .iter()
        .find(|f| f.ability.index() == index)
    {
        Some(flavor) => match text.split_once(" — ") {
            Some((symbols, body)) if face.abilities[index].chapter_numbers().is_some() => {
                format!("{symbols} — {} — {body}", flavor.word)
            }
            _ => format!("{} — {text}", flavor.word),
        },
        None => text,
    }
}

/// Whether `ability` is the intrinsic "{T}: Add [mana]" of the basic land types in `lost_bits`,
/// which changes with the subtype ([CR 305.6]).
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
fn adds_lost_intrinsic_mana(ability: &Ability, lost_bits: u8) -> bool {
    ability.kind() == AbilityKind::Mana
        && ability.only_if_you_control().is_none()
        && ability.spend().is_none()
        && ability.produces().amount == 1
        && ability.produces().colors == lost_bits
}

/// The line of that ability for the types gained instead.
fn intrinsic_line(ctx: &mut Ctx, ability: &Ability, gained_bits: u8) -> String {
    let gained = ManaSet {
        colors: gained_bits,
        amount: 1,
    };
    format!(
        "{}: Add {}.",
        ctx.cost_text(ability.cost()),
        mana_set(gained)
    )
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
    ctx.meld = def.shape.meld_pair();
    let combined = face.keywords.contains(OBJECT_COST_KEYWORDS);
    // Oracle places haste after the cast trigger on creatures whose other keyword is devoid.
    let trailing_haste = face.keywords == Keywords::DEVOID.union(Keywords::HASTE)
        && face.abilities.iter().any(|ability| {
            ability.trigger().is_some_and(|trigger| {
                trigger.event.is_cast() && matches!(trigger.subject, Subject::This)
            })
        });
    let mut lines = opening_paragraphs(&mut ctx, face, costs, combined, trailing_haste);
    let overloaded: Vec<usize> = face
        .casting
        .iter()
        .filter_map(|option| option.ability().map(crate::AbilityIx::index))
        .collect();
    let mut previous: Option<&Ability> = None;
    // The mana the mana abilities on the last line add between them.
    let mut mana: Option<ManaSet> = None;
    let printed_basics =
        crate::characteristics::BasicLandTypes::of(face.subtypes.read(&Words::NONE));
    let read_basics = crate::characteristics::BasicLandTypes::of(face.subtypes.read(words));
    let lost_bits = printed_basics.minus(read_basics).mana().intrinsic_mana();
    let gained_bits = read_basics.minus(printed_basics).mana().intrinsic_mana();
    // How many of the next abilities the last line already says.
    let mut said = 0;
    for (index, ability) in face.abilities.iter().enumerate() {
        if said > 0 {
            said -= 1;
            previous = Some(ability);
            continue;
        }
        if let Some(text) = ctx.attached_identity(&face.abilities[index..]) {
            lines.push(with_flavor_word(face, index, text));
            said = ATTACHED_IDENTITY - 1;
            mana = None;
            previous = Some(ability);
            continue;
        }
        if !printed(ability)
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
        let shared = previous.filter(|_| ability.shares_paragraph());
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
    append_closing_paragraphs(&mut ctx, face, &mut lines, combined || trailing_haste, fuse);
    lines.join("\n")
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
) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(condition) = face.cast_condition {
        lines.push(ctx.cast_restriction(*condition));
    }
    if let Some(condition) = face.flash_if {
        lines.push(ctx.flash_permission(*condition));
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
        push_keywords(
            &mut lines,
            ctx.words
                .landwalk(face.keywords.minus(SEPARATE_KEYWORD_LINES).minus(later)),
        );
    }
    if face.keywords.contains(Keywords::ASCEND) {
        lines.push("Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)".to_owned());
    }
    lines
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
    for &option in printed {
        if let Some(line) = casting_line(ctx, face.types, option, false) {
            lines.push(line);
            lines.extend(permissions_using(face, option));
        }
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

/// One ability's rules text, for an ability with no card to read: it refers to itself as
/// "this spell" or "this permanent", and what it names by its place on a face (a delayed
/// or granted ability) renders as a marked placeholder.
pub fn render_ability(ability: &Ability) -> String {
    render_ability_read(ability, &Words::NONE)
}

/// [`render_ability`] with its color words and subtypes read through `words`.
pub fn render_ability_read(ability: &Ability, words: &Words) -> String {
    let mut ctx = Ctx::bare(ability.kind());
    ctx.words = *words;
    ctx.paragraph(ability)
}

/// An ability that `face` of `def` grants, as the object that has it reads. "This creature" in it
/// is that object, so only a name in it is the granting card's (see CR 201.5a).
pub fn render_granted_ability(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    words: &Words,
) -> String {
    let mut ctx = Ctx::bare(ability.kind());
    def.face_name(face).clone_into(&mut ctx.name);
    ctx.words = *words;
    ctx.paragraph(ability)
}

/// One ability of a face of `def` as its rules text, the way [`render_face`] writes it.
pub fn render_ability_of(def: &CardDef, face: FaceIx, ability: &Ability) -> String {
    render_ability_of_read(def, face, ability, &Words::NONE)
}

/// [`render_ability_of`] with its color words and subtypes read through `words` ([CR 612.1]).
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
pub fn render_ability_of_read(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    words: &Words,
) -> String {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    ctx.meld = def.shape.meld_pair();
    ctx.paragraph(ability)
}

/// An ability as printed on its face, with the mana a particular activation costs.
pub fn render_activation_of(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    words: &Words,
    mana: crate::ManaCost,
) -> String {
    render_ability_of_read(def, face, &ability.with_mana_cost(mana), words)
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
    ctx.meld = def.shape.meld_pair();
    let text = mode_of_shared(mode, modal.shared.is_some())
        .or_else(|| ctx.mode_draw_and_lose_life(mode))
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
        ctx.meld = def.shape.meld_pair();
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
                    player: Players::You,
                    count: count @ Amount::Fixed(_),
                },
                Effect::LoseLife {
                    player: Players::You,
                    amount: amount @ Amount::Fixed(_),
                },
            ],
        ) = mode.effect
        else {
            return None;
        };
        let cards = self.count_of(*count, "card", "cards");
        let life = self.quantity(*amount, "life");
        Some(format!("You draw {cards} and you lose {life}."))
    }

    pub(super) fn modal(
        &mut self,
        modal: &crate::Modal,
        modes: impl IntoIterator<Item = &'static crate::Mode>,
    ) -> String {
        let count = super::words::number(modal.choose.min);
        let mut text = if modal.choose.budget != 0 {
            format!(
                "Choose up to {} {{P}} worth of modes. You may choose the same mode more than once.",
                super::words::number(modal.choose.budget)
            )
        } else if modal.tiered {
            "Tiered".to_owned()
        } else if modal.spree {
            "Spree".to_owned()
        } else if let Some(&amount) = modal.choose.up_to {
            if let Amount::Fixed(n) = amount {
                format!("Choose up to {} —", super::words::number(n))
            } else {
                format!("Choose up to X, where X is {} —", self.amount(amount))
            }
        } else if modal.choose.unchosen {
            format!("Choose {count} that hasn't been chosen —")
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
            let condition = self.condition(extra.condition);
            let max_word = if modal.modes.len() == 2 && extra.max == 2 {
                "both".to_owned()
            } else {
                super::words::number(extra.max)
            };
            let choose = if extra.optional {
                format!("you may choose {max_word} instead")
            } else {
                format!("choose {max_word} instead")
            };
            format!("Choose {count}. If {condition} as you cast this spell, {choose}.")
        } else if modal.repeat {
            format!("Choose {count}. You may choose the same mode more than once.")
        } else {
            format!("Choose {count} —")
        };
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
        for mode in modes {
            text.push_str(bullet);
            let paragraph = mode_of_shared(mode, modal.shared.is_some())
                .or_else(|| self.mode_draw_and_lose_life(mode))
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
    ctx.meld = def.shape.meld_pair();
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
    (plain(before)
        && plain(ability)
        && before.cost() == ability.cost()
        && run.amount == produces.amount)
        .then_some(ManaSet {
            colors: run.colors | produces.colors,
            amount: produces.amount,
        })
}

/// Whether an ability is printed as a paragraph of its own: not one a keyword line says
/// ([`part_of_keyword`]), a delayed ability an effect makes
/// ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)), nor the spell ability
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
        || ability.is_siege()
        || ability.is_miracle()
        || ability.is_foretell()
        || ability.is_madness()
        || ability.is_suspend_trigger()
        || part_of_keyword(ability)
        || delayed
        || silent)
}

/// Two abilities printed as one paragraph: two triggered abilities of the object with one
/// effect, "Whenever this permanent enters or attacks, create two ...", or "enters tapped" and
/// "enters with counters", "This creature enters tapped with a stun counter on it."
/// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)).
fn merged(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    if before.rule().is_some() && ability.rule().is_some() {
        if let Some(text) = ctx.combat_only_with(before, ability) {
            return Some(text);
        }
        if let Some(text) = ctx.plays_from_zone(before, ability) {
            return Some(text);
        }
        let first = ctx.paragraph(before);
        let first = first.trim_end_matches('.');
        let second = super::words::uncapitalized(&ctx.paragraph(ability));
        // "Enchanted permanent doesn't untap ... and its activated abilities can't be activated."
        let second = match second.split_once("'s ") {
            Some((whose, rest))
                if super::words::uncapitalized(first).starts_with(&format!("{whose} ")) =>
            {
                format!("its {rest}")
            }
            _ => second,
        };
        return Some(format!("{first} and {second}"));
    }
    if let Some(text) = (ctx.layer_and_rule(before, ability))
        .or_else(|| ctx.enters_tapped_with_counters(before, ability))
        .or_else(|| ctx.chooses_then_may_pay_life(before, ability))
        .or_else(|| ctx.looks_then_chooses(before, ability))
    {
        return Some(text);
    }
    let (Some(first), Some(second)) = (before.trigger(), ability.trigger()) else {
        return None;
    };
    // Two triggers choosing among the same modes are one "Whenever this creature enters or
    // attacks, choose one —".
    let same_modes = match (before.modes(), ability.modes()) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    };
    let same_effect = match (before.body(), ability.body()) {
        (Behavior::Data(a), Behavior::Data(b)) => std::ptr::eq(a, b),
        (Behavior::Data(_), Behavior::Custom(_))
        | (Behavior::Custom(_), Behavior::Data(_) | Behavior::Custom(_)) => false,
    };
    let of_this = matches!(first.subject, Subject::This) && matches!(second.subject, Subject::This);
    let same_other = !of_this
        && matches!(
            (first.subject, second.subject),
            (Subject::Another(_), Subject::Another(_)) | (Subject::A(_), Subject::A(_))
        )
        && ctx.trigger_text(first).strip_suffix(&ctx.event_verb(first))
            == ctx
                .trigger_text(second)
                .strip_suffix(&ctx.event_verb(second));
    if !same_effect
        || !same_modes
        || before.targets() != ability.targets()
        || before.condition().is_some()
        || ability.condition().is_some()
    {
        return None;
    }
    // "When this enchantment enters and at the beginning of your upkeep, ..."
    let enters_and_later = first.is_this(TriggerEvent::Enters)
        && matches!(second.event, TriggerEvent::Draws(_) | TriggerEvent::Step(_));
    if !same_other && !enters_and_later && !of_this {
        return None;
    }
    ctx.begin(ability.targets(), ability.trigger());
    let of_this = of_this && !enters_and_later;
    let lead = if of_this {
        let word = if ctx.trigger_text(first).starts_with("whenever ")
            || ctx.trigger_text(second).starts_with("whenever ")
        {
            "whenever"
        } else {
            "when"
        };
        let (one, other) = (ctx.event_verb(first), ctx.event_verb(second));
        format!("{word} {} {one} or {other}", ctx.this)
    } else if same_other {
        format!("{} or {}", ctx.trigger_text(first), ctx.event_verb(second))
    } else {
        format!(
            "{} and {}",
            ctx.trigger_text(first),
            ctx.trigger_text(second)
        )
    };
    // The lead names the object, so the damage it deals is "it" that deals it: "When this
    // creature enters or leaves the battlefield, it deals 1 damage to target player".
    ctx.this_is_it = of_this
        && matches!(
            ability.body(),
            Behavior::Data(crate::Effect::DealDamage { .. })
        );
    if let Some(modal) = ability.modes() {
        return Some(ctx.modal_after(&lead, ability, modal));
    }
    let mut clauses = ctx.body(ability.body());
    ctx.this_is_it = false;
    match clauses.first_mut() {
        Some(clause) => *clause = format!("{lead}, {clause}"),
        None => clauses.push(lead),
    }
    Some(sentences(&clauses))
}
