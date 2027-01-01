//! Scenario actions from a game played some other way: the inverse of [`answer`](crate::answer),
//! and the actions as a card file's scenarios spell them, so that a game an agent or a fuzzer
//! played (a shrunk fuzz failure, an exhaustive search's failure) can be pasted into a card's
//! scenarios.

use vellum_card::{ChosenKind, Purpose};
use vellum_engine::card::{Castings, FaceIx, ObjectAbility};
use vellum_engine::chosen::{BASIC_LAND_TYPES, CARD_TYPES, ChosenValue, PARITIES};
use vellum_engine::{Choice, Decision, DecisionKind, GameTable, Layout, Opt, Seat, State};

use std::fmt::Write;

use crate::run::answer::{departed_source_name, further_land, other_land_face, trigger_identity};
use crate::{Action, GameFormat, Permanent, Pick, Scenario};

/// The action that takes candidate `c` of `d` in a scenario, where the scenario vocabulary
/// can name it: choosing play or draw and spending floating mana have no
/// action. A pick by name takes the first candidate of that name, which need not be `c`:
/// compare [`answer`](crate::answer) of the result with `c` to tell.
pub fn script<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    c: Choice,
) -> Option<Action> {
    let player = d.decider;
    if d.kind != DecisionKind::Priority {
        return pick(t, s, d, c).map(|pick| Action::answer(player, d.kind, pick));
    }
    let card = |slot| s.name(t, slot);
    Some(match d.candidates.option(c)? {
        Opt::Pass => Action::pass(player),
        Opt::PlayLand(slot) => Action::PlayLand {
            player,
            card: card(slot),
        },
        Opt::PlayLandFace { slot, face } => Action::PlayLand {
            player,
            card: further_land(t, s, slot, face)?,
        },
        Opt::Cast { slot, how } => Action::Cast {
            player,
            card: card(slot),
            face: how.face(),
            costs: how.costs(),
        },
        Opt::Activate { slot, ability } => Action::Activate {
            player,
            card: card(slot),
            ability,
        },
        Opt::TurnFaceUp(slot) => Action::TurnFaceUp {
            player,
            card: card(slot),
        },
        Opt::Unlock { slot, door } => Action::Unlock {
            player,
            card: card(slot),
            door: s.copiable(slot).turned(t, door.face()).name(t),
        },
        Opt::Companion => Action::Companion { player },
        Opt::PayLifeForMana { life, color } => Action::PayLifeForMana {
            player,
            life,
            color,
        },
        Opt::CancelDelayed(at) => Action::CancelDelayed {
            player,
            card: s.delayed_card(t, at),
        },
        Opt::EndEffect(at) => Action::EndEffect {
            player,
            card: s.effect_card(t, at),
        },
        Opt::PlotTop(slot) => Action::PlotTop {
            player,
            card: card(slot),
        },
        _ => return None,
    })
}

/// Candidate `c` of `d`, a decision other than priority, as a pick, where the scenario
/// vocabulary can name it. The pick may name an earlier candidate too, of the same name.
pub(crate) fn pick<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    c: Choice,
) -> Option<Pick> {
    let asked = crate::run::answer::asked_position(t, s);
    pick_named(t, asked.as_deref().unwrap_or(s), d, c)
}

