//! The lines of text a permanent wears on its face besides its badges' numbers, as the web
//! interface's `Card` (`ui/src/components/Card.tsx`) draws them: the value it chose as it
//! entered, on one line near its top (`.card-note`), cut with an ellipsis to the card's width;
//! and, for a copy, a "Copy" label at the start of its counters' row (`.token-label`).
//!
//! Unlike a badge's digits, a chosen value can say anything, so each text is shaped when a view
//! that holds it arrives (`Tags::prepare`) and kept, already cut to the card's width, so that a
//! frame only places glyphs it already has.

mod labels;
mod places;

use std::collections::BTreeMap;

use vellum_messages::Msg;
use vellum_protocol::protocol::{
    CardType, DesignationView, ExileStatus, ObjectView, PaidCost, PileSideView, PlayerView,
    SectorView, Side, StackItem, ZoneName,
};

use kit_base::data::BadgeTuning;
use kit_base::tokens::{badge, symbol, type_style};
use kit_text::text::{Block, Glyphs, Text, TypeStyle};

use crate::words::Words;

pub(super) use labels::Foot;

/// The style a note or a chosen value is shaped in: the interface font's bold
/// (`.card-note`'s `font`), at `note.points`.
fn note_style(tuning: &BadgeTuning) -> TypeStyle {
    // The size comes from the badge tuning data; the token supplies the rest.
    TypeStyle {
        size: tuning.note.points,
        ..type_style::BADGE_LABEL
    }
}

/// The style of a copy's label (`.token-label`'s `font`), at `copy.points`.
fn copy_style(tuning: &BadgeTuning) -> TypeStyle {
    TypeStyle {
        size: tuning.copy.points,
        ..note_style(tuning)
    }
}

/// A line of text, shaped and cut to the room it has on a card.
#[derive(Debug)]
pub(super) struct Line {
    pub block: Block,
    /// What the line says instead of the text it was shaped from: a list of notes on one line,
    /// shortened where it didn't fit.
    list: Option<String>,
    /// The status badge uses the same contrast as a mana symbol for a changed color.
    palette: ([u8; 4], [u8; 4]),
    /// How many of `block`'s glyphs are drawn.
    pub kept: usize,
    /// Where the ellipsis starts, in points from the line's left, when the line was cut.
    pub ellipsis: Option<f32>,
}

/// How many statuses a permanent can wear as a label in the copy label's style.
const STATUSES: usize = 11;

/// Whether a permanent has each status, and the word its label says.
type Statuses = [(bool, fn() -> Msg); STATUSES];

/// Whether `object` has each of those statuses, and the word its label says. `None` when
/// nothing any status reads is set, as for most permanents: every one on the board is asked
/// each frame, and checking each status in turn costs a large board close to a million
/// instructions. A status read from another field has to be checked here too.
fn statuses(object: &ObjectView) -> Option<Statuses> {
    if !object.renowned && object.paired_with.is_none() && object.designations.is_empty() {
        return None;
    }
    let designated = |designation| object.designations.contains(&designation);
    let in_sector = |sector| designated(DesignationView::Sector { sector });
    // A creature in a pile and the attacker that pile can block wear the same label.
    let labelled = |side| {
        designated(DesignationView::InPile { side })
            || designated(DesignationView::BlockedFromPile { side })
    };
    Some([
        (
            designated(DesignationView::Prepared),
            Msg::hud_control_prepared,
        ),
        (object.renowned, Msg::hud_control_renowned),
        (object.paired_with.is_some(), Msg::hud_control_paired),
        (
            designated(DesignationView::Harnessed),
            Msg::hud_control_harnessed,
        ),
        (in_sector(SectorView::Alpha), Msg::hud_control_sector_alpha),
        (in_sector(SectorView::Beta), Msg::hud_control_sector_beta),
        (in_sector(SectorView::Gamma), Msg::hud_control_sector_gamma),
        (labelled(PileSideView::Left), Msg::hud_control_pile_left),
        (labelled(PileSideView::Right), Msg::hud_control_pile_right),
        (
            designated(DesignationView::Commander),
            Msg::hud_control_commander,
        ),
        (
            (object.designations.iter())
                .any(|designation| matches!(designation, DesignationView::Sticker { .. })),
            Msg::hud_control_stickered,
        ),
    ])
}

