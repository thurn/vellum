//! Replay files (architecture §14): a game's seed, decklists and every choice, which
//! reproduce it. Since version 2, a choice is recorded by what it does ([`crate::save`]), so a
//! later build replays it though its candidates moved. Since version 3, what chance produced
//! is recorded too, each hidden card as a player first learns it and each coin flip
//! ([`vellum_engine::chance`]), so a replay does not depend on the seed. Since version 4, the
//! board as each turn begins is recorded too ([`crate::checkpoint`]), which a replay checks
//! itself against and rebuilds the game from where it can no longer go on. Loading a file
//! upgrades it to the format this build writes first ([`crate::migrate`]).

use std::io::Write;
use std::path::Path;
use vellum_messages::Msg;

use serde::{Deserialize, Serialize};
use vellum_engine::card::Colors;
use vellum_engine::chance::Random;
use vellum_engine::{CardTable, Format, GameTable, LargeCardIx, Seat, TableError};

use crate::checkpoint::Checkpoint;
use crate::game::with_stops_for;
use crate::perturb::Dealt;
use crate::protocol::StopsSetting;
use crate::save::Chosen;
use crate::{SeatSupplement, SessionError, StartGame};
use crate::{migrate, perturb, supplement};

mod modes;
pub use modes::SavedModule;

/// A completed setup refers to the first matching library card from the top.
/// The seed supplies the kernel shuffle stream. Choices need no module on load.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SetupStep {
    Place {
        player: u8,
        card: String,
        zone: crate::save::ZoneName,
    },
    Enter {
        player: u8,
        card: String,
    },
    Shuffle {
        player: u8,
    },
    Answer {
        player: u8,
        index: u16,
        candidates: usize,
    },
}

/// A game within a match. The opening replay name distinguishes matches across app launches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchGame {
    pub opening: String,
    pub match_id: vellum_protocol::match_play::MatchId,
    pub game: crate::SessionId,
    pub number: u32,
}

/// A recorded game: how it was set up, and every entry of its choice log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is an independent fact about the file, saved as its own optional field"
)]
pub struct ReplayFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_game: Option<MatchGame>,
    /// The file's format: 1 recorded each choice as its index alone, 2 by what it does, 3
    /// also what chance produced, 4 also the board as each turn begins, and 20 names every
    /// human seat and the seat of each human's own entry. A file without one
    /// is version 1.
    #[serde(default = "version_1")]
    pub format_version: u8,
    /// The older engine silently answered a required waterbend choice with one answer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_waterbend: bool,
    /// Older games skipped Waterbend review when only nonland mana activations could help.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub legacy_waterbend_mana: bool,
    /// Operations completed before the first decision. Ordinary deals omit this field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setup: Vec<SetupStep>,
    pub seed: u64,
    /// Since version 23, the selected mode and the module that assigned the decks.
    pub mode_id: String,
    pub modules: Vec<SavedModule>,
    /// The kernel rules needed to replay the deal without loading its author.
    #[serde(rename = "rules", with = "format_name")]
    pub format: Format,
    /// Each seat's decklist, seat `i` playing `decks[i]`: (count, card name). The game seats
    /// one player for each.
    pub decks: Vec<Vec<(u8, String)>>,
    /// Each seat's sideboard: (count, card name), a seat past the end having none. A file
    /// without one, as every file before sideboards came to sessions was, had none, so the
    /// field needs no format version.
    #[serde(default, skip_serializing_if = "no_sideboards")]
    pub sideboards: Vec<Vec<(u8, String)>>,
    /// What each seat brings beside its deck, a seat past the end bringing nothing. A file without
    /// the field, as every file before Attractions and stickers was, brought nothing, so it needs
    /// no format version.
    #[serde(default, skip_serializing_if = "no_supplements")]
    pub supplements: Vec<SeatSupplement>,
    /// Whether the game is played for ante. A file without the field, as every file before
    /// games for ante was, is of a game that was not, so it needs no format version.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ante: bool,
    /// The human seats, the local player's first, since version 20: empty in a game every seat
    /// of which an agent played. A file before it named one seat or none, as `human`.
    pub humans: Vec<u8>,
    /// The agent that played each seat but the humans', by seat, in seat order, since
    /// version 17.
    pub agents: Vec<(u8, String)>,
    /// The priority stops each human seat began the game with.
    pub stops: StopsSetting,
    /// Who chose to play or draw, whether by coin flip or a previous game
    /// ([CR 103.1](https://yawgatog.com/resources/magic-rules/#R1031)), since version 3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chooser: Option<u8>,
    /// Whether the preceding game's result assigned the chooser. Older saves use a flip.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carried_chooser: bool,
    /// The board the game was rebuilt from, as its turn began, where the record before it
    /// could no longer replay ([`crate::Game::from_replay`]): the log goes on from there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Box<Checkpoint>>,
    pub log: Vec<Entry>,
    /// The commit of the build that last wrote the file, if it said (older files do not).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// Each budget the game passed that would have ended it as a stalled game under the
    /// budgets search plays with ([`crate::Game::stalls`]), in the order the session found
    /// them. A file without the field, as every file before the session reported stalls was,
    /// reported none, so the field needs no format version.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stalls: Vec<StallReport>,
    /// Whether this game was modified outside normal play (an edit, reseed, or chance reset),
    /// since version 19.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub edited: bool,
    /// Whether the game had ended for its humans when the file was saved: it was over, or
    /// every human had left a game of more than two, which goes on without them. A launch never
    /// resumes such a game ([`crate::Sessions::resume_latest`]), even when a newer build
    /// replays the log differently and rebuilds the game from a turn's beginning, where it is
    /// not over yet. A file without the field, as every file before it was, leaves that to
    /// its replay, so the field needs no format version.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ended: bool,
}

