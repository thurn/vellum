//! Each check of a test as scenario assertions. Where a check asks less than an assertion says
//! (that a creature has flying, not its exact colors), the player reads what Vellum has and
//! asserts that when the check holds, and something else when it does not, so that the printed
//! scenario fails where the test does.

use vellum_card::{Colors, CounterKind, Keywords, Seat, Subtype, Types, Zone};
use vellum_engine::{Decision, Small};
use vellum_scenario::{Action, Assertion};
use vellum_scenario_types::{PermanentState, SnapshotRef};

use super::priority::Game;
use super::setup::named;
use super::{Check, SeatName};

/// The letters of [`Colors`]' bits, in order.
const COLORS: &str = "WUBRG";

pub(super) struct Checked<'g, 'r> {
    game: &'g mut Game<'r>,
    check: &'r Check,
    /// The priority a timed check runs at.
    priority: Option<&'g Decision<Small>>,
}

/// What a check found: nothing when it holds.
type Found = Result<Option<String>, String>;

impl<'g, 'r> Checked<'g, 'r> {
    pub(super) fn new(
        game: &'g mut Game<'r>,
        check: &'r Check,
        priority: Option<&'g Decision<Small>>,
    ) -> Self {
        Checked {
            game,
            check,
            priority,
        }
    }

    /// What Vellum has where `assertion` does not hold.
    fn probe(&mut self, assertion: Assertion) -> Option<String> {
        let message = self.game.live.act(Action::assert(assertion)).err()?;
        Some(match message.rsplit_once(", found ") {
            Some((_, found)) => found.to_owned(),
            None => message,
        })
    }

    /// Puts `assertion` in the scenario.
    fn assert(&mut self, assertion: Assertion) -> Option<String> {
        let found = self.probe(assertion);
        if found.is_some() && self.game.first_failure.is_none() {
            self.game.first_failure = Some(self.game.script.len());
        }
        self.game.script.push(Action::assert(assertion));
        found
    }

    fn number<T: TryFrom<i64>>(&self) -> Result<T, String> {
        (self.check.value.as_ref())
            .and_then(serde_json::Value::as_i64)
            .and_then(|n| T::try_from(n).ok())
            .ok_or_else(|| format!("{} with the value {:?}", self.check.check, self.check.value))
    }