/// A single color fits by name. For several, keep the badge as short as a copy label.
fn color_label(mask: u8, words: &Words) -> (String, [u8; 4], [u8; 4]) {
    let (word, fill, ink) = match mask {
        0 => (Msg::hud_inspector_colorless(), symbol::C, symbol::INK),
        1 => (Msg::prompt_candidate_white(), symbol::W, symbol::INK),
        2 => (Msg::prompt_candidate_blue(), symbol::U, symbol::U_INK),
        4 => (Msg::prompt_candidate_black(), symbol::B, symbol::INK),
        8 => (Msg::prompt_candidate_red(), symbol::R, symbol::INK),
        16 => (Msg::prompt_candidate_green(), symbol::G, symbol::INK),
        _ => {
            let letters = "WUBRG"
                .chars()
                .enumerate()
                .filter_map(|(i, letter)| (mask & (1 << i) != 0).then_some(letter))
                .collect();
            return (letters, badge::COPY, badge::COPY_INK);
        }
    };
    (words.format(&word), fill, ink)
}

/// A single kicker needs only the keyword. With two, the marker names the paid costs.
fn kicker_costs(cost: &PaidCost) -> Option<&str> {
    match cost {
        PaidCost::Kicker | PaidCost::StickerKicker => Some(""),
        PaidCost::KickerWith { costs } => Some(costs),
        _ => None,
    }
}