/// [`pick`], where `s` holds the names of the cards that `d` offers.
fn pick_named<L: Layout>(t: &GameTable, s: &State<L>, d: &Decision<L>, c: Choice) -> Option<Pick> {
    // A door option names its Room, so this comes before the picks of an object by name.
    if d.prompt.purpose == Purpose::Door
        && let Some(Opt::Unlock { slot, door } | Opt::Lock { slot, door }) = d.candidates.option(c)
    {
        return Some(Pick::Door {
            card: s.name(t, slot),
            door: s.copiable(slot).turned(t, door.face()).name(t),
        });
    }
    if let Some(Opt::Cast { slot, how }) = d.candidates.option(c) {
        let (face, costs) = how.parts();
        return Some(Pick::Cast {
            card: s.name(t, slot),
            face,
            costs,
        });
    }
    if let Some(Opt::Attack {
        slot,
        band: Some(first),
    }) = d.candidates.option(c)
    {
        return Some(Pick::Band {
            card: s.name(t, slot),
            first: (first != slot).then(|| s.name(t, first)),
        });
    }
    if let Some(Opt::AttackAll(slot)) = d.candidates.option(c) {
        return Some(Pick::AttackAll {
            card: s.name(t, slot),
        });
    }
    if let Some(card) = d
        .candidates
        .option(c)
        .and_then(|o| other_land_face(t, s, o))
    {
        return Some(Pick::Card { card });
    }
    let named = d
        .candidates
        .object(c)
        .or_else(|| d.candidates.option(c)?.object_named(s));
    if let Some(slot) = named {
        let card = (d.candidates.option(c))
            .and_then(|o| departed_source_name(t, s, o))
            .unwrap_or_else(|| s.name(t, slot));
        if let Some(identity) = d
            .candidates
            .option(c)
            .and_then(|o| trigger_identity(t, s, o))
            && (0..d.len() as u16).map(Choice).any(|other| {
                let Some(option) = d.candidates.option(other) else {
                    return false;
                };
                trigger_identity(t, s, option).is_some_and(|other| other != identity)
                    && option
                        .object_named(s)
                        .is_some_and(|slot| s.name(t, slot) == card)
            })
        {
            let (card, ability) = identity;
            return Some(Pick::Trigger { card, ability });
        }
        return Some(Pick::Card { card });
    }
    Some(match d.candidates.option(c)? {
        Opt::Pass => Pick::Pass,
        Opt::Yes => Pick::Yes,
        Opt::No => Pick::No,
        Opt::Keep => Pick::Keep,
        Opt::Mulligan => Pick::Mulligan,
        Opt::FreeMulligan => Pick::FreeMulligan,
        Opt::Done => Pick::Done,
        Opt::Number(n) if d.prompt.purpose == Purpose::Wish => Pick::Card {
            card: t
                .def(t.sideboard_card::<L::Card>(
                    d.player,
                    vellum_engine::UnsignedNumber::to_u8_saturating(n),
                )?)
                .name,
        },
        // A card name of the game is a card, which the oracles name; "another card" stays a
        // number, which they read as a name no card of the scenario has.
        Opt::Number(n)
            if matches!(
                d.prompt.purpose,
                Purpose::CardName | Purpose::CardNameOfKind
            ) =>
        {
            let n = vellum_engine::UnsignedNumber::to_u16_saturating(n);
            match ChosenValue::<L>::of_number(ChosenKind::CardName, n)
                .and_then(|value| value.card_name(t))
            {
                Some(card) => Pick::Card { card },
                None => Pick::Number { n: u64::from(n) },
            }
        }
        Opt::Number(n) => {
            let number = vellum_engine::UnsignedNumber::to_u64(n);
            u8::try_from(number)
                .ok()
                .and_then(|small| value_name(t, s, d, small))
                .map_or(Pick::Number { n: number }, |name| Pick::Named { name })
        }
        Opt::Plan(i) => Pick::Plan {
            i: u16::try_from(Into::<usize>::into(i)).ok()?,
        },
        Opt::Player(player) | Opt::AttackPlayer(player) => Pick::Player { player },
        Opt::Defender(None) => Pick::DefendingPlayer,
        _ => return None,
    })
}