    fn text(&self) -> Result<&'r str, String> {
        (self.check.value.as_ref())
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("{} with no name", self.check.check))
    }

    fn name(&self, name: &str) -> Result<(&'static str, bool), String> {
        named(self.game.cards, self.game.record, name)
            .map(|card| (card.name, card.token))
            .ok_or_else(|| format!("unknown card {name}"))
    }

    fn card(&self) -> Result<(&'static str, bool), String> {
        let card = self.check.card.as_deref();
        self.name(card.ok_or_else(|| format!("{} with no card", self.check.check))?)
    }

    fn seats(&self) -> impl Iterator<Item = Seat> + use<> {
        let seats = self.game.record.seats;
        (0..seats).map(Seat::new)
    }

    /// The check's player, or else the first to control `card`.
    fn owner(&mut self, card: &'static str) -> Seat {
        if let Some(player) = self.check.player {
            return player.seat();
        }
        let controls = self.seats().find(|&player| {
            self.probe(Assertion::Controls {
                player,
                card,
                count: 0,
            })
            .is_some()
        });
        controls.unwrap_or_else(|| SeatName::A.seat())
    }

    pub(super) fn run(mut self) -> Found {
        let check = self.check;
        let player = check.player.map(SeatName::seat);
        let has_player = || player.ok_or_else(|| format!("{} with no player", check.check));
        Ok(match check.check.as_str() {
            "permanent_count" => {
                let (card, _) = self.card()?;
                self.count(player, |player, count| Assertion::Controls {
                    player,
                    card,
                    count,
                })?
            }
            "graveyard_count" | "exile_count" | "hand_count" | "library_count" => {
                let zone = match check.check.as_str() {
                    "graveyard_count" => Zone::Graveyard,
                    "exile_count" => Zone::Exile,
                    "hand_count" => Zone::Hand,
                    _ => Zone::Library,
                };
                let card = match &check.card {
                    Some(card) => Some(self.name(card)?.0),
                    None => None,
                };
                // In a timed `exile_count` the player is only the one who runs the check:
                // `XMage`'s `checkExileCount` counts the cards in exile whoever owns them.
                let owner = player.filter(|_| zone != Zone::Exile || check.at.is_none());
                self.count(owner, |player, count| Assertion::Count {
                    player,
                    zone,
                    card,
                    count,
                })?
            }
            "life" => {
                let life = self.number()?;
                self.assert(Assertion::Life {
                    player: has_player()?,
                    life,
                })
            }
            "stack_size" => {
                let count = self.number()?;
                self.assert(Assertion::Stack { count })
            }
            "power_toughness" => {
                let (card, token) = self.card()?;
                let pair: Option<(i16, i16)> =
                    (check.value.clone()).and_then(|value| serde_json::from_value(value).ok());
                let (power, toughness) = pair.ok_or("power_toughness with no pair")?;
                let player = self.owner(card);
                self.assert(Assertion::Pt {
                    player,
                    card,
                    token,
                    power,
                    toughness,
                })
            }
            "counter_count" => {
                let counter = check.counter.as_deref().unwrap_or_default();
                let kind =
                    CounterKind::named(counter).ok_or_else(|| format!("no {counter} counters"))?;
                if check.card.is_some() {
                    let (card, _) = self.card()?;
                    let count = self.number()?;
                    let player = self.owner(card);
                    self.assert(Assertion::Counters {
                        player,
                        card,
                        kind,
                        count,
                    })
                } else {
                    let count = self.number()?;
                    self.assert(Assertion::PlayerCounters {
                        player: has_player()?,
                        kind,
                        count,
                    })
                }
            }
            "tapped" => self.tapped()?,
            "type" => self.card_type()?,
            "subtype" => {
                let (card, _) = self.card()?;
                let name = self.text()?;
                let subtype = (Subtype::ALL.iter().copied())
                    .find(|s| s.name().eq_ignore_ascii_case(name))
                    .ok_or_else(|| format!("no subtype {name}"))?;
                let player = self.owner(card);
                self.assert(Assertion::Subtype {
                    player,
                    card,
                    subtype,
                    has: !check.not,
                })
            }
            "color" => self.color()?,
            "ability" => {
                let name = self.text()?;
                let keyword = (0..64)
                    .map(|bit| Keywords(1 << bit))
                    .find(|&k| vellum_card_text::render_keyword(k).eq_ignore_ascii_case(name))
                    .ok_or_else(|| format!("no keyword {name}"))?;
                self.state(
                    |state| state.keywords.0 & keyword.0 != 0,
                    |state| state.keywords.0 ^= keyword.0,
                )?
            }
            "attached_to" => {
                let (host, _) = self.name(self.text()?)?;
                self.state(
                    |state| state.attached_to.is_some_and(|to| to.name == Some(host)),
                    |state| {
                        // Nothing attached where something should be, and the reverse.
                        state.attached_to = match state.attached_to {
                            Some(to) if to.name == Some(host) => None,
                            _ => Some(SnapshotRef {
                                zone: Zone::Battlefield,
                                player: Seat::P0,
                                name: Some(host),
                                index: u16::MAX,
                            }),
                        };
                    },
                )?
            }
            "playable" => self.playable(has_player()?)?,
            other => return Err(format!("no assertion for {other}")),
        })
    }

    /// A count of one player's, or with none, of all of them.
    fn count(&mut self, only: Option<Seat>, of: impl Fn(Seat, u8) -> Assertion) -> Found {
        let value: u8 = self.number()?;
        if let Some(player) = only {
            return Ok(self.assert(of(player, value)));
        }
        let mut counts = Vec::new();
        for player in self.seats() {
            let count = match self.probe(of(player, 0)) {
                None => 0,
                Some(found) => found.parse::<u8>().map_err(|_| found)?,
            };
            counts.push((player, count));
        }
        let total: u32 = counts.iter().map(|&(_, n)| u32::from(n)).sum();
        if total == u32::from(value) {
            for &(player, count) in &counts {
                self.assert(of(player, count));
            }
            return Ok(None);
        }
        let (first, has) = counts[0];
        let rest = u8::try_from(total - u32::from(has)).unwrap_or(u8::MAX);
        let wrong = match value.checked_sub(rest) {
            Some(wanted) if wanted != has => wanted,
            _ => has.saturating_add(1),
        };
        self.assert(of(first, wrong));
        Ok(Some(total.to_string()))
    }

    /// Every permanent of the name is tapped, or, negated, none is: the player's, or with no
    /// player, anyone's.
    fn tapped(&mut self) -> Found {
        let (card, _) = self.card()?;
        let only = self.check.player.map(SeatName::seat);
        let mut found = None;
        let mut any = false;
        for player in self
            .seats()
            .filter(|&seat| only.is_none_or(|only| only == seat))
        {
            let controls = Assertion::Controls {
                player,
                card,
                count: 0,
            };
            let has: u8 = match self.probe(controls) {
                None => continue,
                Some(found) => found.parse().map_err(|_| found)?,
            };
            any = true;
            let count = if self.check.not { 0 } else { has };
            let tapped = self.assert(Assertion::Tapped {
                player,
                card,
                count,
            });
            found = found.or(tapped);
        }
        if any {
            return Ok(found);
        }
        Ok(self.assert(Assertion::Controls {
            player: only.unwrap_or_else(|| SeatName::A.seat()),
            card,
            count: 1,
        }))
    }

    fn card_type(&mut self) -> Found {
        let name = self.text()?;
        let wanted = match name.to_lowercase().as_str() {
            "creature" => {
                let (card, _) = self.card()?;
                let player = self.owner(card);
                let creature = !self.check.not;
                return Ok(self.assert(Assertion::Creature {
                    player,
                    card,
                    creature,
                }));
            }
            "artifact" => Types::ARTIFACT,
            "enchantment" => Types::ENCHANTMENT,
            "land" => Types::LAND,
            "planeswalker" => Types::PLANESWALKER,
            _ => return Err(format!("no assertion for the type {name}")),
        };
        self.state(
            |state| state.types.0 & wanted.0 != 0,
            |state| state.types.0 ^= wanted.0,
        )
    }

    /// Has each color of the value, or, negated, none of them.
    fn color(&mut self) -> Found {
        let (card, _) = self.card()?;
        let player = self.owner(card);
        let letters = self.text()?;
        let wanted = (COLORS.chars().enumerate())
            .filter(|&(_, letter)| letters.contains(letter))
            .fold(0, |bits, (i, _)| bits | (1 << i));
        let of = |bits| Assertion::Colors {
            player,
            zone: Zone::Battlefield,
            card,
            colors: Colors(bits),
        };
        let Some(actual) = (0..32).find(|&bits| self.probe(of(bits)).is_none()) else {
            return Ok(self.assert(of(wanted)));
        };
        let holds = if self.check.not {
            actual & wanted == 0
        } else {
            actual & wanted == wanted
        };
        if holds {
            return Ok(self.assert(of(actual)));
        }
        self.assert(of(actual ^ wanted));
        Ok(Some(
            (COLORS.chars().enumerate())
                .filter(|&(i, _)| actual & (1 << i) != 0)
                .map(|(_, letter)| letter)
                .collect(),
        ))
    }

    /// A check of the first permanent of the name through its whole state, which `has` reads
    /// and `flip` changes.
    fn state(
        &mut self,
        has: impl Fn(&PermanentState) -> bool,
        flip: impl Fn(&mut PermanentState),
    ) -> Found {
        let (card, _) = self.card()?;
        let player = self.owner(card);
        let found = (self.game.live.snapshot()?.into_iter()).find_map(|fact| match fact {
            Assertion::PermanentState { object, state }
                if object.player == player && object.name == Some(card) =>
            {
                Some((object, state))
            }
            _ => None,
        });
        let Some((object, mut state)) = found else {
            self.assert(Assertion::Controls {
                player,
                card,
                count: 1,
            });
            return Ok(Some("no such permanent".to_owned()));
        };
        let actual = has(&state);
        if actual != self.check.not {
            self.assert(Assertion::PermanentState { object, state });
            return Ok(None);
        }
        let found = format!("{state:?}");
        flip(&mut state);
        self.assert(Assertion::PermanentState { object, state });
        Ok(Some(found))
    }

    /// Whether the player, who has priority, is offered a cast or an activation.
    fn playable(&mut self, player: Seat) -> Found {
        let wanted = self.check.ability.as_deref().unwrap_or_default();
        if let Some(name) = wanted.strip_prefix("Cast ") {
            let (card, _) = self.name(name)?;
            return Ok(self.castable(player, card));
        }
        let d = self.priority.ok_or("playable with no time")?;
        let (card, offered) = (self.game)
            .card_with_ability(d, player, wanted)
            .ok_or_else(|| format!("no card with the ability {wanted}"))?;
        let of = |available| Assertion::ActivationAvailable {
            player,
            card,
            available,
        };
        // The assertion asks about the card, so it can't tell this ability from another of
        // its own.
        if self.probe(of(offered)).is_some() {
            return Err(format!("{card} offers another ability than {wanted}"));
        }
        Ok(self.assert(of(!self.check.not)))
    }

    /// Whether `card` may be cast from any zone that holds it.
    fn castable(&mut self, player: Seat, card: &'static str) -> Option<String> {
        let mut zones: Vec<Zone> = [Zone::Hand, Zone::Graveyard, Zone::Exile]
            .into_iter()
            .filter(|&zone| {
                let count = Assertion::Count {
                    player,
                    zone,
                    card: Some(card),
                    count: 0,
                };
                self.probe(count).is_some()
            })
            .collect();
        if zones.is_empty() {
            zones.push(Zone::Hand);
        }
        let of = |zone, available| Assertion::CastAvailable {
            player,
            zone,
            card,
            available,
        };
        if self.check.not {
            let mut found = None;
            for zone in zones {
                let offered = self.assert(of(zone, false));
                found = found.or(offered);
            }
            return found;
        }
        let offering = zones
            .iter()
            .copied()
            .find(|&zone| self.probe(of(zone, true)).is_none());
        self.assert(of(offering.unwrap_or(zones[0]), true))
    }
}