/// A cost whose marker says a number: its keyword with the number, and the marker's words.
fn counted(cost: &PaidCost) -> Option<((&'static str, u64), Msg)> {
    let shown = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
    match *cost {
        PaidCost::SquadWith { count } => {
            Some((("squad", count), Msg::prompt_squad_confirm(shown(count))))
        }
        PaidCost::Assist { mana } => {
            Some((("assist", mana), Msg::prompt_assist_pay_paid(shown(mana))))
        }
        _ => None,
    }
}

/// The shaped lines of the views so far.
#[derive(Debug, Default)]
pub(super) struct Tags {
    /// By the text a permanent says (`said`): its line, cut to a card's width.
    lines: BTreeMap<String, Line>,
    /// What a permanent shows when an effect changed its rules text, as the words last
    /// given to `prepare` write it.
    changed: String,
    /// The protector label a battle shows (`shows_protector`), for the viewer and for the
    /// other player, as the words last given to `prepare` write them.
    protector: [String; 2],
    /// The label of a Ring-bearer, `Arena: vh8OpGnYC1U 35:15.5`.
    ring_bearer: String,
    /// "Copy", once some view holds a copy.
    copy: Option<Line>,
    /// The label of each status in [`statuses`], once some view holds a permanent with it.
    statuses: [Option<Line>; STATUSES],
    /// "Foretold", once some view holds a foretold card its viewer knows.
    foretold: Option<Line>,
    /// One line per distinct combination of paid kicker costs, also used during playback.
    kickers: BTreeMap<String, Line>,
    /// One line per number of squad payments, and per mana another player paid for assist.
    counts: BTreeMap<(&'static str, u64), Line>,
    /// Color changes share the status row, leaving any chosen value visible above it.
    colors: BTreeMap<u8, Line>,
    places: places::Labels,
    /// The ellipsis a cut line ends with, once some line is cut.
    ellipsis: Option<Block>,
}

impl Tags {
    /// Shape each distinct changed color once, including on spells.
    fn prepare_colors(
        &mut self,
        view: &PlayerView,
        text: &mut Text,
        wanted: &mut Glyphs,
        (scale, tuning): (f32, &BadgeTuning),
        words: &Words,
    ) {
        for mask in view.objects.iter().filter_map(ObjectView::changed_colors) {
            if let std::collections::btree_map::Entry::Vacant(slot) = self.colors.entry(mask) {
                let (label, fill, ink) = color_label(mask, words);
                let block = text.unscaled_block(&label, copy_style(tuning)).clone();
                wanted.want(&block, scale);
                slot.insert(Line {
                    palette: (fill, ink),
                    ..whole(block)
                });
            }
        }
    }

    /// Shapes the line of each permanent of `view` that says something and was not shaped
    /// before, and the copy label if `view` holds the first copy, and asks `wanted` for their
    /// glyphs at `scale`, at the sizes `tuning` sets.
    pub fn prepare(
        &mut self,
        view: &PlayerView,
        text: &mut Text,
        wanted: &mut Glyphs,
        (scale, tuning): (f32, &BadgeTuning),
        words: &Words,
    ) {
        if self.changed.is_empty() {
            self.changed = words.format(&Msg::hud_control_text_changed());
            self.ring_bearer = words.format(&Msg::hud_control_ring_bearer());
            self.protector = [
                words.format(&Msg::hud_control_protector_you()),
                words.format(&Msg::hud_control_protector_opponent()),
            ];
        }
        let (note_style, room) = (note_style(tuning), note_room(tuning));
        let scripted = view
            .script
            .iter()
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| step.act.stack_item());
        for item in view.stack_with_resolving().chain(scripted) {
            let StackItem::Spell { paid, .. } = item else {
                continue;
            };
            if let Some(costs) = paid.iter().find_map(kicker_costs)
                && !self.kickers.contains_key(costs)
            {
                // Stack entries cover the right side of the card below them. Keep the
                // symbols on the exposed left edge, before the keyword.
                let keyword = words.format(&Msg::prompt_way_kicker());
                let label = if costs.is_empty() {
                    keyword
                } else {
                    format!("{costs} {keyword}")
                };
                let block = text.unscaled_block(&label, copy_style(tuning)).clone();
                wanted.want(&block, scale);
                self.kickers.insert(costs.to_owned(), whole(block));
            }
            for (key, count) in paid.iter().filter_map(counted) {
                if let std::collections::btree_map::Entry::Vacant(slot) = self.counts.entry(key) {
                    let label = words.format(&count);
                    let block = text.unscaled_block(&label, copy_style(tuning)).clone();
                    wanted.want(&block, scale);
                    slot.insert(whole(block));
                }
            }
        }
        self.prepare_colors(view, text, wanted, (scale, tuning), words);
        self.places
            .prepare(view, text, wanted, (scale, tuning), words);
        for object in view.objects.iter().filter(|o| o.zone == ZoneName::Exile) {
            let (slot, msg) = match object.exile_status {
                Some(ExileStatus::Foretold) => (&mut self.foretold, Msg::hud_exile_foretold()),
                None => continue,
            };
            if slot.is_none() {
                let block = text
                    .unscaled_block(&words.format(&msg), copy_style(tuning))
                    .clone();
                wanted.want(&block, scale);
                *slot = Some(whole(block));
            }
        }
        // A card in a hand or on the stack says only what its player noted.
        for object in &view.objects {
            if let Some(said) = said(object, &self.changed, (&self.protector, &self.ring_bearer))
                && !self.lines.contains_key(said)
            {
                let line = if object.noted.as_deref() == Some(said) {
                    listed(said, room, text, note_style)
                } else {
                    // A line break would start a second line over the card's art.
                    let block = text.unscaled_block(&said.replace('\n', " "), note_style);
                    let mut line = whole(block.clone());
                    if block.width > room {
                        let ellipsis = self.ellipsis.get_or_insert_with(|| {
                            let ellipsis = text.unscaled_block("\u{2026}", note_style).clone();
                            wanted.want(&ellipsis, scale);
                            ellipsis
                        });
                        line = cut(line.block, room - ellipsis.width);
                    }
                    line
                };
                wanted.want(&line.block, scale);
                self.lines.insert(said.to_owned(), line);
            }
            // A sticker is labelled in other zones too ([`Tags::stickered`]).
            let worn = statuses(object).into_iter().flatten();
            for ((shown, msg), slot) in worn.zip(&mut self.statuses) {
                if shown && slot.is_none() {
                    let block = text
                        .unscaled_block(&words.format(&msg()), copy_style(tuning))
                        .clone();
                    wanted.want(&block, scale);
                    *slot = Some(whole(block));
                }
            }
            if object.zone != ZoneName::Battlefield {
                continue;
            }
            if object.really.is_some() && self.copy.is_none() {
                let label = words.format(&Msg::hud_control_copy());
                let block = text.unscaled_block(&label, copy_style(tuning)).clone();
                wanted.want(&block, scale);
                self.copy = Some(whole(block));
            }
        }
    }

    /// Asks `wanted` for every shaped line's glyphs at `scale`.
    pub fn want(&self, wanted: &mut Glyphs, scale: f32) {
        let lines = (self.lines.values())
            .chain(&self.copy)
            .chain(self.statuses.iter().flatten())
            .chain(&self.foretold)
            .chain(self.kickers.values())
            .chain(self.counts.values())
            .chain(self.colors.values())
            .chain(self.places.lines())
            .map(|line| &line.block);
        for block in lines.chain(&self.ellipsis) {
            wanted.want(block, scale);
        }
    }

    /// What `object` says and its shaped line, if it says something and the line is shaped.
    pub fn note(&self, object: &ObjectView) -> Option<(&str, &Line)> {
        // Most games shape no line at all, and then what each card says need not be worked out.
        if self.lines.is_empty() {
            return None;
        }
        let (said, line) = self.lines.get_key_value(said(
            object,
            &self.changed,
            (&self.protector, &self.ring_bearer),
        )?)?;
        Some((line.list.as_deref().unwrap_or(said), line))
    }

    /// The copy label's line, if `object` is a copy and the label is shaped.
    pub fn copy(&self, object: &ObjectView) -> Option<&Line> {
        object.really.as_ref().and(self.copy.as_ref())
    }

    pub fn color(&self, object: &ObjectView) -> Option<&Line> {
        self.colors.get(&object.changed_colors()?)
    }

    /// The changed color comes first, followed by the other battlefield statuses.
    pub fn statuses(&self, object: &ObjectView) -> impl Iterator<Item = &Line> {
        let labels = (statuses(object).into_iter().flatten().zip(&self.statuses))
            .filter_map(|((shown, _), line)| line.as_ref().filter(|_| shown));
        self.color(object).into_iter().chain(labels)
    }

    /// The label of an object with a sticker, which it keeps on the stack and in every other public
    /// zone. It is the last of the [`statuses`].
    pub fn stickered(&self, object: &ObjectView) -> Option<&Line> {
        let (shown, _) = statuses(object)?[STATUSES - 1];
        self.statuses[STATUSES - 1].as_ref().filter(|_| shown)
    }

    /// The label of an exiled card that is foretold.
    pub fn status(&self, object: &ObjectView) -> Option<&Line> {
        match object.exile_status? {
            ExileStatus::Foretold => self.foretold.as_ref(),
        }
    }

    pub fn labels(&self, object: &ObjectView) -> impl Iterator<Item = &Line> {
        self.places.on(object)
    }

    pub fn casting_cost(&self, cost: &PaidCost) -> Option<&Line> {
        match counted(cost) {
            Some((key, _)) => self.counts.get(&key),
            None => self.kickers.get(kicker_costs(cost)?),
        }
    }

    /// The ellipsis a cut line ends with.
    pub fn ellipsis(&self) -> Option<&Block> {
        self.ellipsis.as_ref()
    }
}

/// The x, in card units from the card's centre, where a note's first glyph is placed so the
/// text as drawn is centred on the card. `k` scales the shaped line to the card, and
/// `ellipsis` is where a cut line's ellipsis starts and its width. The drawn width is the whole
/// line, or, for a cut line, the kept glyphs up to the ellipsis plus the ellipsis itself.
fn note_left(line: &Line, ellipsis: Option<(f32, f32)>, k: f32) -> f32 {
    let drawn = match ellipsis {
        Some((at, width)) => at + width,
        None => line.block.width,
    } * k;
    -drawn / 2.0
}

/// The one line a permanent shows near its top: for a land that makes other mana than it would
/// by itself, the symbols of that mana; for a land whose type line was replaced by an
/// effect that also rewrote its rules text (CR 305.7, such as Magus of the Moon or Harbinger
/// of the Seas), its new land subtypes; otherwise the value it chose as it entered, a land's
/// changed subtypes (such as Urborg, Tomb of Yawgmoth), what it reads of its player's draft notes, or a short tag when a text-changing
/// effect has altered its rules text, or else a battle's protector where it shows one
/// (`shows_protector`), or else a face-down permanent's ward ({2} for disguise and cloak).
/// Other changed type lines need no tag: the card's face prints the current one over its scan's.
fn said<'a>(
    object: &'a ObjectView,
    changed: &'a str,
    (protector, ring_bearer): (&'a [String; 2], &'a str),
) -> Option<&'a str> {
    if object.zone != ZoneName::Battlefield {
        return object.noted.as_deref();
    }
    let land_subtypes = changed_land_subtypes(object);
    // A land that makes other mana says what it makes: its picture shows the wrong mana.
    (object.makes_mana.as_ref())
        .map(|made| made.symbols.as_str())
        .or_else(|| land_subtypes.filter(|_| object.text.is_some()))
        .or_else(|| object.chosen.as_deref().filter(|said| !said.is_empty()))
        .or(land_subtypes)
        .or(object.noted.as_deref())
        .or_else(|| object.text.is_some().then_some(changed))
        .or_else(|| {
            (object.designations)
                .contains(&DesignationView::RingBearer)
                .then_some(ring_bearer)
        })
        .or_else(|| {
            let side = shows_protector(object)?;
            Some(protector[usize::from(side != Side::YOU)].as_str())
        })
        // A disguised or cloaked permanent's ward, the one thing its face-down card says. A spell
        // says it on its face.
        .or_else(|| {
            let permanent = object.zone == ZoneName::Battlefield;
            object.ward.as_deref().filter(|_| permanent)
        })
}

