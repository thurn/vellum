//! The private edits for one sideboard break.

use vellum_protocol::ipc::SubmitSideboardRequest;
use vellum_protocol::match_play::{
    CardCounts, DeckSplit, MatchId, MatchPhase, MatchView, SideboardError, SideboardReply,
};
use vellum_protocol::sideboard::{MATCH_BASICS, SideboardCommit, SideboardPool, SideboardPreview};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pile {
    Main,
    Sideboard,
}

#[derive(Debug)]
pub struct SideboardDraft {
    match_id: MatchId,
    completed_game: u32,
    pool: SideboardPool,
    preview: SideboardPreview,
    /// One entry for each chosen basic, capped at the pool's shortage.
    choices: Vec<String>,
    waiting: bool,
    locked: Option<DeckSplit>,
    submitting: bool,
    refusal: Option<SideboardError>,
}

impl Pile {
    #[must_use]
    pub fn region(self) -> &'static str {
        match self {
            Self::Main => "main deck",
            Self::Sideboard => "sideboard",
        }
    }

    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Main => Self::Sideboard,
            Self::Sideboard => Self::Main,
        }
    }
}

impl SideboardDraft {
    #[must_use]
    pub(super) fn editable(&self) -> bool {
        !self.waiting && !self.submitting
    }

    pub(super) fn refresh(current: &mut Option<Self>, view: &MatchView) -> bool {
        let Some(opening) = view
            .sideboard
            .as_ref()
            .filter(|_| view.phase == MatchPhase::Sideboarding)
        else {
            return current.take().is_some();
        };
        let waiting = view.readiness.you || opening.locked.is_some();
        if let Some(draft) = current.as_mut().filter(|draft| {
            draft.match_id == view.match_id && draft.completed_game == view.game_number
        }) {
            let began_waiting = waiting && !draft.waiting;
            draft.waiting |= waiting;
            if draft.locked.is_none() && opening.locked.is_some() {
                draft.submitting = false;
                draft.refusal = None;
                draft.locked.clone_from(&opening.locked);
                return true;
            }
            return began_waiting;
        }

        let replacement = SideboardPool::new(
            &opening.opening,
            opening.constraints.min_main,
            opening.constraints.max_sideboard,
        )
        .and_then(|pool| {
            let preview = pool.preview(&opening.opening.main, &[])?;
            Ok(Self {
                match_id: view.match_id,
                completed_game: view.game_number,
                pool,
                preview,
                choices: Vec::new(),
                waiting,
                locked: opening.locked.clone(),
                submitting: false,
                refusal: None,
            })
        })
        .ok();
        let changed = current.is_some() || replacement.is_some();
        *current = replacement;
        changed
    }

    #[must_use]
    pub fn preview(&self) -> &SideboardPreview {
        &self.preview
    }

    #[must_use]
    pub fn basic_deficit(&self) -> u16 {
        self.pool.constraints().basic_land_deficit
    }

    #[must_use]
    pub fn waiting(&self) -> bool {
        self.waiting
    }

    /// The authoritative split supplied by the session on acknowledgement or rejoin.
    #[must_use]
    pub fn locked(&self) -> Option<&DeckSplit> {
        self.locked.as_ref()
    }

    pub(super) fn error(&self) -> Option<&SideboardError> {
        self.preview.error.as_ref().or(self.refusal.as_ref())
    }

    pub(super) fn begin_submission(&mut self) {
        self.submitting = true;
        self.refusal = None;
    }

    pub(super) fn receive_submission(&mut self, reply: &SideboardReply) -> bool {
        if !self.submitting {
            return false;
        }
        match reply {
            Ok(accepted)
                if accepted.match_id == self.match_id
                    && accepted.completed_game == self.completed_game =>
            {
                self.submitting = false;
                self.waiting = true;
                self.locked = Some(accepted.locked.clone());
                true
            }
            Err(error) => {
                self.submitting = false;
                self.refusal = Some(error.clone());
                true
            }
            Ok(_) => false,
        }
    }

    pub(super) fn move_copy(&mut self, name: &str, from: Pile) -> bool {
        if !self.editable() {
            return false;
        }
        let mut main = self.preview.split.main.clone();
        match from {
            Pile::Main if !remove_copy(&mut main, name) => return false,
            Pile::Main => {}
            Pile::Sideboard if has_copy(&self.preview.split.sideboard, name) => {
                main.push((1, name.to_owned()));
            }
            Pile::Sideboard => return false,
        }
        let Ok(preview) = self.pool.preview(&main, &self.preview.basic_additions) else {
            return false;
        };
        self.preview = preview;
        self.refusal = None;
        true
    }

    pub(super) fn choose_basic(&mut self, name: &str, add: bool) -> bool {
        if !self.editable() || !MATCH_BASICS.contains(&name) {
            return false;
        }
        let mut choices = self.choices.clone();
        let mut main = self.preview.split.main.clone();
        if add {
            if choices.len() >= usize::from(self.basic_deficit()) {
                return false;
            }
            choices.push(name.to_owned());
            main.push((1, name.to_owned()));
        } else {
            let Some(index) = choices.iter().position(|chosen| chosen == name) else {
                return false;
            };
            choices.remove(index);
            // A chosen basic starts in the main, but a player can move it to the sideboard.
            if !has_copy(&self.preview.split.sideboard, name) {
                remove_copy(&mut main, name);
            }
        }
        let basics: CardCounts = choices.iter().map(|name| (1, name.clone())).collect();
        let Ok(preview) = self.pool.preview(&main, &basics) else {
            return false;
        };
        self.preview = preview;
        self.choices = choices;
        self.refusal = None;
        true
    }

    #[must_use]
    pub fn can_submit(&self) -> bool {
        self.editable() && self.preview.error.is_none()
    }

    pub(super) fn submission(&self) -> Option<SubmitSideboardRequest> {
        if !self.can_submit() {
            return None;
        }
        let SideboardCommit {
            split,
            basic_additions,
        } = self
            .pool
            .validate(&self.preview.split.main, &self.preview.basic_additions)
            .ok()?;
        Some(SubmitSideboardRequest {
            match_id: self.match_id,
            completed_game: self.completed_game,
            main: split.main,
            basic_additions,
        })
    }
}

fn has_copy(pile: &CardCounts, name: &str) -> bool {
    pile.iter().any(|(_, card)| card == name)
}

fn remove_copy(pile: &mut CardCounts, name: &str) -> bool {
    let Some(index) = pile.iter().position(|(_, card)| card == name) else {
        return false;
    };
    if pile[index].0 == 1 {
        pile.remove(index);
    } else {
        pile[index].0 -= 1;
    }
    true
}
