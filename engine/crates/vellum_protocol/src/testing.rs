//! Builders for the views and scripts that tests and playback tools hand to clients.

use vellum_messages::Msg;

use crate::GameUpdate;
use crate::prompt::{PartName, PromptButton, PromptView, Purpose, ShapeBody};
use crate::protocol::{
    CardType, ObjectId, ObjectRecord, ObjectView, PlayerState, PlayerView, PowerToughness,
    SessionId, Side, StackItem, ZoneName,
};
use crate::script::{Act, Curve, Reset, Room, Script, Step, StepTiming};

pub use crate::performance_probe::{card, permanent};

/// Builds a `PlayerView` one card at a time. Each card takes the next slot.
#[derive(Clone, Debug)]
pub struct ViewBuilder {
    view: PlayerView,
}

impl Default for ViewBuilder {
    /// A view of a game in its first turn, after both players have kept their hands.
    fn default() -> Self {
        let mut view = PlayerView::neutral(PlayerState::neutral(20), PlayerState::neutral(20));
        view.turn.number = 1;
        view.turn.own_number = 1;
        view.turn.starting = Some(Side::YOU);
        // The stops a session starts a game with, which the client's default settings hold, so
        // that a test's first decision sends no stops.
        view.stops = crate::StopsSetting::SMART;
        Self { view }
    }
}

impl ViewBuilder {
    /// A view of an empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A view with a few named cards in each zone of each side: a library, a hand, lands, a
    /// creature, an enchantment, a graveyard and an exile pile, and a spell of the viewer's on
    /// the stack.
    #[must_use]
    pub fn sample() -> Self {
        let mut builder = Self::new();
        for side in [Side::YOU, Side::OPPONENT] {
            for _ in 0..5 {
                builder.card(ZoneName::Library, side, "Island");
            }
            builder.card(ZoneName::Hand, side, "Counterspell");
            builder.card(ZoneName::Hand, side, "Plains");
            builder.card(ZoneName::Hand, side, "Memory Lapse");
            for name in ["Island", "Island", "Plains"] {
                builder.card(ZoneName::Battlefield, side, name).types = vec![CardType::Land];
            }
            let angel = builder.card(ZoneName::Battlefield, side, "Serra Angel");
            angel.types = vec![CardType::Creature];
            angel.pt = Some(PowerToughness {
                power: 4,
                toughness: 4,
            });
            builder.card(ZoneName::Battlefield, side, "Pacifism").types =
                vec![CardType::Enchantment];
            builder.card(ZoneName::Graveyard, side, "Brainstorm");
            builder.card(ZoneName::Exile, side, "Swords to Plowshares");
        }
        builder.card(ZoneName::Stack, Side::YOU, "Lightning Bolt");
        builder
    }

    /// Adds a card named `name` to `side`'s `zone`, owned and controlled by that side, and
    /// returns it to be changed further. Library cards and the opponent's hand cards are hidden.
    ///
    /// # Panics
    ///
    /// Panics if all 65,536 object slots are occupied.
    pub fn card(&mut self, zone: ZoneName, side: Side, name: &str) -> &mut ObjectView {
        let slot = ObjectId(u16::try_from(self.view.objects.len()).expect("fewer than 2^16 cards"));
        let player = match side {
            Side::YOU => self.view.players.you_mut(),
            Side::OPPONENT => self.view.players.at_mut(Side::OPPONENT),
            _ => unreachable!("two seats"),
        };
        match zone {
            ZoneName::Library => player.library.push(slot),
            ZoneName::Graveyard => player.graveyard.push(slot),
            ZoneName::Battlefield => self.view.battlefield.push(slot),
            ZoneName::Stack => self.view.stack.push(StackItem::spell(slot)),
            ZoneName::Junkyard => player.junkyard.push(slot),
            ZoneName::Hand
            | ZoneName::Exile
            | ZoneName::Nowhere
            | ZoneName::Sideboard
            | ZoneName::Merged
            | ZoneName::Command
            | ZoneName::AttractionDeck
            | ZoneName::Ante => {}
        }
        let hidden =
            zone == ZoneName::Library || (zone == ZoneName::Hand && side == Side::OPPONENT);
        self.view
            .objects
            .push(object(slot, zone, side, (!hidden).then_some(name)));
        self.view.objects.last_mut().expect("just pushed")
    }

    /// Seats one more player, a copy of the last one.
    pub fn seat(&mut self) -> &mut Self {
        let last = self.view.players.seats.last().cloned();
        self.view.players.seats.extend(last);
        self
    }

