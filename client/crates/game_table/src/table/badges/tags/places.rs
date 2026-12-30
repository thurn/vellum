//! Object labels are shaped when the view arrives. A frame only places the lines.

use kit_base::data::BadgeTuning;
use kit_text::text::{Glyphs, Text};
use vellum_messages::Msg;
use vellum_protocol::protocol::{ObjectLabel, ObjectView, PlayerView};

use super::{Line, Words, copy_style, whole};

#[derive(Debug, Default)]
pub(super) struct Labels {
    supplied: Vec<(ObjectLabel, Line)>,
}

impl Labels {
    pub(super) fn prepare(
        &mut self,
        view: &PlayerView,
        text: &mut Text,
        wanted: &mut Glyphs,
        (scale, tuning): (f32, &BadgeTuning),
        words: &Words,
    ) {
        let mut shape = |message: &Msg| {
            let block = text
                .unscaled_block(&words.format(message), copy_style(tuning))
                .clone();
            wanted.want(&block, scale);
            whole(block)
        };
        // Module messages can change every turn. Keep just this view's lines.
        self.supplied.clear();
        if let Some(places) = &view.places {
            for label in &places.labels {
                self.supplied.push((label.clone(), shape(&label.text)));
            }
        }
    }

    pub(super) fn lines(&self) -> impl Iterator<Item = &Line> {
        self.supplied.iter().map(|(_, line)| line)
    }

    pub(super) fn on(&self, object: &ObjectView) -> impl Iterator<Item = &Line> {
        self.supplied
            .iter()
            .filter_map(move |(label, line)| label.applies_to(object).then_some(line))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vellum_protocol::protocol::{ObjectId, PlayerState, Side, TablePlaces, ZoneName};

    #[test]
    fn active_places_shape_labels_in_order_and_hide_them_during_playback() {
        let mut view = PlayerView::neutral(PlayerState::neutral(40), PlayerState::neutral(40));
        let slot = ObjectId(4);
        let card = ObjectView::card(slot, "Leader", ZoneName::Command, Side::YOU, Side::YOU);
        view.objects.push(card.clone());
        let labels = ["First", "Second"]
            .map(|name| ObjectLabel::for_visible(&card, |_| Some(Msg::literal(name))).unwrap());
        view.places = Some(
            TablePlaces {
                labels: labels.into(),
                ..TablePlaces::default()
            }
            .into(),
        );
        let mut prepared = Labels::default();
        let mut text = Text::new();
        let tuning =
            BadgeTuning::parse(include_str!("../../../../../../../data/client/badges.json"))
                .unwrap();
        let mut wanted = Glyphs::default();
        let words = Words::english();
        prepared.prepare(&view, &mut text, &mut wanted, (1.0, &tuning), &words);
        let lines = prepared
            .on(&card)
            .map(|line| line.block.clone())
            .collect::<Vec<_>>();
        assert_eq!(
            lines,
            ["First", "Second"].map(|s| text.unscaled_block(s, copy_style(&tuning)).clone())
        );
        let hidden = ObjectView::hidden(slot, ZoneName::Command, Side::YOU, Side::YOU);
        assert_eq!(prepared.on(&hidden).count(), 0);
        let mut earlier = card.clone();
        earlier.zone = ZoneName::Hand;
        assert_eq!(prepared.on(&earlier).count(), 0);
        view.places = None;
        prepared.prepare(&view, &mut text, &mut wanted, (1.0, &tuning), &words);
        assert_eq!(prepared.on(&card).count(), 0);
    }
}
