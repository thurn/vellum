//! The plates of abilities whose words are not a paragraph of their source's printed text
//! (`StackItem::Ability::text`), registered as a view first shows them.

use kit_ui::input::FaceId;
use vellum_protocol::protocol::{PlayerView, StackItem};

use super::plates::without_reminder;
use super::{AbilityKind, FaceList, ListedFace, Plate, PrintedText, STACK_RULES_SIZE};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CustomPlate {
    source: FaceId,
    triggered: bool,
    choice: bool,
    rules: String,
    numeral: Option<u8>,
    face: FaceId,
}

impl FaceList {
    /// When nobody responds, an ability can resolve between views and appear only
    /// in the script. It needs a face even when no source card supplies a picture.
    pub(super) fn add_stack_plate(&mut self, item: &StackItem, view: &PlayerView) -> bool {
        let StackItem::Ability {
            name,
            source,
            triggered,
            text: Some(rules),
            title,
            speed,
            ..
        } = item
        else {
            return false;
        };
        let added = source.is_none() && self.add_inherent(name);
        let Some(face) = self.ability_source(name, view.ability_printing(item)) else {
            return added;
        };
        let look = (title.as_deref(), STACK_RULES_SIZE, *speed);
        self.add_custom_plate(face, *triggered, false, rules, look, false) || added
    }

    /// Lists the picture of an ability that no card has, such as the one that raises a player's
    /// speed, named `name`: Vellum's own frame, which the asset worker draws for an image key
    /// with no scan. Returns whether it was new.
    pub(super) fn add_inherent(&mut self, name: &str) -> bool {
        if name.is_empty() || self.find(name).is_some() {
            return false;
        }
        let image = format!("inherent/{name}");
        self.add(
            &image,
            vec![name.to_owned()],
            &[],
            None,
            PrintedText::default(),
        );
        true
    }

    /// Zero-allocation lookup of a previously registered custom-text ability plate.
    pub(super) fn find_custom_plate(
        &self,
        source: FaceId,
        triggered: bool,
        rules: &str,
        numeral: Option<u8>,
    ) -> Option<FaceId> {
        self.custom_plate(source, (triggered, false), rules, numeral)
    }

    pub(super) fn custom_plate(
        &self,
        source: FaceId,
        (triggered, choice): (bool, bool),
        rules: &str,
        numeral: Option<u8>,
    ) -> Option<FaceId> {
        self.custom_plates
            .iter()
            .find(|entry| {
                entry.source == source
                    && entry.triggered == triggered
                    && entry.choice == choice
                    && entry.rules == rules
                    && entry.numeral == numeral
            })
            .map(|entry| entry.face)
    }

    /// Lists a plate that says `rules` over the picture of `source`. An ability's words decide its
    /// `title`, so the words and `numeral` find the plate again.
    pub(super) fn add_custom_plate(
        &mut self,
        source: FaceId,
        triggered: bool,
        choice: bool,
        rules: &str,
        (title, rules_size, numeral): (Option<&str>, u8, Option<u8>),
        static_ability: bool,
    ) -> bool {
        if self
            .custom_plate(source, (triggered, choice), rules, numeral)
            .is_some()
        {
            return false;
        }
        let Some(id) = self.next_id() else {
            return false;
        };
        let Some(printed) = self.faces.get(usize::from(source.0)).cloned() else {
            return false;
        };
        let split = (printed.split.as_ref()).map(|split| split.of_ability(rules));
        self.faces.push(ListedFace {
            image: printed.image,
            names: Vec::new(),
            colors: printed.colors,
            printed: None,
            text: printed.text,
            plate: Some(Plate {
                source,
                ability: if static_ability {
                    AbilityKind::Static
                } else {
                    AbilityKind::on_stack(triggered)
                },
                choice,
                scroll: false,
                rules_size,
                // A choice between two abilities may differ only in the reminder text.
                rules: if choice {
                    rules.to_owned()
                } else {
                    without_reminder(rules).into_owned()
                },
                title: title.map(str::to_owned),
                numeral,
            }),
            printed_cost: None,
            printed_type_line: None,
            title: None,
            mode: None,
            declared_x: None,
            adventure: None,
            half: printed.half,
            split,
        });
        self.custom_plates.push(CustomPlate {
            source,
            triggered,
            choice,
            rules: rules.to_owned(),
            numeral,
            face: id,
        });
        true
    }
}