/// The name of the creature type, basic land type or card type a decision of `d` numbers `n`,
/// as [`Pick::Named`] picks it: the oracles name the type, not Vellum's number for it. A color stays a number, which they
/// read in the rules' order, a word of a text change a number, which the harness reads in
/// Vellum's order, and a card name a card ([`Pick::Card`]).
pub(crate) fn value_name<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    n: u8,
) -> Option<&'static str> {
    if d.prompt.purpose == Purpose::Dungeon {
        return t.dungeon::<L::Card>(n).map(|(_, def)| def.name);
    }
    if let Purpose::CreateTokenKind | Purpose::CardToCopy = d.prompt.purpose {
        return t.offered_token(d.prompt, n).map(|def| def.name);
    }
    if d.prompt.purpose == Purpose::Room {
        let (_, def) = t.dungeon::<L::Card>(s.dungeon_place(d.player).dungeon())?;
        return def.faces[0]
            .abilities
            .iter()
            .filter_map(vellum_engine::card::Ability::room_of)
            .nth(usize::from(n))
            .map(|room| room.name);
    }
    let kind = ChosenKind::of_purpose(d.prompt.purpose)?;
    Some(match ChosenValue::<L>::of_number(kind, n.into())? {
        ChosenValue::Color(_)
        | ChosenValue::ColorAndCreatureType { .. }
        | ChosenValue::Name(_)
        | ChosenValue::Word(_)
        | ChosenValue::Player(_)
        | ChosenValue::TwoPlayers(_)
        | ChosenValue::WordOf { .. }
        | ChosenValue::Keywords { .. }
        | ChosenValue::Number(_) => return None,
        ChosenValue::Artifacts => "Artifacts",
        ChosenValue::BasicLandType(n) | ChosenValue::SecondBasicLandType(n) => {
            BASIC_LAND_TYPES[usize::from(n)]
        }
        ChosenValue::NonbasicLandType(n) => vellum_engine::chosen::nonbasic_land_type(n)?.name(),
        ChosenValue::LandType(n) => vellum_engine::chosen::land_type(n)?.name(),
        ChosenValue::CardType(n) => CARD_TYPES[usize::from(n)].1,
        ChosenValue::Parity(n) => PARITIES[usize::from(n)],
        ChosenValue::Direction(n) => vellum_engine::chosen::DIRECTIONS[usize::from(n)],
        ChosenValue::Anchor(n) => t.anchor(n)?.word(),
        ChosenValue::CreatureType(Some(n)) => t
            .subtypes()
            .subtype(n)
            .map_or("Another creature type", |subtype| subtype.name()),
        ChosenValue::CreatureType(None) => "Another creature type",
        ChosenValue::PlaneswalkerType(n) => n
            .and_then(|n| t.subtypes().subtype(n))
            .map_or("Another planeswalker type", |subtype| subtype.name()),
    })
}