/// A budget a player's game passed: one of the budgets of [`vellum_engine::Limits::DEFAULT`]
/// that a player's game lifts, which the game played on past, or the one it keeps, which ended
/// it ([`crate::Game::stalls`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StallReport {
    /// Which budget it passed.
    pub reason: crate::protocol::Stall,
    /// The game's turn number when the session found it.
    pub turn: u16,
}

/// The format this build writes. Raising it adds a migration ([`crate::migrate`]).
pub const FORMAT_VERSION: u8 = 23;

fn version_1() -> u8 {
    1
}

fn no_sideboards(sideboards: &[Vec<(u8, String)>]) -> bool {
    sideboards.iter().all(Vec::is_empty)
}

fn no_supplements(supplements: &[SeatSupplement]) -> bool {
    supplements.iter().all(SeatSupplement::is_empty)
}

/// How a replay file names its [`ReplayFile::format`].
mod format_name {
    use serde::{Deserialize, Deserializer, Serializer};
    use vellum_engine::Format;

    /// Frozen names for the rules recorded in existing replay files.
    const NAMES: [(&str, Format); 3] = [
        ("constructed", Format::CONSTRUCTED),
        (vellum_protocol::DANDAN_MODE, Format::shared_deck()),
        (vellum_protocol::COMMANDER_FORMAT, Format::commander()),
    ];

    pub(super) fn known(id: &str) -> bool {
        NAMES.iter().any(|&(name, _)| name == id)
    }

    pub(super) fn id(format: Format) -> Option<&'static str> {
        NAMES
            .iter()
            .find(|(_, f)| *f == format)
            .map(|&(name, _)| name)
    }

    pub(super) fn serialize<S: Serializer>(format: &Format, out: S) -> Result<S::Ok, S::Error> {
        let name =
            id(*format).ok_or_else(|| serde::ser::Error::custom("unsupported replay rules"))?;
        out.serialize_str(name)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<Format, D::Error> {
        let name = String::deserialize(input)?;
        NAMES
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, format)| format)
            .ok_or_else(|| serde::de::Error::custom(format!("no format is named {name:?}")))
    }
}