/// The subtypes on a land's changed type line (the part after `" — "`), e.g. `"Mountain"` for
/// a nonbasic land under Magus of the Moon (`"Land — Mountain"`).
fn changed_land_subtypes(object: &ObjectView) -> Option<&str> {
    if !object.types.contains(&CardType::Land) {
        return None;
    }
    let (_, subtypes) = object.type_line.as_deref()?.split_once(" \u{2014} ")?;
    (!subtypes.is_empty()).then_some(subtypes)
}

/// The protector a battle names on its face: only one who is not an opponent of its
/// controller. A Siege's protector is always an opponent and its place on the table, on the
/// protector's side (`ObjectView::table_side`), already says who it is, as MTG Arena's table
/// does with no label (`2VW6ZzmS8U4` 33:47.0). With two players the controller's one
/// opponent is the other seat, so the label shows only when the controller protects it.
fn shows_protector(object: &ObjectView) -> Option<Side> {
    object
        .protector()
        .filter(|&side| object.is_battle() && side == object.controller)
}

/// The room a note's line has, in points: the card's width less the panel's margins and its
/// padding.
fn note_room(tuning: &BadgeTuning) -> f32 {
    let note = &tuning.note;
    (1.0 / tuning.em - 2.0 * note.side - 2.0 * note.padding_x) * note.points / note.text
}

