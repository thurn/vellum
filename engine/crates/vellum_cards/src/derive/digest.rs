//! Structural SHA-256 hashing of scenarios and of the positions they start from, for
//! `vellum_scenario sources`.
//!
//! Hashing fields directly avoids allocating JSON trees and formatting strings for every scenario
//! on every listing. Every type is destructured in full, so that a new field or variant does not
//! compile until it is hashed.

use std::fmt::Write as _;

use sha2::{Digest as _, Sha256};
use vellum_card::{
    Castings, CounterKind, DecisionKind, FaceIx, ObjectAbility, Seat, TimeOfDay, TurnStep,
};
use vellum_scenario::{
    Action, Counters, GameFormat, Permanent, Pick, PlayerSetup, Scenario, Setup, SharedSetup,
    TeamHands, TeamRules,
};

/// The SHA-256 hex digest of `scenarios`, covering every field that affects scenario playback.
pub fn scenarios(scenarios: &[Scenario]) -> String {
    let mut h = Hasher::new();
    h.usize(scenarios.len());
    for scenario in scenarios {
        h.scenario(scenario);
    }
    h.hex()
}

pub(super) struct Hasher(Sha256);

impl std::fmt::Write for Hasher {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.update(s.as_bytes());
        Ok(())
    }
}

impl Hasher {
    pub(super) fn new() -> Self {
        Self(Sha256::new())
    }

    /// The digest of everything hashed.
    pub(super) fn finish(self) -> [u8; 32] {
        self.0.finalize().into()
    }

    /// [`Self::finish`] in hexadecimal.
    pub(super) fn hex(self) -> String {
        let mut hex = String::with_capacity(64);
        for byte in self.finish() {
            let _ = write!(hex, "{byte:02x}");
        }
        hex
    }