/// One entry of the choice log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Entry {
    /// The answer to the open decision, whichever seat made it.
    Choice(Chosen),
    /// The human at `seat` changed their stops while a human's decision was open, since
    /// version 20 names the seat.
    Stops { seat: u8, stops: StopsSetting },
    /// The human went on from a halt, which the session, not the engine, asked.
    Halt,
    /// The answer the session gave to the human's decision for them (a priority passed, a
    /// trigger ordered under the smart stops), which it finds again as a replay plays on. A
    /// damage assignment or a target it took is played as recorded.
    Auto(Chosen),
    /// The human at `seat` conceded, at the open decision, a human's or an agent's.
    Concede { seat: u8 },
    /// The human at `seat` took back their latest answer from their open decision
    /// ([`crate::Game::undo`]), including any grouped follow-ups.
    Undo { seat: u8 },
    /// The human at `seat` handed their decisions to the champion agent from the decision
    /// the game stood at ([`crate::Game::hand_to_agent`]): the agent answers each of that
    /// seat's decisions from here, each recorded as a [`Entry::Choice`], until a
    /// [`Entry::TakeBack`] of the seat.
    HandToAgent { seat: u8 },
    /// The human at `seat` took their decisions back from the agent, from the decision the
    /// game stood at ([`crate::Game::take_back`]).
    TakeBack { seat: u8 },
    /// The human at `seat` passed on to their next stop from their open priority
    /// ([`crate::Game::pass_on`]): the pass follows, and the session passes for them after it.
    PassOn { seat: u8 },
    /// A human proposed a shortcut from their open priority, and the session ran its loop for
    /// them ([`crate::Game::propose`]), since version 18: the whole run in one entry, which
    /// names the human's seat since version 20 and the proposal's choices and answers since
    /// version 21.
    #[serde(alias = "combo")]
    Shortcut(crate::save::ShortcutEntry),
    /// A card no player knew became known, as the entry before it played out: `card` is the
    /// name of what player `player`'s card was. A replay deals it there ([`Random::Reveal`]).
    Reveal { player: u8, card: String },
    /// Player `player` flipped a coin as the entry before it played out, and won or lost.
    Flip { player: u8, won: bool },
    /// The seat randomly selected to start a subgame.
    SubgameStarter(u8),
    /// A card chosen at random from a set of candidates: `card` is the name of `player`'s
    /// card ([`Random::Pick`]).
    Pick { player: u8, card: String },
    /// The board as a turn began, after the entry before it.
    Checkpoint(Box<Checkpoint>),
    /// The release used to compute the landing ([`Random::Throw`]).
    Throw {
        player: u8,
        #[serde(with = "vellum_protocol::ReleaseFields")]
        release: vellum_card::throw::Release,
    },
    /// Player `player` rolled a die with `sides` faces as the entry before it played out, and
    /// it came up `result` ([`Random::Roll`]).
    Roll { player: u8, sides: u8, result: u8 },
    /// Player `player` chose a number in `min..=max` at random, and got `result`
    /// ([`Random::Number`]).
    Number {
        player: u8,
        min: u32,
        max: u32,
        result: u32,
    },
    /// A direct state edit applied outside the rules ([`crate::Game::edit`]), since version 19.
    Edit(crate::save::EditEntry),
    /// An AI seat's search RNG was reseeded, since version 19.
    Reseed { seat: u8, seed: u64 },
    /// The game's chance stream was reset to draw fresh outcomes from here on, since version 19.
    /// A `seed` of `0` comes from earlier version-19 files that recorded `"chanceReset"` without
    /// a seed, in which case replay derives a seed from the replay seed and log position.
    ChanceReset {
        #[serde(default)]
        seed: u64,
    },
}

impl Entry {
    /// The entry recording `outcome`.
    pub(crate) fn of(t: &GameTable, outcome: Random) -> Entry {
        match outcome {
            Random::Reveal { owner, card } => Entry::Reveal {
                player: owner.get(),
                card: t.entry_name(card).to_owned(),
            },
            Random::SubgameStarter(seat) => Entry::SubgameStarter(seat.get()),
            Random::Flip { player, won } => Entry::Flip {
                player: player.get(),
                won,
            },
            Random::Pick { owner, card } => Entry::Pick {
                player: owner.get(),
                card: t.entry_name(card).to_owned(),
            },
            Random::Throw { player, release } => Entry::Throw {
                player: player.get(),
                release,
            },
            Random::Roll {
                player,
                sides,
                result,
            } => Entry::Roll {
                player: player.get(),
                sides,
                result,
            },
            Random::Number {
                player,
                min,
                max,
                result,
            } => Entry::Number {
                player: player.get(),
                min,
                max,
                result,
            },
        }
    }