/// `action` as a card file's scenarios write it.
pub fn source(action: &Action) -> String {
    let seat = |p: Seat| format!("P{}", p.get());
    match *action {
        Action::PlayLand { player, card } => {
            format!(
                "Action::PlayLand {{ player: {}, card: {card:?} }}",
                seat(player)
            )
        }
        Action::Cast {
            player,
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        } => format!("Action::cast({}, {card:?})", seat(player)),
        Action::Cast {
            player,
            card,
            face,
            costs,
        } => {
            let (face, costs) = casting_source(face, costs);
            format!(
                "Action::Cast {{ player: {}, card: {card:?}, face: {face}, costs: {costs} }}",
                seat(player)
            )
        }
        Action::Activate {
            player,
            card,
            ability: ObjectAbility::Own(i),
        } => format!("Action::activate({}, {card:?}, {})", seat(player), i.get()),
        Action::Activate {
            player,
            card,
            ability: ObjectAbility::Granted(k),
        } => format!("Action::activate_granted({}, {card:?}, {k})", seat(player)),
        Action::Activate {
            player,
            card,
            ability: ObjectAbility::Merged(place, i),
        } => format!(
            "Action::activate_merged({}, {card:?}, {place}, {})",
            seat(player),
            i.get()
        ),
        Action::Activate {
            player,
            card,
            ability: ability @ (ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_)),
        } => {
            format!(
                "Action::Activate {{ player: {}, card: {card:?}, ability: vellum_card::ObjectAbility::{ability:?} }}",
                seat(player)
            )
        }
        Action::TurnFaceUp { player, card } => {
            format!(
                "Action::TurnFaceUp {{ player: {}, card: {card:?} }}",
                seat(player)
            )
        }
        Action::Unlock { player, card, door } => format!(
            "Action::Unlock {{ player: {}, card: {card:?}, door: {door:?} }}",
            seat(player)
        ),
        Action::PlotTop { player, card } => format!(
            "Action::PlotTop {{ player: {}, card: {card:?} }}",
            seat(player)
        ),
        Action::CancelDelayed { player, card } => format!(
            "Action::CancelDelayed {{ player: {}, card: {card:?} }}",
            seat(player)
        ),
        Action::EndEffect { player, card } => format!(
            "Action::EndEffect {{ player: {}, card: {card:?} }}",
            seat(player)
        ),
        Action::PayLifeForMana {
            player,
            life,
            color,
        } => format!(
            "Action::PayLifeForMana {{ player: {}, life: {life}, color: ManaColor::{color:?} }}",
            seat(player)
        ),
        Action::Companion { player } => {
            format!("Action::Companion {{ player: {} }}", seat(player))
        }
        Action::Resolve => "Action::Resolve".to_owned(),
        Action::Concede { player } => format!("Action::Concede {{ player: {} }}", seat(player)),
        Action::AdvanceTo { turn, step } => {
            format!("Action::AdvanceTo {{ turn: {turn}, step: TurnStep::{step:?} }}")
        }
        Action::Answer {
            player,
            pick: Pick::Pass,
            kind: DecisionKind::Priority,
        } => format!("Action::pass({})", seat(player)),
        Action::Answer {
            player,
            kind,
            pick: Pick::Card { card },
        } => format!(
            "Action::choose({}, DecisionKind::{kind:?}, {card:?})",
            seat(player)
        ),
        Action::Answer {
            player,
            pick: Pick::Trigger { card, ability },
            ..
        } => format!(
            "Action::order_trigger({}, {card:?}, {ability})",
            seat(player)
        ),
        Action::Answer {
            player,
            kind,
            pick: Pick::Cast { card, face, costs },
        } => {
            let (face, costs) = casting_source(face, costs);
            format!(
                "Action::answer({}, DecisionKind::{kind:?}, Pick::Cast {{ card: {card:?}, face: {face}, costs: {costs} }})",
                seat(player)
            )
        }
        Action::Answer { player, kind, pick } => {
            let pick = match pick {
                Pick::Player { player } => format!("Pick::Player {{ player: {} }}", seat(player)),
                pick => format!("Pick::{pick:?}"),
            };
            format!(
                "Action::answer({}, DecisionKind::{kind:?}, {pick})",
                seat(player)
            )
        }
        Action::Assert { assertion } => crate::assertion_source::source(assertion),
    }
}

fn face_source(face: FaceIx) -> String {
    match face {
        FaceIx::FRONT => "FaceIx::FRONT".to_owned(),
        FaceIx::BACK => "FaceIx::BACK".to_owned(),
        _ => format!("FaceIx::of_index({})", face.get()),
    }
}

fn casting_source(face: FaceIx, costs: Castings) -> (String, String) {
    let costs = match costs {
        Castings::NONE => "Castings::NONE".to_owned(),
        Castings::ESCAPE => "Castings::ESCAPE".to_owned(),
        Castings::FREE => "Castings::FREE".to_owned(),
        _ => {
            let mut indices = costs.indices();
            let mut expr = match indices.next() {
                Some(first) => format!("Castings::only({})", first.get()),
                None => "Castings::NONE".to_owned(),
            };
            for next in indices {
                let _ = write!(expr, ".with({})", next.get());
            }
            if costs.is_free() {
                expr.push_str(".with_free()");
            }
            if costs.escapes() {
                expr.push_str(".with_escape()");
            }
            if costs.retraces() {
                expr.push_str(".with_retrace()");
            }
            if costs.has_granted_mayhem() {
                expr.push_str(".with_mayhem()");
            }
            if costs.has_granted_harmonize() {
                expr.push_str(".with_harmonize()");
            }
            if costs.discards_instead() {
                expr.push_str(".with_discard_instead()");
            }
            if costs.has_granted_emerge() {
                expr.push_str(".with_emerge()");
            }
            if let Some(way) = costs.added_way() {
                let _ = write!(expr, ".with_added_way({way})");
            }
            if let Some(number) = costs.granted_keyed() {
                let _ = write!(expr, ".with_keyed({number})");
            }
            expr
        }
    };
    (face_source(face), costs)
}

