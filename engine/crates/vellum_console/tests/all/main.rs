//! Integration tests for `vellum_console`.

mod completion;
mod editor;
mod parse_and_highlight;
mod registry;

use vellum_console::{
    CandidateItem, CheckpointItem, CheckpointKind, CompletionContext, Item, ObjectFilter,
    ObjectRef, ObjectSummary,
};
use vellum_protocol::protocol::{ObjectId, ZoneName};

/// Fake [`CompletionContext`] supplying objects, hidden objects, players, counters, candidates,
/// cards, saves, checkpoints, and text suggestions for tests.
pub struct FakeContext {
    pub objects: Vec<ObjectSummary>,
    pub hidden: Vec<ObjectSummary>,
    pub players: Vec<String>,
    pub counters: Vec<String>,
    pub candidates: Vec<CandidateItem>,
    pub cards: Vec<String>,
    pub saves: Vec<String>,
    pub checkpoints: Vec<CheckpointItem>,
}

impl Default for FakeContext {
    fn default() -> Self {
        Self {
            objects: vec![
                ObjectSummary {
                    slot: ObjectId(1),
                    name: "Island".to_owned(),
                    zone: ZoneName::Battlefield,
                    triggered: false,
                },
                ObjectSummary {
                    slot: ObjectId(2),
                    name: "Island".to_owned(),
                    zone: ZoneName::Battlefield,
                    triggered: false,
                },
                ObjectSummary {
                    slot: ObjectId(3),
                    name: "Necrotic Ooze".to_owned(),
                    zone: ZoneName::Battlefield,
                    triggered: false,
                },
                ObjectSummary {
                    slot: ObjectId(4),
                    name: "Lightning Bolt".to_owned(),
                    zone: ZoneName::Stack,
                    triggered: false,
                },
                ObjectSummary {
                    slot: ObjectId(5),
                    name: "Soul Warden".to_owned(),
                    zone: ZoneName::Stack,
                    triggered: true,
                },
            ],
            hidden: vec![ObjectSummary {
                slot: ObjectId(9),
                name: "Dark Ritual".to_owned(),
                zone: ZoneName::Library,
                triggered: false,
            }],
            players: vec!["you".to_owned(), "opponent".to_owned()],
            counters: vec![
                "+1/+1".to_owned(),
                "-1/-1".to_owned(),
                "loyalty".to_owned(),
                "charge".to_owned(),
                "first strike".to_owned(),
            ],
            candidates: vec![
                CandidateItem {
                    index: 0,
                    label: "Pass".to_owned(),
                },
                CandidateItem {
                    index: 1,
                    label: "Cast Lightning Bolt".to_owned(),
                },
                CandidateItem {
                    index: 2,
                    label: "Play Island".to_owned(),
                },
            ],
            cards: vec![
                "Necrotic Ooze".to_owned(),
                "Necropotence".to_owned(),
                "Lightning Bolt".to_owned(),
                "Island".to_owned(),
            ],
            saves: vec![
                "autosave.json".to_owned(),
                "match-01.json".to_owned(),
                "turn 5 bug.json".to_owned(),
            ],
            checkpoints: vec![
                CheckpointItem {
                    kind: CheckpointKind::Decision,
                    index: 1,
                    detail: "Turn 1 PrecombatMain".to_owned(),
                },
                CheckpointItem {
                    kind: CheckpointKind::Decision,
                    index: 2,
                    detail: "Turn 1 DeclareAttackers".to_owned(),
                },
                CheckpointItem {
                    kind: CheckpointKind::Turn,
                    index: 1,
                    detail: "Turn 1 (you)".to_owned(),
                },
                CheckpointItem {
                    kind: CheckpointKind::Turn,
                    index: 2,
                    detail: "Turn 2 (opponent)".to_owned(),
                },
            ],
        }
    }
}

impl FakeContext {
    fn filtered_objects(&self, filter: ObjectFilter) -> Vec<&ObjectSummary> {
        let mut out: Vec<&ObjectSummary> = self
            .objects
            .iter()
            .filter(|obj| match filter {
                ObjectFilter::Any | ObjectFilter::Editable => true,
                ObjectFilter::Battlefield => obj.zone == ZoneName::Battlefield,
                ObjectFilter::Stack => obj.zone == ZoneName::Stack,
                ObjectFilter::StackTrigger => obj.zone == ZoneName::Stack && obj.triggered,
            })
            .collect();
        if filter == ObjectFilter::Editable {
            out.extend(&self.hidden);
        }
        out
    }
}

impl CompletionContext for FakeContext {
    fn hidden_objects(&self) -> Vec<ObjectSummary> {
        let mut all = self.objects.clone();
        all.extend(self.hidden.clone());
        all
    }

    fn players(&self) -> Vec<String> {
        self.players.clone()
    }

    fn counter_kinds(&self) -> Vec<String> {
        self.counters.clone()
    }

    fn candidates(&self) -> Vec<CandidateItem> {
        self.candidates.clone()
    }

    fn card_names(&self, prefix: &str) -> Vec<String> {
        self.cards
            .iter()
            .filter(|c| {
                c.to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
            })
            .cloned()
            .collect()
    }

    fn save_files(&self) -> Vec<String> {
        self.saves.clone()
    }

    fn checkpoints(&self) -> Vec<CheckpointItem> {
        self.checkpoints.clone()
    }

    fn text_suggestions(&self, command: &str, _arg_name: &str, prefix: &str) -> Vec<Item> {
        if command == "fixture" {
            return ["combat-basic", "stack-triggers"]
                .into_iter()
                .filter(|name| name.starts_with(prefix))
                .map(|name| Item::new(name, "fixture"))
                .collect();
        }
        Vec::new()
    }

    fn resolve_object(&self, obj_ref: &ObjectRef, filter: ObjectFilter) -> bool {
        let objects = self.filtered_objects(filter);
        match obj_ref {
            ObjectRef::Id(id) => objects.iter().any(|o| o.slot == *id),
            ObjectRef::Name(name) => objects.iter().any(|o| o.name.eq_ignore_ascii_case(name)),
            ObjectRef::Indexed { name, index } => {
                let count = objects
                    .iter()
                    .filter(|o| o.name.eq_ignore_ascii_case(name))
                    .count();
                *index >= 1 && *index <= count
            }
        }
    }
}