    /// The outcome of chance this entry records in the game of `t`, if it records one.
    pub(crate) fn random(&self, t: &GameTable) -> Result<Option<Random>, SessionError> {
        let seat = |player: u8| {
            Seat::try_new(player).ok_or_else(|| SessionError::BadReplay {
                reason: Msg::error_replay_no_seat(i64::from(player)),
            })
        };
        let find_card =
            |owner: Seat, card: &str, verb: &str| -> Result<LargeCardIx, SessionError> {
                // In a shared-deck game, both players draw from the single deck stored at seat 0.
                let deck_owner = if t
                    .format()
                    .decks()
                    .contains(&vellum_module::DeckRole::SharedLibrary)
                {
                    Seat::P0
                } else {
                    owner
                };
                // In a game for ante a card can change owner, and then is in another's deck.
                let others = (t.for_ante())
                    .then(|| Seat::ALL[..usize::from(t.seats())].iter())
                    .into_iter()
                    .flatten()
                    .flat_map(|&seat| t.deck(seat).chain(t.sideboard(seat)));
                t.deck(deck_owner)
                    .chain(t.sideboard(owner))
                    .chain(others)
                    .find(|&c: &LargeCardIx| t.entry_name(c) == card)
                    .ok_or_else(|| SessionError::BadReplay {
                        reason: Msg::error_replay_no_card(i64::from(owner.get()), card, verb),
                    })
            };
        Ok(Some(match self {
            Entry::Reveal { player, card } => {
                let owner = seat(*player)?;
                // A card brought in from outside the game (a wish's pick, a companion) is
                // revealed from the owner's sideboard.
                let card = find_card(owner, card, "reveal")?;
                Random::Reveal { owner, card }
            }
            &Entry::SubgameStarter(player) => Random::SubgameStarter(seat(player)?),
            &Entry::Flip { player, won } => Random::Flip {
                player: seat(player)?,
                won,
            },
            Entry::Pick { player, card } => {
                let owner = seat(*player)?;
                let card = find_card(owner, card, "pick")?;
                Random::Pick { owner, card }
            }
            &Entry::Throw { player, release } => Random::Throw {
                player: seat(player)?,
                release,
            },
            &Entry::Roll {
                player,
                sides,
                result,
            } => Random::Roll {
                player: seat(player)?,
                sides,
                result,
            },
            &Entry::Number {
                player,
                min,
                max,
                result,
            } => Random::Number {
                player: seat(player)?,
                min,
                max,
                result,
            },
            _ => return Ok(None),
        }))
    }
}

impl ReplayFile {
    /// How the recorded game was started.
    pub fn start(&self) -> Result<StartGame, SessionError> {
        self.check_mode()?;
        Ok(StartGame {
            seed: self.seed,
            format: self.format,
            decks: self.decks.clone(),
            humans: self.human_seats()?,
            agents: self
                .agents
                .iter()
                .map(|(seat, name)| Ok((replay_seat(*seat)?, name.clone())))
                .collect::<Result<_, SessionError>>()?,
            stops: self.stops,
            sideboards: self.sideboards.clone(),
            supplements: self.supplements.clone(),
            ante: self.ante,
        })
    }

    fn human_seats(&self) -> Result<Vec<Seat>, SessionError> {
        self.humans.iter().copied().map(replay_seat).collect()
    }

    /// The seat at `side` of the views the game published, which are the local human's (or
    /// the first seat's, in a game with no human): the position `side` after that seat in turn
    /// order, which is ascending seat order around the table.
    pub fn seat_of(&self, side: crate::protocol::Side) -> u8 {
        let seats = self.decks.len().max(1);
        let viewer = usize::from(self.human().unwrap_or(0));
        u8::try_from((viewer + side.index()) % seats).expect("a seat fits in u8")
    }

    /// The local human's seat, the first of [`ReplayFile::humans`], if any.
    pub fn human(&self) -> Option<u8> {
        self.humans.first().copied()
    }

    /// The agent that played the first AI seat: in a game a human played against the AI, the
    /// agent every AI seat played, which a report names. Empty in a file of no agent (a
    /// prepared game's).
    pub fn agent(&self) -> &str {
        self.agents.first().map_or("", |(_, name)| name.as_str())
    }