/// `block` drawn whole.
fn whole(block: Block) -> Line {
    Line {
        list: None,
        palette: (badge::COPY, badge::COPY_INK),
        kept: block.glyphs.len(),
        block,
        ellipsis: None,
    }
}

/// A list of notes, one value to a line in `values`, as one line that fits `room` points: every
/// value, or as many as fit followed by the number left out, "Grizzly Bears, +2". Where not even
/// the first value fits beside that number, it is shortened.
fn listed(values: &str, room: f32, text: &mut Text, style: TypeStyle) -> Line {
    let values: Vec<&str> = values.split('\n').collect();
    let count = values.len();
    let fewer = (1..count)
        .rev()
        .map(|shown| format!("{}, +{}", values[..shown].join(", "), count - shown));
    let first = values[0];
    let shortened = (first.char_indices().rev()).map(|(end, _)| match count {
        1 => format!("{}\u{2026}", first[..end].trim_end()),
        _ => format!("{}\u{2026} +{}", first[..end].trim_end(), count - 1),
    });
    let mut said = values.join(", ");
    let mut others = fewer.chain(shortened);
    loop {
        let block = text.unscaled_block(&said, style);
        let fits = block.width <= room;
        let next = if fits { None } else { others.next() };
        let Some(next) = next else {
            let mut line = whole(block.clone());
            line.list = Some(said);
            return line;
        };
        said = next;
    }
}

/// `block` cut to the glyphs that end within `room` points, with the ellipsis after them.
fn cut(block: Block, room: f32) -> Line {
    let end = |at: usize| block.glyphs.get(at + 1).map_or(block.width, |next| next.x);
    let kept = (0..block.glyphs.len())
        .take_while(|&at| end(at) <= room)
        .count();
    let ellipsis = kept.checked_sub(1).map_or(0.0, end);
    Line {
        list: None,
        block,
        kept,
        palette: (badge::COPY, badge::COPY_INK),
        ellipsis: Some(ellipsis),
    }
}

