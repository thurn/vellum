//! Details that are absent from the printed card face.

use game_table::words::Words;
use vellum_messages::Msg;
use vellum_protocol::StickerFace;
use vellum_protocol::protocol::{
    DesignationView, Keyword, ObjectView, PaidCost, PileSideView, SectorView, ZoneName,
};

use super::super::{colors, permission};
use super::CardInputs;

/// Name the sector shown on the permanent's badge, including after a change of control.
fn sector_line(object: &ObjectView, words: &Words) -> Option<String> {
    object.designations.iter().find_map(|designation| {
        let DesignationView::Sector { sector } = designation else {
            return None;
        };
        let label = match sector {
            SectorView::Alpha => Msg::hud_control_sector_alpha(),
            SectorView::Beta => Msg::hud_control_sector_beta(),
            SectorView::Gamma => Msg::hud_control_sector_gamma(),
        };
        Some(words.format(&Msg::hud_inspector_sector(label)))
    })
}

/// Each sticker on the object, in the order they were put there.
fn sticker_lines(object: &ObjectView, words: &Words) -> impl Iterator<Item = String> {
    object.designations.iter().filter_map(|designation| {
        let line = match designation.sticker()? {
            StickerFace::Name(name) => Msg::hud_inspector_sticker_name(name),
            StickerFace::Art(place) => Msg::hud_inspector_sticker_art(i64::from(place) + 1),
            StickerFace::Ability(_) => {
                Msg::hud_inspector_sticker_ability(designation.sticker_text()?)
            }
            StickerFace::PowerToughness(power, toughness) => {
                Msg::hud_inspector_sticker_size(format!("{power}/{toughness}"))
            }
        };
        Some(words.format(&line))
    })
}

/// Why some creatures can't block this attacker: a line for each different label it has.
fn pile_lines(object: &ObjectView, words: &Words) -> impl Iterator<Item = String> {
    let blocked_from = |side| {
        object
            .designations
            .contains(&DesignationView::BlockedFromPile { side })
    };
    [
        (
            blocked_from(PileSideView::Left),
            Msg::hud_inspector_blocked_from_left(),
        ),
        (
            blocked_from(PileSideView::Right),
            Msg::hud_inspector_blocked_from_right(),
        ),
    ]
    .into_iter()
    .filter_map(|(labelled, line)| labelled.then(|| words.format(&line)))
}

/// Public designations and values chosen for this object.
fn add_designations(input: &CardInputs<'_>, lines: &mut Vec<String>) {
    let object = input.object;
    let words = input.words;
    lines.extend(
        object
            .class_level()
            .map(|level| words.format(&Msg::hud_inspector_level(i64::from(level)))),
    );
    lines.extend(sector_line(object, words));
    lines.extend(sticker_lines(object, words));
    lines.extend(pile_lines(object, words));
    lines.extend(
        (object
            .designations
            .contains(&DesignationView::SacrificedAtCleanup))
        .then(|| words.format(&Msg::hud_inspector_sacrificed_at_cleanup())),
    );
    lines.extend(input.common.iter().map(|msg| words.format(msg)));
    if let Some(mask) = object.changed_colors() {
        lines.push(words.format(&colors::current(mask)));
    }
    if let Some(value) = object.chosen.as_deref() {
        let label = if object.chosen_player {
            Msg::hud_inspector_chosen_player(value)
        } else {
            Msg::hud_inspector_chosen(value)
        };
        lines.push(words.format(&label));
    }
    if let Some(noted) = object.noted.as_deref() {
        lines.push(words.format(&Msg::hud_inspector_noted(noted.replace('\n', ", "))));
    }
}