    /// The replay of a new game dealt from `start`'s seed, before its first decision.
    pub fn dealt(start: &StartGame) -> ReplayFile {
        let id = format_name::id(start.format).unwrap_or_default();
        ReplayFile {
            match_game: None,
            format_version: FORMAT_VERSION,
            legacy_waterbend: false,
            legacy_waterbend_mana: false,
            seed: start.seed,
            format: start.format,
            mode_id: id.to_owned(),
            modules: SavedModule::for_mode(id),
            decks: start.decks.clone(),
            sideboards: start.sideboards.clone(),
            supplements: start.supplements.clone(),
            ante: start.ante,
            humans: start.humans.iter().map(|seat| seat.get()).collect(),
            agents: (start.agents.iter())
                .map(|(seat, name)| (seat.get(), name.clone()))
                .collect(),
            stops: start.stops,
            chooser: None,
            carried_chooser: false,
            from: None,
            log: Vec::new(),
            commit: None,
            stalls: Vec::new(),
            setup: Vec::new(),
            edited: false,
            ended: false,
        }
    }

    /// The game's table and its state before the first decision, as the session deals it: in
    /// [`Small`](vellum_engine::Small) when the decks fit it, else in
    /// [`Large`](vellum_engine::Large) ([`Dealt`]). A fresh deal can use in-memory rules.
    /// [`Self::load`] and [`Self::start`] validate saved mode metadata before replay.
    pub fn setup(&self, cards: &'static CardTable) -> Result<(GameTable, Dealt), SessionError> {
        let lists = |lists: &[Vec<(u8, String)>]| {
            lists
                .iter()
                .map(|list| resolve_list(cards, list))
                .collect::<Result<Vec<_>, _>>()
        };
        let decks = lists(&self.decks)?;
        let sideboards = lists(&self.sideboards)?;
        let format = self.format;
        let brought = supplement::check_all(cards, format, decks.len(), &self.supplements)?;
        let supplements: Vec<_> = brought
            .iter()
            .map(vellum_module::BuiltSupplement::as_supplement)
            .collect();
        let built = if format.decks().contains(&vellum_module::DeckRole::Commander) {
            // A Commander game's sideboard lists hold each seat's one or two commanders first (CR
            // 903.3), and then its companion if it has one (CR 702.139a). No card that a partner
            // ability allows as the second commander has a companion ability.
            let companion = |&(_, name): &(u8, &'static str)| {
                cards.get(name).is_some_and(|def| {
                    let abilities = def.front().abilities;
                    abilities.iter().any(vellum_card::Ability::is_companion)
                })
            };
            let (commanders, companions): (Vec<_>, Vec<_>) = sideboards
                .iter()
                .map(|list| {
                    let later = list.iter().skip(1).position(companion);
                    list.split_at(later.map_or(list.len(), |i| i + 1))
                })
                .unzip();
            // The identity of two commanders is their combined one (CR 702.124c).
            let identity = |list: &[(u8, &'static str)]| {
                list.iter().fold(Colors::NONE, |all, &(_, name)| {
                    all.union(color_identity(name))
                })
            };
            let identities: Vec<Colors> = commanders.iter().map(|list| identity(list)).collect();
            let choices = (decks.iter().zip(&commanders))
                .map(|(deck, leaders)| commander_color_choices(deck, leaders))
                .collect();
            GameTable::with_supplements(
                format,
                cards,
                &decks.iter().map(Vec::as_slice).collect::<Vec<_>>(),
                &commanders,
                &companions,
                &identities,
                &supplements,
            )
            .map(|mut table| {
                table.limit_commander_colors(choices);
                table
            })
        } else {
            let decks: Vec<_> = decks.iter().map(Vec::as_slice).collect();
            let outside: Vec<_> = sideboards.iter().map(Vec::as_slice).collect();
            if supplements.is_empty() {
                GameTable::for_seats(format, cards, &decks, &outside)
            } else {
                GameTable::with_supplements(format, cards, &decks, &[], &outside, &[], &supplements)
            }
        };
        let mut table = built.map_err(table_error)?;
        supplement::register_sheets(&mut table, &brought);
        if self.ante {
            table.play_for_ante();
        }
        let profile = with_stops_for(
            vellum_engine::Profile::SMART,
            self.stops,
            &self.human_seats()?,
        );
        let state = perturb::new_game(&table, self.seed, profile)?;
        Ok((table, state))
    }

    /// Reads the file at `path`, upgraded to the format this build writes ([`crate::migrate`]).
    pub fn load(path: &Path, cards: &'static CardTable) -> Result<ReplayFile, SessionError> {
        let text = std::fs::read_to_string(path).map_err(SessionError::io(path))?;
        let file = serde_json::from_str(&text).map_err(|e| SessionError::BadReplay {
            reason: Msg::error_cause(e.to_string()),
        })?;
        crate::fault::before_replay(path);
        migrate::to_current(file, cards)
    }

    /// The file as it is written to disk.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SessionError> {
        self.check_mode()?;
        serde_json::to_vec(self).map_err(|e| SessionError::BadReplay {
            reason: Msg::error_cause(e.to_string()),
        })
    }