/// The setup of `scenario` as a card file's scenarios write it: `Scenario::new` and its
/// builder calls, each zone that holds a card, but not its actions.
pub fn setup_source(scenario: &Scenario) -> String {
    let setup = &scenario.setup;
    let mut text = format!("Scenario::new({:?})\n", scenario.name);
    let _ = writeln!(
        text,
        "    .seed({})\n    .at({}, P{}, TurnStep::{:?})",
        setup.seed,
        setup.turn,
        setup.active.get(),
        setup.step
    );
    if setup.seats != 2 {
        let _ = writeln!(text, "    .seats({})", setup.seats);
    }
    if !setup.rolls.is_empty() {
        let _ = writeln!(text, "    .rolls(&{:?})", setup.rolls);
    }
    if !setup.throws.is_empty() {
        text.push_str("    .throws(&[\n");
        for release in setup.throws {
            let _ = writeln!(text, "        vellum_card::throw::{release:?},");
        }
        text.push_str("    ])\n");
    }
    if setup.format != GameFormat::Constructed {
        let _ = writeln!(text, "    .format(GameFormat::{:?})", setup.format);
    }
    if let Some(teams) = setup.teams {
        teams_source(&mut text, teams);
    }
    if setup.ante {
        text.push_str("    .for_ante()\n");
    }
    match setup.day_night {
        vellum_card::TimeOfDay::Day => text.push_str("    .day()\n"),
        vellum_card::TimeOfDay::Night => text.push_str("    .night()\n"),
        vellum_card::TimeOfDay::Neither => {}
    }
    for (p, player) in setup.seated() {
        player_source(&mut text, p, player, setup.format);
    }
    if let Some(shared) = setup.shared {
        let _ = writeln!(text, "    .shared_library(&{:?})", shared.library);
        if !shared.graveyard.is_empty() {
            let _ = writeln!(text, "    .shared_graveyard(&{:?})", shared.graveyard);
        }
    }
    text
}

fn player_source(text: &mut String, p: Seat, player: &crate::PlayerSetup, format: GameFormat) {
    let p = p.get();
    if player.life != format.starting_life() {
        let _ = writeln!(text, "    .life(P{p}, {})", player.life);
    }
    if player.speed != 0 {
        let _ = writeln!(text, "    .speed(P{p}, {})", player.speed);
    }
    if player.ring_level != 0 {
        let _ = writeln!(text, "    .ring_level(P{p}, {})", player.ring_level);
    }
    if let Some(card) = player.ring_bearer {
        let _ = writeln!(text, "    .ring_bearer(P{p}, {card:?})");
    }
    if !player.counters.is_empty() {
        let counters: Vec<String> = player
            .counters
            .iter()
            .map(|c| {
                format!(
                    "Counters {{ kind: CounterKind::{:?}, count: {} }}",
                    c.kind, c.count
                )
            })
            .collect();
        let _ = writeln!(
            text,
            "    .player_counters(P{p}, &[{}])",
            counters.join(", ")
        );
    }
    if !player.battlefield.is_empty() {
        let _ = writeln!(text, "    .battlefield(P{p}, &{:?})", player.battlefield);
    }
    if !player.permanents.is_empty() {
        let permanents: Vec<String> = player.permanents.iter().map(permanent_source).collect();
        let _ = writeln!(text, "    .permanents(P{p}, &[{}])", permanents.join(", "));
    }
    for (zone, cards) in [
        ("hand", player.hand),
        ("graveyard", player.graveyard),
        ("exile", player.exile),
        ("ante", player.ante),
        ("library", player.library),
        ("sideboard", player.sideboard),
    ] {
        if !cards.is_empty() {
            let _ = writeln!(text, "    .{zone}(P{p}, &{cards:?})");
        }
    }
    if let Some(card) = player.companion {
        let _ = writeln!(text, "    .companion(P{p}, {card:?})");
    }
    for card in player.commanders.into_iter().flatten() {
        let _ = writeln!(text, "    .commander(P{p}, {card:?})");
    }
    if !player.command.is_empty() {
        let _ = writeln!(text, "    .command_zone(P{p}, &{:?})", player.command);
    }
    if player.commander_color != vellum_card::Colors::NONE {
        let color = vellum_card::naming::colors(player.commander_color).concat();
        let _ = writeln!(
            text,
            "    .commander_color(P{p}, Colors::{})",
            color.to_uppercase()
        );
    }
    draft_notes_source(text, p, player.draft_notes);
    if !player.supplement.sheets.is_empty() {
        let sheets: Vec<String> = (player.supplement.sheets.iter())
            .map(|sheet| format!("SheetId::new({})", sheet.number()))
            .collect();
        let _ = writeln!(text, "    .sticker_sheets(P{p}, &[{}])", sheets.join(", "));
    }
    if player.commander_casts > 0 {
        let _ = writeln!(
            text,
            "    .commander_casts(P{p}, {})",
            player.commander_casts
        );
    }
    for (owner, &damage) in player.commander_damage.iter().enumerate() {
        if damage > 0 {
            let _ = writeln!(text, "    .commander_damage(P{p}, P{owner}, {damage})");
        }
    }
}