#[cfg(test)]
mod tests {
    use vellum_protocol::protocol::{DesignationView, ObjectId, ObjectView, Side};

    use super::*;
    use glam::Vec2;
    use kit_text::text::Text;

    fn permanent(chosen: Option<&str>) -> ObjectView {
        let mut object = ObjectView::neutral(ObjectId(1), ZoneName::Battlefield, Side::YOU);
        object.name = Some("Painter's Servant".to_owned());
        object.chosen = chosen.map(str::to_owned);
        object
    }

    fn labels() -> [String; 2] {
        ["You protect".to_owned(), "Opponent protects".to_owned()]
    }

    fn battle(controller: Side, protector: Side) -> ObjectView {
        let mut battle = permanent(None);
        battle.controller = controller;
        battle.types = vec![vellum_protocol::protocol::CardType::Battle];
        battle.designations = vec![DesignationView::Protector { side: protector }];
        battle
    }

    #[test]
    fn a_label_with_no_room_beside_the_plaque_goes_above_it() {
        let mut foot = Foot::new(-10.0, 0.0);
        let mut place = |width, height| foot.next(Vec2::new(width, height), 1.0, 10.0);
        assert_eq!(place(4.0, 2.0), (-10.0, None));
        assert_eq!(place(5.0, 2.0), (-5.0, None));
        assert_eq!(place(8.0, 2.0), (-10.0, Some(2.0)));
        assert_eq!(place(11.0, 4.0), (-1.0, Some(3.0)));
        // The next row clears the taller of the two, whose top is 5 above the plaque.
        assert_eq!(place(3.0, 2.0), (-10.0, Some(7.0)));
    }

    #[test]
    fn a_harnessed_permanent_and_a_commander_wear_a_label_and_a_suspected_one_none() {
        for (designation, at) in [
            (DesignationView::Suspected, None),
            (DesignationView::Prepared, Some(0)),
            (DesignationView::Harnessed, Some(3)),
            (DesignationView::Commander, Some(9)),
        ] {
            let mut object = permanent(None);
            assert!(statuses(&object).is_none());
            object.designations = vec![designation];
            let shown = statuses(&object).unwrap().map(|(shown, _)| shown);
            assert_eq!(shown, std::array::from_fn(|nth| Some(nth) == at));
        }
    }

    #[test]
    fn a_ring_bearer_wears_its_label() {
        let mut bearer = permanent(None);
        bearer.designations = vec![DesignationView::RingBearer];
        assert_eq!(
            said(&bearer, "", (&labels(), "Ring-Bearer")),
            Some("Ring-Bearer")
        );
    }

    #[test]
    fn a_battle_names_its_protector_only_when_its_controller_protects_it() {
        let labels = labels();
        // A Siege: its controller's opponent protects it, and its side of the table says so.
        assert_eq!(
            said(
                &battle(Side::YOU, Side::OPPONENT),
                "",
                (&labels, "Ring-Bearer")
            ),
            None
        );
        assert_eq!(
            said(
                &battle(Side::OPPONENT, Side::YOU),
                "",
                (&labels, "Ring-Bearer")
            ),
            None
        );
        assert_eq!(
            said(&battle(Side::YOU, Side::YOU), "", (&labels, "Ring-Bearer")),
            Some("You protect")
        );
        assert_eq!(
            said(
                &battle(Side::OPPONENT, Side::OPPONENT),
                "",
                (&labels, "Ring-Bearer")
            ),
            Some("Opponent protects")
        );
    }

    #[test]
    fn a_chosen_value_is_said_and_no_value_says_nothing() {
        assert_eq!(
            said(&permanent(Some("Red")), "", (&labels(), "Ring-Bearer")),
            Some("Red")
        );
        assert_eq!(said(&permanent(None), "", (&labels(), "Ring-Bearer")), None);
    }