    /// Writes the file whole at `path` ([`write_atomic`]). A game in progress writes its file
    /// on a thread of its own instead (`ReplayWriter`); this is for tools and tests.
    pub fn save(&self, path: &Path) -> Result<(), SessionError> {
        write_atomic(path, &self.to_bytes()?).map_err(SessionError::io(path))
    }
}

fn replay_seat(seat: u8) -> Result<Seat, SessionError> {
    Seat::try_new(seat).ok_or_else(|| SessionError::BadReplay {
        reason: Msg::error_replay_no_seat(i64::from(seat)),
    })
}

/// Resolves each row to the same canonical identity used when dealing a replay.
pub(crate) fn resolve_list(
    cards: &CardTable,
    list: &[(u8, String)],
) -> Result<Vec<(u8, &'static str)>, SessionError> {
    list.iter()
        .map(|(count, name)| {
            cards
                .get(name)
                .map(|def| {
                    let marks = vellum_card::DeckEntry::read(name).colors;
                    (*count, vellum_card::marked_entry(def.name, marks))
                })
                .ok_or_else(|| SessionError::UnknownCard { name: name.clone() })
        })
        .collect()
}

/// Refuses to begin a game with an unfinished deck, in which a card that asks its player to mark
/// colors on it has none (CR 207.5).
pub(crate) fn refuse_unmarked(table: &GameTable) -> Result<(), SessionError> {
    match table.unmarked_card() {
        Some(card) => Err(SessionError::Deck {
            reason: Msg::error_cause(format!("{card} has no marked colors")),
        }),
        None => Ok(()),
    }
}

/// What a session says of a table it could not build.
#[expect(clippy::needless_pass_by_value, reason = "`map_err` gives the error")]
fn table_error(error: TableError) -> SessionError {
    match error {
        TableError::UnknownCard(name) => SessionError::UnknownCard {
            name: name.to_owned(),
        },
        TableError::SideboardTooLarge { player, count } => SessionError::Deck {
            reason: Msg::error_deck_sideboard_too_large(i64::from(player.get()), count as i64),
        },
        TableError::SecondDeck { count } => SessionError::Deck {
            reason: Msg::error_deck_second_deck(count as i64),
        },
        TableError::Seats { count } => SessionError::Deck {
            reason: Msg::error_cause(format!("{count} seats are too many or too few")),
        },
        TableError::UnknownAttraction(print) => SessionError::Deck {
            reason: Msg::error_deck_attraction_unknown(print.0.to_string()),
        },
        TableError::SharedSupplements => supplement::shared(),
        TableError::NotCompanion { player } => SessionError::Deck {
            reason: Msg::error_cause(format!(
                "seat {}'s card after its commander has no companion ability",
                player.get()
            )),
        },
        TableError::DeckColors { card } => SessionError::Deck {
            reason: Msg::error_cause(format!("{card} has the wrong number of marked colors")),
        },
        TableError::Commander { player, count } => SessionError::Deck {
            reason: Msg::error_cause(format!("seat {} has {count} commanders", player.get())),
        },
        TableError::Cost { card, unpayable } => SessionError::Deck {
            reason: Msg::error_deck_cost(card, format!("{unpayable:?}")),
        },
        TableError::Trigger { card, unmatched } => SessionError::Deck {
            reason: Msg::error_deck_trigger(card, format!("{unmatched:?}")),
        },
        TableError::Static { card, unapplied } => SessionError::Deck {
            reason: Msg::error_deck_static(card, format!("{unapplied:?}")),
        },
        TableError::Unlisted { card, creates } => SessionError::Deck {
            reason: Msg::error_deck_unlisted(card, creates.to_string()),
        },
        TableError::Zone { card } => SessionError::Deck {
            reason: Msg::error_deck_zone(card),
        },
        TableError::Granted { card } => SessionError::Deck {
            reason: Msg::error_deck_granted(card),
        },
        TableError::Players { card } => SessionError::Deck {
            reason: Msg::error_deck_players(card),
        },
        TableError::Replacement { card, unreplaced } => SessionError::Deck {
            reason: Msg::error_deck_replacement(card, format!("{unreplaced:?}")),
        },
        TableError::Rule { card, unchecked } => SessionError::Deck {
            reason: Msg::error_deck_rule(card, format!("{unchecked:?}")),
        },
        TableError::Subtypes { count } => SessionError::Deck {
            reason: Msg::error_deck_subtypes(count as i64),
        },
        TableError::ManaChange { card } => SessionError::Deck {
            reason: Msg::error_deck_mana_change(card),
        },
        TableError::ManaValue { card } => SessionError::Deck {
            reason: Msg::error_deck_mana_value(card),
        },
    }
}

