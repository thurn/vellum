//! Constructors for views that have no rules engine behind them.

use crate::script::Script;

use super::{
    Declaration, Facing, ManaPool, ObjectId, ObjectRecord, ObjectView, PlayerState, PlayerView,
    Players, Side, StackItem, Status, Step, StepSet, StopsSetting, TurnView, ZoneName,
};

impl PlayerView {
    /// An empty board with no game behind it (`Status::Idle`): what test views and the graphics
    /// probe build on. The caller supplies the public player states.
    pub fn neutral(you: PlayerState, opponent: PlayerState) -> Self {
        Self {
            match_view: None,
            places: None,
            status: Status::Idle,
            waiting_for: None,
            vote_for: None,
            joined_total: None,
            handling: None,
            pending_attackers: None,
            day_night: None,
            turn: TurnView {
                number: 0,
                own_number: 0,
                active: Side::YOU,
                shared: false,
                step: Step::Untap,
                priority: None,
                starting: None,
                flip_winner: None,
                controlled_by: None,
                next_active: None,
            },
            players: Players::two(you, opponent),
            shared: None,
            battlefield: Vec::new(),
            objects: Vec::new(),
            stack: Vec::new(),
            damage_effects: Vec::new(),
            stops: StopsSetting {
                full_control: false,
                yours: StepSet::default(),
                theirs: StepSet::default(),
                auto_tap: true,
                auto_order: true,
                auto_replacement: true,
            },
            events: Vec::new(),
            undone: false,
            settlement: Vec::new(),
            script: None,
        }
    }
}

impl PlayerState {
    /// A player's life total with empty zones and no engine state.
    pub fn neutral(life: i64) -> Self {
        Self {
            team: None,
            life,
            mana: ManaPool::default(),
            lands_played: 0,
            land_plays_left: 0,
            mulligans: 0,
            mulligan: Declaration::Kept,
            library: Vec::new(),
            graveyard: Vec::new(),
            emblems: Vec::new(),
            activated_emblems: Vec::new(),
            ring_level: 0,
            speed: 0,
            named_counters: Vec::new(),
            designations: Vec::new(),
            companion: None,
            dungeon: None,
            completed_dungeons: 0,
            completed_dungeon_names: Vec::new(),
            left: None,
            hand_count: 0,
            command: Vec::new(),
            commander_tax: Vec::new(),
            attraction_deck: 0,
            junkyard: Vec::new(),
            sticker_sheets: Vec::new(),
            commander_damage: Vec::new(),
        }
    }
}

impl ObjectView {
    /// Whether the [`ObjectView::cost`] to cast it holds life beside its mana, as that of a card
    /// a permission lets its owner cast from their graveyard for "{2}, 3 life" does.
    #[must_use]
    pub fn costs_life(&self) -> bool {
        self.cost
            .as_ref()
            .is_some_and(|cost| cost.ends_with(" life"))
    }

    /// A face-up, nameless card in `zone` that `side` owns and controls, with nothing on it.
    pub fn neutral(slot: ObjectId, zone: ZoneName, side: Side) -> Self {
        Self::hidden(slot, zone, side, side)
    }

    /// A card whose identity this viewer knows.
    pub fn card(
        slot: ObjectId,
        name: impl Into<String>,
        zone: ZoneName,
        controller: Side,
        owner: Side,
    ) -> Self {
        let mut card = Self::hidden(slot, zone, controller, owner);
        card.name = Some(name.into());
        card
    }

    /// A card whose identity this viewer does not know.
    pub fn hidden(slot: ObjectId, zone: ZoneName, controller: Side, owner: Side) -> Self {
        Self::from(ObjectRecord {
            slot,
            zone,
            owner,
            controller,
            name: None,
            printing: None,
            other_face: None,
            transformed: false,
            doors: None,
            facing: Facing::Up,
            token: false,
            count: 1,
            tapped: false,
            summoning_sick: false,
            damage: 0,
            counters: Vec::new(),
            saga_chapters: None,
            class_bars: Vec::new(),
            types: Vec::new(),
            pt: None,
            copy_pt: None,
            face_down_type: None,
            face_down_rules: None,
            copy_name: None,
            keywords: Vec::new(),
            ability_changes: Vec::new(),
            ward: None,
            devotion: None,
            station: None,
            evidence: None,
            undergrowth: None,
            party: None,
            escape: false,
            attraction: None,
            attack_limit: None,
            condition_progress: Vec::new(),
            cost: None,
            mana_ability: false,
            makes_mana: None,
            attached_to: None,
            exiled_by: None,
            exiled_with: None,
            phased_out: false,
            impending: false,
            part_of: None,
            really: None,
            chosen: None,
            chosen_player: false,
            anchored: None,
            noted: None,
            text: None,
            type_line: None,
            granted: Vec::new(),
            custom_colors: None,
            token_printing: None,
            combat: None,
            named_counters: Vec::new(),
            doesnt_untap: false,
            shielded: false,
            assigns_no_combat_damage: false,
            skips_next_untap: false,
            renowned: false,
            paired_with: None,
            holds: Vec::new(),
            hidden_pick: false,
            private: false,
            revealed_top: false,
            castable_from_graveyard: false,
            only_aftermath: false,
            playable_from_their_hand: false,
            castable_from_exile: false,
            castable_from_exile_later: false,
            opponent_exile_player: None,
            entered_exile_this_turn: false,
            exile_permission: None,
            exile_cast_kind: None,
            exile_status: None,
            designations: Vec::new(),
        })
    }
}

impl Script {
    /// A script with no reset, no beats and no timing.
    pub fn empty() -> Self {
        Self {
            reset: None,
            beats: Vec::new(),
            timing: Vec::new(),
        }
    }
}

impl StackItem {
    /// A spell on the stack with no rules-engine casting choices.
    pub fn spell(slot: ObjectId) -> Self {
        Self::Spell {
            slot,
            targets: Vec::new(),
            x: Some(0),
            paid: Vec::new(),
            taps_to_pay: None,
            count: 1,
        }
    }
}