    /// Sets the script the view arrives with.
    pub fn script(&mut self, script: Script) -> &mut Self {
        self.view.script = Some(script);
        self
    }

    #[must_use]
    pub fn build(&self) -> PlayerView {
        self.view.clone()
    }

    /// The view as the session sends it, in session 1.
    #[must_use]
    pub fn update(&self) -> GameUpdate {
        GameUpdate {
            session: SessionId(1),
            view: self.build(),
        }
    }
}

/// Builds a `Script` one beat at a time.
#[derive(Clone, Debug, Default)]
pub struct ScriptBuilder {
    script: Script,
}

impl ScriptBuilder {
    /// A script that starts the table over from the view, with no motion.
    #[must_use]
    pub fn reset() -> Self {
        Self {
            script: Script {
                reset: Some(Reset::default()),
                ..Script::empty()
            },
        }
    }

    /// Adds a beat whose steps are `acts`, each with no cause.
    pub fn beat(&mut self, acts: impl IntoIterator<Item = Act>) -> &mut Self {
        self.script.beats.push(acts.into_iter().map(step).collect());
        self
    }

    #[must_use]
    pub fn build(&self) -> Script {
        self.script.clone()
    }
}

/// A script step with no cause.
#[must_use]
pub const fn step(act: Act) -> Step {
    Step { act, cause: None }
}

/// A plain face-up card with nothing on it.
#[must_use]
pub fn object(slot: ObjectId, zone: ZoneName, side: Side, name: Option<&str>) -> ObjectView {
    ObjectView::from(ObjectRecord {
        name: name.map(str::to_owned),
        ..ObjectView::neutral(slot, zone, side).into_record()
    })
}

/// A prompt at revision zero for the pick part, with the given buttons in display order.
/// Counts, card context, marks, payment previews and client-managed wording start empty.
#[must_use]
pub fn prompt(
    purpose: Purpose,
    title: &str,
    buttons: Vec<PromptButton>,
    body: ShapeBody,
) -> PromptView {
    PromptView::new(purpose, PartName::Pick, Msg::literal(title), buttons, body)
}

/// The body of a pick of at most one with nothing picked yet, as the session holds a priority
/// or target prompt. A body of `ShapeBody::Candidates` instead says the session holds no state
/// for the prompt, and a UI sends no click on such a prompt.
#[must_use]
pub fn one_pick() -> ShapeBody {
    ShapeBody::Pick {
        tray: Vec::new(),
        least: 0,
        most: 1,
        picked: Vec::new(),
        warned: Vec::new(),
        blocked: Vec::new(),
        aim: None,
    }
}

/// A script with these beats and timing, and no reset unless `reset` is given.
#[must_use]
pub fn script(reset: Option<Reset>, beats: Vec<Vec<Step>>, timing: Vec<StepTiming>) -> Script {
    let mut script = Script::empty();
    script.reset = reset;
    script.beats = beats;
    script.timing = timing;
    script
}

/// The timing of a step that plays for `duration` milliseconds as its turn comes, easing out, and
/// waits for nothing.
#[must_use]
pub fn timing(duration: f64) -> StepTiming {
    StepTiming {
        case: None,
        duration,
        delay: 0.0,
        stagger: 0.0,
        curve: Curve::EaseOut,
        each: None,
        with: false,
        after: Vec::new(),
        hold: None,
        leads: false,
        passes: false,
        alone: false,
        opens: false,
        ahead: false,
        closes: None,
        room: Room::Step,
        phases: Vec::new(),
        profile: 0,
        effects: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_view_has_both_players_zones_and_a_spell() {
        let view = ViewBuilder::sample().build();
        assert_eq!(view.objects.len(), 31);
        assert_eq!(view.battlefield.len(), 10);
        assert_eq!(view.stack, [StackItem::spell(ObjectId(30))]);
        for player in [view.players.you(), view.players.at(Side::OPPONENT)] {
            assert_eq!(player.library.len(), 5);
            assert_eq!(player.graveyard.len(), 1);
        }
        let opponent_hand: Vec<_> = view
            .objects
            .iter()
            .filter(|object| object.zone == ZoneName::Hand && object.owner == Side::OPPONENT)
            .collect();
        assert_eq!(opponent_hand.len(), 3);
        assert!(opponent_hand.iter().all(|object| object.name.is_none()));
    }
}
