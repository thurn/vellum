//! The lines of text a permanent wears on its face besides its badges' numbers, as the web
//! interface's `Card` (`ui/src/components/Card.tsx`) draws them: the value it chose as it
//! entered, on one line near its top (`.card-note`), cut with an ellipsis to the card's width;
//! and, for a copy, a "Copy" label at the start of its counters' row (`.token-label`).
//!
//! Unlike a badge's digits, a chosen value can say anything, so each text is shaped when a view
//! that holds it arrives (`Tags::prepare`) and kept, already cut to the card's width, so that a
//! frame only places glyphs it already has.

mod places;

use std::collections::BTreeMap;

use glam::{Affine3A, Vec2};
use vellum_messages::Msg;
use vellum_protocol::protocol::{
    CardType, DesignationView, ExileStatus, ObjectView, PaidCost, PileSideView, PlayerView,
    SectorView, Side, StackItem, ZoneName,
};

use super::{Badges, On, Plate, panel};
use kit_base::data::BadgeTuning;
use kit_base::tokens::{badge, color, symbol, type_style};
use kit_frame::frame::FrameBuilder;
use kit_text::text::{Block, Glyphs, Text, TypeStyle};

use crate::words::Words;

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
    /// The status badge uses the same contrast as a mana symbol for a changed color.
    palette: ([u8; 4], [u8; 4]),
    /// How many of `block`'s glyphs are drawn.
    pub kept: usize,
    /// Where the ellipsis starts, in points from the line's left, when the line was cut.
    pub ellipsis: Option<f32>,
}

/// How many statuses a permanent can wear as a label in the copy label's style.
const STATUSES: usize = 9;