/// The lines under the face that say what the face cannot, in the web's order: the value it
/// chose, the card a copy really is, that it is phased out, its owner when another
/// player controls it, its power and toughness against the printed ones, its counters, its
/// damage and summoning sickness, and on the stack, its X and the costs it was cast with.
pub(super) fn lines(input: &CardInputs<'_>) -> Vec<String> {
    let object = input.object;
    let words = input.words;
    let mut lines: Vec<_> = input.damage.iter().map(|line| words.format(line)).collect();
    add_designations(input, &mut lines);
    lines.extend(object.copy_name.clone());
    lines.extend(object.type_line.clone());
    if let Some(rules) = input.changed_text {
        lines.extend(rules.lines().filter(|l| !l.is_empty()).map(str::to_owned));
    }
    // A land that makes other mana shows its ability as it works now below the printed one.
    if let Some(made) = &object.makes_mana
        && input.changed_text != Some(made.ability.as_str())
    {
        lines.push(made.ability.clone());
    }
    // The abilities other objects granted, which no paragraph of the printed text says.
    lines.extend(object.granted.iter().cloned());
    lines.extend(
        (object.really.as_ref())
            .map(|really| words.format(&Msg::hud_inspector_copy(really.as_str()))),
    );
    if object.zone == ZoneName::Battlefield {
        // One reminder line for each of these keywords the permanent has, granted ones included.
        let reminders = [
            (Keyword::Shadow, Msg::hud_inspector_shadow()),
            (Keyword::Defender, Msg::hud_inspector_defender()),
            (Keyword::Fear, Msg::hud_inspector_fear()),
            (Keyword::Intimidate, Msg::hud_inspector_intimidate()),
            (Keyword::Skulk, Msg::hud_inspector_skulk()),
            (Keyword::Horsemanship, Msg::hud_inspector_horsemanship()),
            (Keyword::Flanking, Msg::hud_inspector_flanking()),
            (Keyword::Phasing, Msg::hud_inspector_phasing()),
        ];
        for (keyword, msg) in &reminders {
            if object.keywords.contains(keyword) {
                lines.push(words.format(msg));
            }
        }
    }
    lines.extend((object.phased_out).then(|| words.format(&Msg::hud_inspector_phased_out())));
    lines.extend((input.attack_limit.as_ref()).map(|line| words.format(line)));
    permission::add_lines(object, words, &mut lines);
    if object.zone == ZoneName::Battlefield {
        if object.owner != object.controller {
            let owner = match object.owner {
                vellum_protocol::protocol::Side::YOU => Msg::hud_notices_you(),
                _ => Msg::hud_notices_opponent(),
            };
            lines.push(words.format(&Msg::hud_inspector_owner(owner)));
        }
        if let (Some(pt), Some([power, toughness])) = (&object.pt, input.printed)
            && (pt.power, pt.toughness) != (i64::from(power), i64::from(toughness))
        {
            lines.push(words.format(&Msg::hud_inspector_stats(
                i64::from(power),
                i64::from(toughness),
                pt.power,
                pt.toughness,
            )));
        } else if let (Some(pt), None) = (object.pt, input.printed) {
            lines.push(words.format(&Msg::hud_inspector_current_stats(pt.power, pt.toughness)));
        }
    }
    for counter in object.counters.iter().filter(|counter| counter.count != 0) {
        lines.push(counter.kind.count_label(counter.count));
    }
    if object.zone == ZoneName::Battlefield {
        if object.damage > 0 {
            lines.push(words.format(&Msg::hud_inspector_damage(object.damage)));
        }
        if object.summoning_sick {
            lines.push(words.format(&Msg::hud_inspector_summoning_sick()));
        }
    }
    if object.zone == ZoneName::Stack
        && let Some((x, paid)) = input.costs
    {
        if let Some(x) = x {
            lines.push(words.format(&Msg::hud_inspector_x(i64::try_from(x).unwrap_or(i64::MAX))));
        }
        let costs = paid
            .iter()
            .filter_map(paid_word)
            .map(|word| words.format(&word))
            .collect::<Vec<_>>()
            .join(", ");
        if !costs.is_empty() {
            lines.push(words.format(&Msg::hud_inspector_cast_with(costs)));
        }
        lines.extend(paid.iter().filter_map(|cost| match cost {
            PaidCost::Beheld { what } => {
                Some(words.format(&Msg::hud_inspector_beheld(what.as_str())))
            }
            _ => None,
        }));
    }
    lines
}

/// The name of an alternative or additional cost, as its keyword is written, or none for a
/// cost with a line of its own.
fn paid_word(cost: &PaidCost) -> Option<Msg> {
    Some(match cost {
        PaidCost::Kicker => Msg::hud_inspector_paid_kicker(),
        PaidCost::KickerWith { costs } => Msg::hud_inspector_paid_kicker_with(costs.as_str()),
        PaidCost::StickerKicker => Msg::hud_inspector_paid_sticker_kicker(),
        PaidCost::Offspring => Msg::hud_inspector_paid_offspring(),
        PaidCost::Awaken => Msg::hud_inspector_paid_awaken(),
        PaidCost::Impending => Msg::hud_inspector_paid_impending(),
        PaidCost::Overload => Msg::hud_inspector_paid_overload(),
        PaidCost::Evoke => Msg::hud_inspector_paid_evoke(),
        PaidCost::Flashback => Msg::hud_inspector_paid_flashback(),
        PaidCost::Escape => Msg::hud_inspector_paid_escape(),
        PaidCost::Replicate => Msg::hud_inspector_paid_replicate(),
        PaidCost::Spectacle => Msg::hud_inspector_paid_spectacle(),
        PaidCost::Surge => Msg::hud_inspector_paid_surge(),
        PaidCost::WebSlinging => Msg::hud_inspector_paid_web_slinging(),
        PaidCost::Sneak => Msg::hud_inspector_paid_sneak(),
        PaidCost::JumpStart => Msg::hud_inspector_paid_jump_start(),
        PaidCost::Mayhem => Msg::hud_inspector_paid_mayhem(),
        PaidCost::Freerunning => Msg::hud_inspector_paid_freerunning(),
        PaidCost::Prowl => Msg::hud_inspector_paid_prowl(),
        PaidCost::BeamMeUp => Msg::hud_inspector_paid_beam_me_up(),
        PaidCost::Cleave => Msg::hud_inspector_paid_cleave(),
        PaidCost::Squad => Msg::hud_inspector_paid_squad(),
        PaidCost::SquadWith { count } => {
            Msg::hud_inspector_paid_squad_with(i64::try_from(*count).unwrap_or(i64::MAX))
        }
        PaidCost::RepeatedWith { cost, count } => Msg::hud_inspector_paid_repeated_with(
            cost.clone(),
            i64::try_from(*count).unwrap_or(i64::MAX),
        ),
        PaidCost::Harmonize => Msg::hud_inspector_paid_harmonize(),
        PaidCost::Gift => Msg::hud_inspector_paid_gift(),
        PaidCost::Conspire => Msg::hud_inspector_paid_conspire(),
        PaidCost::Assist { mana } => {
            Msg::hud_inspector_paid_assist(i64::try_from(*mana).unwrap_or(i64::MAX))
        }
        PaidCost::Beheld { .. } => return None,
    })
}