    #[test]
    fn only_changed_rules_text_is_tagged_since_the_face_prints_a_changed_type_line() {
        let mut copy = permanent(None);
        copy.type_line = Some("Creature \u{2014} Zombie Bird".to_owned());
        assert_eq!(
            said(&copy, "Text changed", (&labels(), "Ring-Bearer")),
            None
        );
        copy.text = Some("Flying".to_owned());
        assert_eq!(
            said(&copy, "Text changed", (&labels(), "Ring-Bearer")),
            Some("Text changed")
        );
    }

    #[test]
    fn lands_with_changed_subtypes_show_their_effective_land_subtypes() {
        let mut tundra = permanent(None);
        tundra.name = Some("Tundra".to_owned());
        tundra.types = vec![CardType::Land];
        assert_eq!(
            said(&tundra, "Text changed", (&labels(), "Ring-Bearer")),
            None
        );

        // CR 305.7 (Magus of the Moon): type line and rules text replaced.
        tundra.type_line = Some("Land \u{2014} Mountain".to_owned());
        tundra.text = Some("{T}: Add {R}.".to_owned());
        assert_eq!(
            said(&tundra, "Text changed", (&labels(), "Ring-Bearer")),
            Some("Mountain")
        );

        // Additive land type (Urborg): subtype added while rules text stays printed.
        tundra.type_line = Some("Land \u{2014} Plains Island Swamp".to_owned());
        tundra.text = None;
        assert_eq!(
            said(&tundra, "Text changed", (&labels(), "Ring-Bearer")),
            Some("Plains Island Swamp")
        );

        // A chosen value stays visible while the land keeps its abilities, but a CR 305.7
        // replacement that strips abilities shows the new basic land type instead.
        tundra.chosen = Some("Goblin".to_owned());
        assert_eq!(
            said(&tundra, "Text changed", (&labels(), "Ring-Bearer")),
            Some("Goblin")
        );
        tundra.type_line = Some("Land \u{2014} Island".to_owned());
        tundra.text = Some("{T}: Add {U}.".to_owned());
        assert_eq!(
            said(&tundra, "Text changed", (&labels(), "Ring-Bearer")),
            Some("Island")
        );
    }

    #[test]
    fn a_long_note_is_cut_to_the_card_with_an_ellipsis_and_a_short_one_is_not() {
        let tuning =
            BadgeTuning::parse(include_str!("../../../../../../data/client/badges.json")).unwrap();
        let (note_style, room) = (note_style(&tuning), note_room(&tuning));
        let mut text = Text::new();
        let short = text.block("Red", note_style, &[], None).clone();
        let long = (text.block(
            &"Exiled until this leaves ".repeat(3),
            note_style,
            &[],
            None,
        ))
        .clone();
        let ellipsis = text.block("\u{2026}", note_style, &[], None).width;
        assert!(short.width <= room);
        let line = cut(long, room - ellipsis);
        assert!(0 < line.kept && line.kept < line.block.glyphs.len());
        let at = line.ellipsis.expect("a cut line ends with an ellipsis");
        assert!(at + ellipsis <= room && at > room / 2.0);
    }

    /// A note's text, short or cut with an ellipsis, is centred on its card: the middle of its
    /// first glyph's left edge and its last glyph's right edge is the card's middle, so it never
    /// slides back to the left end of the note's dark bar.
    #[test]
    fn a_note_is_centred_on_its_card_whether_short_or_cut() {
        let tuning =
            BadgeTuning::parse(include_str!("../../../../../../data/client/badges.json")).unwrap();
        let (note_style, room) = (note_style(&tuning), note_room(&tuning));
        let k = tuning.note.text / tuning.note.points;
        let mut text = Text::new();
        let ellipsis = text.block("\u{2026}", note_style, &[], None).width;
        let long = "Exiled until this leaves ".repeat(3);
        let lines = [
            whole(text.block("Eldrazi", note_style, &[], None).clone()),
            cut(
                text.block(&long, note_style, &[], None).clone(),
                room - ellipsis,
            ),
        ];
        for line in lines {
            let cut_at = line.ellipsis.map(|at| (at, ellipsis));
            let left = note_left(&line, cut_at, k);
            let right = match cut_at {
                Some((at, width)) => left + (at + width) * k,
                None => left + line.block.width * k,
            };
            assert!(
                (left + right).abs() < 1e-4,
                "text from {left} to {right} is off the card's centre"
            );
            assert!(left < 0.0 && right > 0.0);
        }
    }
}