/// What a player noted in a draft as its setup's builder writes it, if they noted anything.
fn teams_source(text: &mut String, teams: crate::TeamRules) {
    let crate::TeamRules {
        of_seat,
        shared_turns,
        shared_totals,
        leaders,
        hands,
        first_team_skips_draw,
        deploy_creatures,
    } = teams;
    let _ = writeln!(
        text,
        "    .teams(TeamRules {{\n        of_seat: {of_seat:?},\n        \
         shared_turns: {shared_turns},\n        shared_totals: {shared_totals},\n        \
         leaders: {leaders:?},\n        hands: TeamHands::{hands:?},\n        \
         first_team_skips_draw: {first_team_skips_draw},\n        \
         deploy_creatures: {deploy_creatures},\n    }})"
    );
}

fn draft_notes_source(text: &mut String, p: u8, notes: &[vellum_card::DraftNotes]) {
    if notes.is_empty() {
        return;
    }
    let records: Vec<String> = (notes.iter())
        .map(|noted| {
            let types: Vec<String> = (noted.creature_types.iter())
                .map(|noted| format!("Subtype::{noted:?}"))
                .collect();
            format!(
                "DraftNotes {{ card: {:?}, names: &{:?}, removed: {}, highest: {}, players: {}, colors: Colors({}), creature_types: &[{}], removed_face_up: &{:?}, guessed: {}, exiled: &{:?} }}",
                noted.card,
                noted.names,
                noted.removed,
                noted.highest,
                noted.players,
                noted.colors.0,
                types.join(", "),
                noted.removed_face_up,
                noted.guessed,
                noted.exiled
            )
        })
        .collect();
    let _ = writeln!(text, "    .noted_draft(P{p}, &[{}])", records.join(", "));
}

/// A permanent of a setup as its builder writes it.
fn permanent_source(b: &Permanent) -> String {
    let mut text = if b.token {
        format!("Permanent::token({:?})", b.card)
    } else {
        format!("Permanent::new({:?})", b.card)
    };
    match b.face {
        FaceIx::FRONT => {}
        FaceIx::BACK => text.push_str(".transformed()"),
        FaceIx::DOWN_WARD if b.manifested => text.push_str(".cloaked()"),
        FaceIx::DOWN if b.manifested => text.push_str(".manifested()"),
        FaceIx::DOWN => text.push_str(".face_down()"),
        face => text = format!("Permanent {{ face: {}, ..{text} }}", face_source(face)),
    }
    if b.tapped {
        text.push_str(".tapped()");
    }
    if b.sick {
        text.push_str(".sick()");
    }
    if let Some(c) = b.counters {
        let _ = write!(text, ".counters(CounterKind::{:?}, {})", c.kind, c.count);
    }
    if !b.exiled_with.is_empty() {
        let _ = write!(text, ".exiled_with(&{:?})", b.exiled_with);
    }
    text
}