/// Whether `object` has each of those statuses, and the word its label says.
fn statuses(object: &ObjectView) -> [(bool, fn() -> Msg); STATUSES] {
    let designated = |designation| object.designations.contains(&designation);
    let in_sector = |sector| designated(DesignationView::Sector { sector });
    // A creature in a pile and the attacker that pile can block wear the same label.
    let labelled = |side| {
        designated(DesignationView::InPile { side })
            || designated(DesignationView::BlockedFromPile { side })
    };
    [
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
    ]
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
        PaidCost::Kicker => Some(""),
        PaidCost::KickerWith { costs } => Some(costs),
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
    /// One line per count of squad payments.
    squads: BTreeMap<u64, Line>,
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
            if let Some(count) = paid.iter().find_map(|cost| match *cost {
                PaidCost::SquadWith { count } => Some(count),
                _ => None,
            }) && let std::collections::btree_map::Entry::Vacant(slot) = self.squads.entry(count)
            {
                let count = i64::try_from(count).unwrap_or(i64::MAX);
                let label = words.format(&Msg::prompt_squad_confirm(count));
                let block = text.unscaled_block(&label, copy_style(tuning)).clone();
                wanted.want(&block, scale);
                slot.insert(whole(block));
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
        let permanents =
            (view.objects.iter()).filter(|object| object.zone == ZoneName::Battlefield);
        for object in permanents {
            if let Some(said) = said(object, &self.changed, (&self.protector, &self.ring_bearer))
                && !self.lines.contains_key(said)
            {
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
                wanted.want(&line.block, scale);
                self.lines.insert(said.to_owned(), line);
            }
            for ((shown, msg), slot) in statuses(object).into_iter().zip(&mut self.statuses) {
                if shown && slot.is_none() {
                    let block = text
                        .unscaled_block(&words.format(&msg()), copy_style(tuning))
                        .clone();
                    wanted.want(&block, scale);
                    *slot = Some(whole(block));
                }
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
            .chain(self.squads.values())
            .chain(self.colors.values())
            .chain(self.places.lines())
            .map(|line| &line.block);
        for block in lines.chain(&self.ellipsis) {
            wanted.want(block, scale);
        }
    }

    /// What `object` says and its shaped line, if it says something and the line is shaped.
    pub fn note(&self, object: &ObjectView) -> Option<(&str, &Line)> {
        let (said, line) = self.lines.get_key_value(said(
            object,
            &self.changed,
            (&self.protector, &self.ring_bearer),
        )?)?;
        Some((said.as_str(), line))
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
        let labels = (statuses(object).into_iter().zip(&self.statuses))
            .filter_map(|((shown, _), line)| line.as_ref().filter(|_| shown));
        self.color(object).into_iter().chain(labels)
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
        match cost {
            PaidCost::SquadWith { count } => self.squads.get(count),
            _ => self.kickers.get(kicker_costs(cost)?),
        }
    }

    /// The ellipsis a cut line ends with.
    pub fn ellipsis(&self) -> Option<&Block> {
        self.ellipsis.as_ref()
    }
}

/// Where the next label or tile at a card's foot goes, in millimetres from the face's middle.
pub(super) struct Foot {
    /// Where a row starts.
    start: f32,
    /// The next one's left edge.
    pub x: f32,
    /// Where the room at the foot ends, at the plaque.
    end: f32,
    /// The bottom of the current row above the plaque's top, or none in the row at the foot.
    raised: Option<f32>,
    /// The height of the tallest one in the current row.
    tall: f32,
}

impl Foot {
    pub fn new(start: f32, end: f32) -> Foot {
        Foot {
            start,
            x: start,
            end,
            raised: None,
            tall: 0.0,
        }
    }

    /// The left edge of a label or tile of `size`, `gap` before the one after it, and how far
    /// above the plaque's top its middle is, or none for one in the row at the foot. One that
    /// would run into the plaque, or past the card's edge at `edge` above it, starts a row above.
    fn next(&mut self, size: Vec2, gap: f32, edge: f32) -> (f32, Option<f32>) {
        let end = if self.raised.is_none() {
            self.end
        } else {
            edge
        };
        if self.x + size.x > end && (self.raised.is_none() || self.x > self.start) {
            self.x = self.start;
            self.raised = Some(self.raised.map_or(0.0, |bottom| bottom + self.tall) + gap);
            self.tall = 0.0;
        }
        let x = self.x;
        self.x += size.x + gap;
        self.tall = self.tall.max(size.y);
        (x, self.raised.map(|bottom| bottom + size.y / 2.0))
    }
}

impl Badges {
    /// Writes the label `line` of a copy or a status onto `card` at `foot`, in a row above the
    /// plaque when the foot has no room left for it.
    pub(super) fn foot_label(
        &self,
        line: &Line,
        foot: &mut Foot,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) {
        let gap = self.tuning().copy.padding_x * self.em();
        let size = self.copy_size(line);
        let at = self.foot_place(size, gap, foot);
        let _ = self.copy_label_at(line, at, (card, on), builder);
    }

    /// Takes the next place at `foot` for a label or tile of `size`, `gap` before the one after
    /// it: its left edge and its middle's height, in millimetres from the face's middle.
    pub(super) fn foot_place(&self, size: Vec2, gap: f32, foot: &mut Foot) -> Vec2 {
        let (x, raised) = foot.next(size, gap, -foot.start);
        let (counter, plaque) = (self.tuning().counter, self.tuning().plaque);
        let middle = match raised {
            None => (counter.bottom + counter.height / 2.0) * self.em(),
            Some(raised) => (plaque.bottom + plaque.height) * self.em() + raised,
        };
        Vec2::new(x, middle - self.sizes().card.height / 2.0)
    }

    /// Writes a label in a copy label's style near the top right of
    /// `card`, under its mana cost, where a card in the hand row shows it: the foot of a hand
    /// card lies below the window's edge.
    pub(super) fn top_label(
        &self,
        line: &Line,
        offset: &mut f32,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) {
        let size = self.copy_size(line);
        let half = self.sizes().card.half();
        let x = half.x - self.tuning().counter.left * self.em() - size.x;
        let middle = half.y - self.tuning().note.top * self.em() - size.y / 2.0 - *offset;
        *offset += size.y + self.tuning().copy.padding_y * self.em();
        let _ = self.copy_label_at(line, Vec2::new(x, middle), (card, on), builder);
    }

    /// The size of a copy label's plate around `line`, in millimetres.
    fn copy_size(&self, line: &Line) -> Vec2 {
        let text = self.tuning().copy.text * self.em();
        let k = text / self.tuning().copy.points;
        let border = self.tuning().copy.border * self.em();
        Vec2::new(
            line.block.width * k + 2.0 * (self.tuning().copy.padding_x * self.em() + border),
            text * self.tuning().copy.line_height
                + 2.0 * (self.tuning().copy.padding_y * self.em() + border),
        )
    }

    /// A copy or status label with its left edge at `at.x` and its middle at `at.y`.
    fn copy_label_at(
        &self,
        line: &Line,
        Vec2 { x, y: middle }: Vec2,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) -> f32 {
        if !builder.take_text_room(1 + line.kept) {
            return 0.0;
        }
        let text = self.tuning().copy.text * self.em();
        let k = text / self.tuning().copy.points;
        let border = self.tuning().copy.border * self.em();
        let size = self.copy_size(line);
        let plate = Plate {
            at: Vec2::new(x + size.x / 2.0, middle),
            size,
            radius: self.tuning().copy.radius * self.em(),
            border,
            fill: line.palette.0,
            edge: badge::COPY_BORDER,
            numerals: text,
        };
        panel(&plate, (card, on, self.raise(&on.pose)), builder);
        let pen = Vec2::new(
            x + border + self.tuning().copy.padding_x * self.em(),
            middle + text / 2.0,
        );
        let glyphs = &line.block.glyphs[..line.kept];
        self.glyphs(
            (&line.block, copy_style(self.tuning())),
            glyphs,
            (pen, k, line.palette.1),
            (card, on),
            builder,
        );
        size.x
    }

    /// Writes a permanent's note or chosen value, `line`, onto `card` on a panel across its
    /// top, if the frame has room for its records, and says whether it did.
    pub(super) fn note(
        &self,
        line: &Line,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) -> bool {
        let ellipsis = line.ellipsis.zip(self.tags.ellipsis());
        let records = 1 + line.kept + ellipsis.map_or(0, |(_, block)| block.glyphs.len());
        if !builder.take_text_room(records) {
            return false;
        }
        let text = self.tuning().note.text * self.em();
        let k = text / self.tuning().note.points;
        let size = Vec2::new(
            self.sizes().card.width - 2.0 * self.tuning().note.side * self.em(),
            text * self.tuning().note.line_height + 2.0 * self.tuning().note.padding_y * self.em(),
        );
        let top = self.sizes().card.height / 2.0 - self.tuning().note.top * self.em();
        let plate = Plate {
            at: Vec2::new(0.0, top - size.y / 2.0),
            size,
            radius: self.tuning().note.radius * self.em(),
            border: 0.0,
            fill: badge::NOTE,
            edge: badge::NOTE,
            numerals: text,
        };
        panel(&plate, (card, on, self.raise(&on.pose)), builder);
        let left = note_left(line, ellipsis.map(|(at, block)| (at, block.width)), k);
        let pen = Vec2::new(left, plate.at.y + text / 2.0);
        let ink = (pen, k, color::TYPE);
        let glyphs = &line.block.glyphs[..line.kept];
        let style = note_style(self.tuning());
        self.glyphs((&line.block, style), glyphs, ink, (card, on), builder);
        if let Some((at, block)) = ellipsis {
            let pen = (pen + Vec2::new(at * k, 0.0), k, color::TYPE);
            self.glyphs((block, style), &block.glyphs, pen, (card, on), builder);
        }
        true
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

/// The one line a permanent shows near its top: for a land whose type line was replaced by an
/// effect that also rewrote its rules text (CR 305.7, such as Magus of the Moon or Harbinger
/// of the Seas), its new land subtypes; otherwise the value it chose as it entered, or a land's
/// changed subtypes (such as Urborg, Tomb of Yawgmoth), or a short tag when a text-changing
/// effect has altered its rules text, or else a battle's protector where it shows one
/// (`shows_protector`), or else a face-down permanent's ward ({2} for disguise and cloak).
/// Other changed type lines need no tag: the card's face prints the current one over its scan's.
fn said<'a>(
    object: &'a ObjectView,
    changed: &'a str,
    (protector, ring_bearer): (&'a [String; 2], &'a str),
) -> Option<&'a str> {
    let land_subtypes = changed_land_subtypes(object);
    land_subtypes
        .filter(|_| object.text.is_some())
        .or_else(|| object.chosen.as_deref().filter(|said| !said.is_empty()))
        .or(land_subtypes)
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
        palette: (badge::COPY, badge::COPY_INK),
        kept: block.glyphs.len(),
        block,
        ellipsis: None,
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
            (DesignationView::Harnessed, Some(2)),
            (DesignationView::Commander, Some(8)),
        ] {
            let mut object = permanent(None);
            assert!(statuses(&object).iter().all(|&(shown, _)| !shown));
            object.designations = vec![designation];
            let shown = statuses(&object).map(|(shown, _)| shown);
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