    pub(super) fn bytes(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn u8(&mut self, v: u8) {
        self.0.update([v]);
    }

    fn bool(&mut self, v: bool) {
        self.u8(u8::from(v));
    }

    fn u16(&mut self, v: u16) {
        self.0.update(v.to_le_bytes());
    }

    fn i16(&mut self, v: i16) {
        self.0.update(v.to_le_bytes());
    }

    fn u64(&mut self, v: u64) {
        self.0.update(v.to_le_bytes());
    }

    pub(super) fn usize(&mut self, v: usize) {
        self.u64(v as u64);
    }

    pub(super) fn str(&mut self, s: &str) {
        self.usize(s.len());
        self.0.update(s.as_bytes());
    }

    fn opt_str(&mut self, s: Option<&str>) {
        match s {
            None => self.u8(0),
            Some(s) => {
                self.u8(1);
                self.str(s);
            }
        }
    }

    fn strs(&mut self, slice: &[&str]) {
        self.usize(slice.len());
        for s in slice {
            self.str(s);
        }
    }

    fn seat(&mut self, seat: Seat) {
        self.u8(seat.get());
    }

    fn face(&mut self, face: FaceIx) {
        self.u8(face.get());
    }

    fn castings(&mut self, costs: Castings) {
        self.u64(u64::from(costs.bits()));
    }

    fn counters(&mut self, counters: Counters) {
        let Counters { kind, count } = counters;
        self.u16(counter_kind_discriminant(kind));
        self.u8(count);
    }

    pub(super) fn scenario(&mut self, scenario: &Scenario) {
        let Scenario {
            name,
            setup,
            actions,
            interaction: _,
        } = *scenario;
        self.str(name);
        self.setup(&setup);
        self.usize(actions.len());
        for action in actions {
            self.action(*action);
        }
    }

    pub(super) fn setup(&mut self, setup: &Setup) {
        let Setup {
            seed,
            turn,
            active,
            step,
            seats,
            players: _,
            format,
            teams,
            shared,
            day_night,
            rolls,
            ante,
            throws,
        } = *setup;
        self.u64(seed);
        self.u16(turn);
        self.seat(active);
        self.u8(step as u8);
        self.u8(seats);
        for player in setup.players() {
            self.player_setup(player);
        }
        self.u8(match format {
            GameFormat::Constructed => 0,
            GameFormat::Commander => 1,
        });
        match shared {
            None => self.u8(0),
            Some(SharedSetup { library, graveyard }) => {
                self.u8(1);
                self.strs(library);
                self.strs(graveyard);
            }
        }
        self.u8(match day_night {
            TimeOfDay::Neither => 0,
            TimeOfDay::Day => 1,
            TimeOfDay::Night => 2,
        });
        self.usize(rolls.len());
        self.0.update(rolls);
        self.bool(ante);
        self.usize(throws.len());
        for &vellum_card::throw::Release { x, y, vx, vy, yaw } in throws {
            for value in [x, y, vx, vy, yaw] {
                self.0.update(value.to_le_bytes());
            }
        }
        // Only where a setup has teams, so the digest of every other one stays as it was.
        if let Some(teams) = teams {
            self.teams(teams);
        }
    }

    fn teams(&mut self, teams: TeamRules) {
        let TeamRules {
            of_seat,
            shared_turns,
            shared_totals,
            leaders,
            hands,
            first_team_skips_draw,
            deploy_creatures,
        } = teams;
        self.str("teams");
        self.0.update(of_seat);
        self.bool(shared_turns);
        self.bool(shared_totals);
        for leader in leaders {
            self.bool(leader);
        }
        self.u8(match hands {
            TeamHands::Hidden => 0,
            TeamHands::Neighbors => 1,
            TeamHands::All => 2,
        });
        self.bool(first_team_skips_draw);
        self.bool(deploy_creatures);
    }

    fn player_setup(&mut self, player: &PlayerSetup) {
        let PlayerSetup {
            life,
            speed,
            counters,
            hand,
            battlefield,
            permanents,
            graveyard,
            exile,
            ante,
            sideboard,
            companion,
            supplement,
            visits,
            library,
            commanders,
            command,
            commander_color,
            draft_notes,
            commander_casts,
            commander_damage,
            ring_level,
            ring_bearer,
        } = *player;
        self.i16(life);
        self.u8(speed);
        self.usize(counters.len());
        for &c in counters {
            self.counters(c);
        }
        self.strs(hand);
        self.strs(battlefield);
        self.usize(permanents.len());
        for &p in permanents {
            self.permanent(p);
        }
        self.strs(graveyard);
        self.strs(exile);
        self.strs(ante);
        self.strs(sideboard);
        self.opt_str(companion);
        self.strs(library);
        for c in commanders {
            self.opt_str(c);
        }
        self.strs(command);
        // Hashed only where a scenario has one, so the other digests stay as they were.
        if !supplement.is_empty() {
            self.usize(supplement.attractions.len());
            for print in supplement.attractions {
                self.u16(print.0);
            }
            self.usize(supplement.sheets.len());
            for sheet in supplement.sheets {
                self.u8(sheet.number());
            }
        }
        if let Some(result) = visits {
            self.strs(&["visits"]);
            self.u8(result);
        }
        if commander_color != vellum_card::Colors::NONE {
            self.u8(commander_color.0);
        }
        // Hashed only where a scenario has some, as the supplement is.
        if !draft_notes.is_empty() {
            self.usize(draft_notes.len());
            for noted in draft_notes {
                self.draft_notes(noted);
            }
        }
        self.u8(commander_casts);
        self.0.update(commander_damage);
        self.u8(ring_level);
        self.opt_str(ring_bearer);
    }

    fn draft_notes(&mut self, notes: &vellum_card::DraftNotes) {
        let vellum_card::DraftNotes {
            card,
            names,
            removed,
            highest,
            players,
            colors,
            creature_types,
            removed_face_up,
            guessed,
            exiled,
        } = *notes;
        self.opt_str(Some(card));
        self.strs(names);
        self.i16(removed.cast_signed());
        self.i16(highest.cast_signed());
        self.u8(players);
        self.u8(colors.0);
        self.usize(creature_types.len());
        for noted in creature_types {
            self.opt_str(Some(noted.name()));
        }
        self.strs(removed_face_up);
        self.u8(u8::from(guessed));
        // Hashed only where a scenario has one, so the other digests stay as they were.
        if !exiled.is_empty() {
            self.strs(exiled);
        }
    }

    fn permanent(&mut self, permanent: Permanent) {
        let Permanent {
            card,
            tapped,
            face,
            counters,
            exiled_with,
            token,
            sick,
            manifested,
        } = permanent;
        self.str(card);
        self.bool(tapped);
        self.face(face);
        match counters {
            None => self.u8(0),
            Some(c) => {
                self.u8(1);
                self.counters(c);
            }
        }
        self.strs(exiled_with);
        self.bool(token);
        self.bool(sick);
        self.bool(manifested);
    }

    pub(super) fn action(&mut self, action: Action) {
        match action {
            Action::PlayLand { player, card } => {
                self.u8(0);
                self.seat(player);
                self.str(card);
            }
            Action::Cast {
                player,
                card,
                face,
                costs,
            } => {
                self.u8(1);
                self.seat(player);
                self.str(card);
                self.face(face);
                self.castings(costs);
            }
            Action::Activate {
                player,
                card,
                ability,
            } => {
                self.u8(2);
                self.seat(player);
                self.str(card);
                self.object_ability(ability);
            }
            Action::TurnFaceUp { player, card } => {
                self.u8(3);
                self.seat(player);
                self.str(card);
            }
            Action::Unlock { player, card, door } => {
                self.u8(4);
                self.seat(player);
                self.str(card);
                self.str(door);
            }
            Action::Companion { player } => {
                self.u8(5);
                self.seat(player);
            }
            Action::PlotTop { player, card } => {
                self.u8(6);
                self.seat(player);
                self.str(card);
            }
            Action::CancelDelayed { player, card } => {
                self.u8(12);
                self.seat(player);
                self.str(card);
            }
            Action::EndEffect { player, card } => {
                self.u8(14);
                self.seat(player);
                self.str(card);
            }
            Action::PayLifeForMana {
                player,
                life,
                color,
            } => {
                self.u8(13);
                self.seat(player);
                self.u8(life);
                self.u8(color.index() as u8);
            }
            Action::Resolve => self.u8(7),
            Action::Concede { player } => {
                self.u8(8);
                self.seat(player);
            }
            Action::Answer { player, kind, pick } => {
                self.u8(9);
                self.seat(player);
                self.u8(decision_kind_discriminant(kind));
                self.pick(pick);
            }
            Action::AdvanceTo { turn, step } => {
                self.u8(10);
                self.u16(turn);
                self.u8(turn_step_discriminant(step));
            }
            Action::Assert { assertion } => {
                self.u8(11);
                let _ = write!(self, "{assertion:?}");
            }
        }
    }

    fn object_ability(&mut self, ability: ObjectAbility) {
        match ability {
            ObjectAbility::Own(ix) => {
                self.u8(0);
                self.u8(ix.get());
            }
            ObjectAbility::Granted(k) => {
                self.u8(1);
                self.u8(k);
            }
            ObjectAbility::Merged(place, index) => {
                self.u8(2);
                self.u8(place);
                self.u8(index.get());
            }
            ObjectAbility::CardGrant(k) => {
                self.u8(3);
                self.u8(k);
            }
            ObjectAbility::Lent(row, index) => {
                self.u8(4);
                self.u8(row);
                self.u8(index);
            }
        }
    }

    fn pick(&mut self, pick: Pick) {
        match pick {
            Pick::Pass => self.u8(0),
            Pick::Card { card } => {
                self.u8(1);
                self.str(card);
            }
            Pick::Trigger { card, ability } => {
                self.u8(2);
                self.str(card);
                self.u8(ability);
            }
            Pick::Band { card, first } => {
                self.u8(3);
                self.str(card);
                self.opt_str(first);
            }
            Pick::AttackAll { card } => {
                self.u8(4);
                self.str(card);
            }
            Pick::Cast { card, face, costs } => {
                self.u8(5);
                self.str(card);
                self.face(face);
                self.castings(costs);
            }
            Pick::Number { n } => {
                self.u8(6);
                self.u64(n);
            }
            Pick::Yes => self.u8(7),
            Pick::No => self.u8(8),
            Pick::Keep => self.u8(9),
            Pick::Mulligan => self.u8(10),
            Pick::FreeMulligan => self.u8(11),
            Pick::Done => self.u8(12),
            Pick::Player { player } => {
                self.u8(13);
                self.seat(player);
            }
            Pick::DefendingPlayer => self.u8(14),
            Pick::Plan { i } => {
                self.u8(15);
                self.u16(i);
            }
            Pick::Named { name } => {
                self.u8(16);
                self.str(name);
            }
            Pick::Door { card, door } => {
                self.u8(17);
                self.str(card);
                self.str(door);
            }
        }
    }
}

fn counter_kind_discriminant(kind: CounterKind) -> u16 {
    kind as u16
}

fn decision_kind_discriminant(kind: DecisionKind) -> u8 {
    kind as u8
}

fn turn_step_discriminant(step: TurnStep) -> u8 {
    step as u8
}

#[cfg(test)]
mod tests {
    use vellum_scenario::{Action, P0, Scenario};

    #[test]
    fn digest_is_deterministic_and_sensitive_to_changes() {
        const PASS: &[Action] = &[Action::pass(P0)];
        const RESOLVE: &[Action] = &[Action::Resolve];
        let base = Scenario::new("base").actions(PASS);
        let renamed = Scenario::new("renamed").actions(PASS);
        let different_action = Scenario::new("base").actions(RESOLVE);
        let different_life = Scenario::new("base").life(P0, 19).actions(PASS);

        let d_base = super::scenarios(&[base]);
        assert_eq!(d_base.len(), 64);
        assert_eq!(d_base, super::scenarios(&[base]));
        assert_ne!(d_base, super::scenarios(&[renamed]));
        assert_ne!(d_base, super::scenarios(&[different_action]));
        assert_ne!(d_base, super::scenarios(&[different_life]));
    }
}