/// Writes `bytes` to `path` so that a reader, or the next run after a crash or a power loss,
/// sees either the old file or the new one whole: to `<name>.partial` beside it first, synced to
/// disk, then renamed over `path`, and on Unix the folder synced so that the rename is on disk
/// too. A leftover `.partial` file is never taken for a replay, which ends in `.json`.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let partial = path.with_extension("partial");
    let mut file = std::fs::File::create(&partial)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&partial, path)?;
    #[cfg(unix)]
    if let Some(folder) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::File::open(folder)?.sync_all()?;
    }
    Ok(())
}

/// The color identity the card store gives the card `name` (CR 903.4), or no colors for a card
/// it lacks.
fn color_identity(name: &str) -> Colors {
    let Some(record) = vellum_card_store::STORE.card(name) else {
        return Colors::NONE;
    };
    engine_colors(record.color_identity())
}

/// The card store's `colors` as the engine has them.
fn engine_colors(colors: vellum_card_store::ColorSet) -> Colors {
    vellum_card_store::Color::ALL
        .into_iter()
        .zip(Colors::EACH)
        .filter(|&(color, _)| colors.contains(color))
        .fold(Colors::NONE, |all, (_, colors)| all.union(colors))
}

/// The colors a seat may choose for a commander that asks for one, those that let it lead `deck`
/// (CR 903.4b).
fn commander_color_choices(deck: &[(u8, &'static str)], leaders: &[(u8, &'static str)]) -> Colors {
    use vellum_card_store::facts::deck_colors::{
        chooses_color, marked_colors, recorded_deck_color_choices,
    };

    let store = &vellum_card_store::STORE;
    let records: Vec<_> = leaders
        .iter()
        .filter_map(|&(_, name)| store.card(name))
        .collect();
    if !records.iter().any(chooses_color) {
        return Colors::NONE;
    }
    if records.len() != leaders.len() {
        return Colors::ALL;
    }
    let library: Vec<_> = deck
        .iter()
        .filter_map(|&(_, entry)| {
            let (name, marks) = marked_colors(entry);
            store.card(name).map(|card| (card, marks))
        })
        .collect();
    engine_colors(recorded_deck_color_choices(&records, &library))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vellum_card::throw::Release;
    use vellum_engine::card::{CardDef, Face, Types};

    #[test]
    fn a_saved_throw_preserves_the_player_and_release() {
        static CARD: CardDef = Face {
            types: Types::ARTIFACT,
            has_mana_cost: true,
            ..Face::EMPTY
        }
        .named("Test Artifact")
        .card();
        static CARDS: CardTable = CardTable::new(&[&CARD]);
        let table = GameTable::new(
            Format::CONSTRUCTED,
            &CARDS,
            [&[(40, "Test Artifact")], &[(40, "Test Artifact")]],
        )
        .unwrap();
        let outcome = Random::Throw {
            player: Seat::P1,
            release: Release {
                x: -7200,
                y: 11_250,
                vx: 318,
                vy: -610,
                yaw: -12_345,
            },
        };
        let saved = serde_json::to_string(&Entry::of(&table, outcome)).unwrap();
        let loaded: Entry = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded.random(&table).unwrap(), Some(outcome));
    }
}
