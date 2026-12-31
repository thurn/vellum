//! Openings in which a permanent acts or day and night change: a creature crews Smuggler's
//! Copter or saddles Caustic Bronco, the card's own crew or saddle ability resolves, and day
//! becomes night as the opponent's turn begins after a turn without spells (see CR 502.2). And
//! the ways a player bends without a spell: Giant Koi's waterbend and Fire Sages's firebending.
//! A player solves a Case at the end of their turn.

use vellum_card::{Act, Acts, CardDef, Filter, ManaCost, Seat, TimeOfDay, Trigger};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1};

use super::{Opening, Recipe};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::{names, props};

/// Each act that some opening performs, here or in [`super::spells::act`]. Milling has a recipe of
/// its own ([`recipes`]).
const ALL: [Act; 40] = [
    Act::Scry,
    Act::Surveil,
    Act::SearchOwnLibrary,
    Act::Crews,
    Act::Saddles,
    Act::BecomesCrewed,
    Act::BecomesSaddled,
    Act::DayNightChanges,
    Act::Airbends,
    Act::Earthbends,
    Act::Firebends,
    Act::Waterbends,
    Act::ActivatesExhaust,
    Act::ActivatesAbility,
    Act::ActivatesBySacrifice,
    Act::ActivatesWithoutTap,
    Act::SolvesCase,
    Act::ExploresLand,
    Act::ExploresNonland,
    Act::Discovers,
    Act::Proliferates,
    Act::ShuffleLibrary,
    Act::ShuffleLibraryByOwnEffect,
    Act::ActivatesNinjutsu,
    Act::ActivatesLoyalty,
    Act::ActivatesBoast,
    Act::ActivatesPowerUp,
    Act::ActivatesOutlast,
    Act::ActivatesEmbalm,
    Act::ActivatesEternalize,
    Act::PaysLife,
    Act::Foretells,
    Act::Investigate,
    Act::CountersSpell,
    Act::Champions,
    Act::Clashes,
    Act::WinsClash,
    Act::FacesDilemma,
    Act::Connives,
    Act::Randomizes,
];

/// How each of `acts` that some opening performs happens, for the players of `event`. Cards that
/// `filter` accepts are milled two at a time.
pub(super) fn recipes(event: Trigger, acts: Acts, filter: Filter) -> Vec<Recipe> {
    if acts.is_only(Act::Milled) {
        return super::triggers::on(event, |player| Recipe::MillBatch(player, filter));
    }
    ALL.into_iter()
        .filter(|&act| acts.has(act))
        .flat_map(|act| super::triggers::on(event, move |player| Recipe::Act(player, act)))
        .collect()
}

/// `player`'s permanent performs `act`, or day becomes night: `None` for a player's act
/// which a spell performs ([`super::spells::act`]).
///
/// A permanent's acts are played by player 0 only. The opponent starts with creatures of their
/// own, so their crew or saddle payment would be a choice among several creatures, which
/// neither oracle harness answers yet; player 0's is the card alone, or a vanilla 2/2.
#[allow(clippy::too_many_lines, reason = "each act has an arm of its own")]
pub(super) fn act(def: &'static CardDef, place: Place, player: Seat, act: Act) -> Option<Opening> {
    if player != P0 && Acts::OBJECTS.has(act) {
        return None;
    }
    match act {
        // Smuggler's Copter's third ability is crew 1, and Caustic Bronco's second saddle 3.
        Act::Crews => Some(activate_other(
            def,
            place,
            player,
            ("crew a Vehicle", names::SMUGGLERS_COPTER, 2),
        )),
        Act::Saddles => Some(activate_other(
            def,
            place,
            player,
            ("saddle a Mount", names::CAUSTIC_BRONCO, 1),
        )),
        Act::BecomesCrewed => activate_own(def, place, player, "become crewed", |ability| {
            ability.is_crew()
        }),
        Act::BecomesSaddled => activate_own(def, place, player, "become saddled", |ability| {
            ability.saddle_value().is_some()
        }),
        Act::DayNightChanges => {
            let mut out = Opening::new(def, place, "day becomes night");
            out.start.setup.day_night = TimeOfDay::Day;
            out.stimuli
                .push(Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep));
            Some(out)
        }
        // Giant Koi's first ability is waterbend {3}, paid with three Islands or by tapping.
        Act::Waterbends => {
            let mut out = activate_other(def, place, player, ("waterbend", names::GIANT_KOI, 0));
            for _ in 0..3 {
                out.permanent(player, names::ISLAND);
            }
            Some(out)
        }
        // Fire Sages has firebending 1 and attacks.
        Act::Firebends => {
            let mut out = Opening::new(def, place, "firebend");
            out.permanent(player, names::FIRE_SAGES);
            out.admit(def, names::FIRE_SAGES);
            let turn = if player == P0 { TURN } else { LAST_TURN };
            out.stimuli
                .push(Stimulus::PassUntil(turn, TurnStep::EndOfCombat));
            out.stimuli.push(Stimulus::Keep);
            Some(out)
        }
        // Mai, Jaded Edge's second ability is an exhaust ability that costs {3}.
        Act::ActivatesExhaust => {
            let mai = ("activate an exhaust ability", names::MAI_JADED_EDGE, 1);
            let mut out = activate_other(def, place, player, mai);
            for _ in 0..3 {
                out.permanent(player, names::MOUNTAIN);
            }
            Some(out)
        }
        // Prodigal Sorcerer's ability deals 1 damage to any target, here the other player's 2/1.
        Act::ActivatesAbility => {
            let pings = ("activate an ability", names::PRODIGAL_SORCERER, 0);
            let mut out = activate_other(def, place, player, pings);
            let other = if player == P0 { P1 } else { P0 };
            out.permanent(other, props::VANILLA.card);
            out.aim(player, props::VANILLA.card);
            Some(out)
        }
        // Mogg Fanatic sacrifices itself to deal 1 damage to any target.
        Act::ActivatesBySacrifice => {
            let throws = ("sacrifice to activate an ability", names::MOGG_FANATIC, 0);
            let mut out = activate_other(def, place, player, throws);
            let other = if player == P0 { P1 } else { P0 };
            out.permanent(other, props::VANILLA.card);
            out.aim(player, props::VANILLA.card);
            Some(out)
        }
        // Dragon Engine is an artifact creature with "{2}: This creature gets +1/+0".
        Act::ActivatesWithoutTap => {
            let pumps = ("activate an ability without {T}", names::DRAGON_ENGINE, 0);
            let mut out = activate_other(def, place, player, pumps);
            for _ in 0..2 {
                out.permanent(player, names::MOUNTAIN);
            }
            Some(out)
        }
        // Higure, the Still Wind's first ability is ninjutsu {2}{U}{U}.
        Act::ActivatesNinjutsu => Some(super::opening::ninjutsu_opening(
            def,
            place,
            player,
            "activate a ninjutsu ability",
        )),
        Act::Foretells => Some(super::opening::foretell::opening(
            def,
            place,
            player,
            2,
            "foretell a card",
        )),
        Act::ActivatesBoast => Some(boast(def, place, player, 1)),
        Act::ActivatesPowerUp => Some(power_up(def, place, player, 5)),
        Act::ActivatesOutlast => outlast(def, place, player),
        // Sacred Cat's first ability is embalm {W}, and Proven Combatant's eternalize {4}{U}{U}.
        Act::ActivatesEmbalm => Some(graveyard_copy(
            def,
            place,
            player,
            ("activate an embalm ability", names::SACRED_CAT),
            (1, names::PLAINS),
        )),
        Act::ActivatesEternalize => Some(graveyard_copy(
            def,
            place,
            player,
            ("activate an eternalize ability", names::PROVEN_COMBATANT),
            (6, names::ISLAND),
        )),
        // Chandra, Novice Pyromancer's first ability is +1 and has no target.
        Act::ActivatesLoyalty => Some(activate_other(
            def,
            place,
            player,
            (
                "activate a loyalty ability",
                names::CHANDRA_NOVICE_PYROMANCER,
                0,
            ),
        )),
        // Griselbrand's ability costs 7 life and no mana.
        Act::PaysLife => Some(activate_other(
            def,
            place,
            player,
            ("pay life", names::GRISELBRAND, 0),
        )),
        // Case of the Crimson Pulse is solved at the end of a turn its controller ends with no
        // cards in hand.
        Act::SolvesCase => {
            let mut out = Opening::new(def, place, "solve a Case");
            out.permanent(player, names::CASE_OF_THE_CRIMSON_PULSE);
            out.admit(def, names::CASE_OF_THE_CRIMSON_PULSE);
            let turn = if player == P0 { TURN } else { LAST_TURN };
            out.stimuli.push(Stimulus::PassUntil(turn, TurnStep::End));
            out.stimuli.push(Stimulus::Keep);
            Some(out)
        }
        Act::CountersSpell => Some(counter_a_spell(def, place, player)),
        Act::Champions => champion(def, place, player),
        // The rules library plays an exhaust mana ability, which a player floats by hand. What
        // hears any mana ability hears the other activations too, which have openings above.
        Act::ActivatesExhaustMana
        | Act::Scry
        | Act::ScryBottom
        | Act::Surveil
        | Act::SearchOwnLibrary
        | Act::Expend
        | Act::PaysFromSubtype
        | Act::GivesGift
        | Act::ManifestsDread
        | Act::Airbends
        | Act::Earthbends
        | Act::Forages
        | Act::CollectsEvidence
        | Act::ExploresLand
        | Act::ExploresNonland
        | Act::ExploresNoCard
        | Act::Discovers
        | Act::Proliferates
        | Act::ShuffleLibrary
        | Act::ShuffleLibraryByOwnEffect
        | Act::CompletesDungeon
        | Act::Investigate
        | Act::Enlists
        | Act::Exerts
        | Act::PaysEcho
        | Act::ActivatesMana
        | Act::Clashes
        | Act::WinsClash
        | Act::FacesDilemma
        | Act::TapsForTeamwork
        | Act::PlacesNameSticker
        | Act::PlacesArtSticker
        | Act::PlacesAbilitySticker
        | Act::PlacesPowerToughnessSticker
        | Act::Connives
        | Act::Milled
        // Its scenarios are written by hand.
        | Act::HasCastSpellCountered
        | Act::Randomizes => None,
    }
}

/// `player` casts the card, which champions, with a changeling for it to exile (CR 702.73a) and
/// the other player's lands for its triggers to act on.
fn champion(def: &'static CardDef, place: Place, player: Seat) -> Option<Opening> {
    let face = def.faces.first()?;
    face.abilities
        .iter()
        .find(|ability| ability.is_champion())?;
    let lands = super::opening::lands_for_mana_spent(face.cost, ManaCost::NONE)?;
    let other = if player == P0 { P1 } else { P0 };
    let mut out = Opening::new(def, place, format!("champion as {player}"));
    out.own_turn(player);
    out.permanent(player, names::WOODLAND_CHANGELING);
    out.admit(def, names::WOODLAND_CHANGELING);
    out.permanent(other, names::FOREST);
    out.permanent(other, names::ISLAND);
    out.hand(player, def.name);
    let setup = &mut out.start.setup.players[player.index()];
    setup.permanents = Vec::leak([setup.permanents, &lands].concat());
    out.cast(def, player, def.name);
    out.stimuli.push(Stimulus::Keep);
    Some(out)
}

/// `player` activates Jayemdae Tome's "{4}, {T}: Draw a card." with four Mountains, which spends at
/// least `n` mana if `n` is no more than that.
pub(super) fn activate_for(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    n: u8,
) -> Option<Opening> {
    if n > 4 {
        return None;
    }
    let tome = ("spend mana to activate an ability", names::JAYEMDAE_TOME, 0);
    let mut out = activate_other(def, place, player, tome);
    for _ in 0..4 {
        out.permanent(player, names::MOUNTAIN);
    }
    Some(out)
}

/// `player` counters the Grizzly Bears that the other player casts, with Counterspell.
fn counter_a_spell(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let caster = if player == P0 { P1 } else { P0 };
    let mut out = Opening::new(def, place, format!("counter a spell as {player}"));
    out.own_turn(caster);
    for _ in 0..2 {
        out.permanent(caster, names::FOREST);
        out.permanent(player, names::ISLAND);
    }
    out.hand(player, names::COUNTERSPELL);
    out.admit(def, names::COUNTERSPELL);
    out.cast(def, caster, names::GRIZZLY_BEARS);
    out.stimuli.push(Stimulus::TryRespond(
        player,
        Action::cast(player, names::COUNTERSPELL),
    ));
    out.stimuli.push(Stimulus::Keep);
    out
}

/// `player` attacks with Fearless Liberator and then activates its "Boast — {2}{R}: Create a 1/1 red
/// Dwarf Berserker creature token." as many times as `times` says, with Mountains for all of them.
pub(super) fn boast(def: &'static CardDef, place: Place, player: Seat, times: u8) -> Opening {
    let label = if times == 1 {
        format!("boast as {player}")
    } else {
        format!("boast {times} times as {player}")
    };
    let mut out = Opening::new(def, place, label);
    out.permanent(player, names::FEARLESS_LIBERATOR);
    out.admit(def, names::FEARLESS_LIBERATOR);
    for _ in 0..3 * times {
        out.permanent(player, names::MOUNTAIN);
    }
    let turn = if player == P0 { TURN } else { LAST_TURN };
    out.stimuli
        .push(Stimulus::PassUntil(turn, TurnStep::EndOfCombat));
    for _ in 0..times {
        out.stimuli.push(Stimulus::Try(Action::activate(
            player,
            names::FEARLESS_LIBERATOR,
            0,
        )));
    }
    out
}

/// `player` activates Brave Brawler's "Power-up — {4}{W}: Put two +1/+1 counters on this creature."
/// with `lands` Plains.
pub(super) fn power_up(def: &'static CardDef, place: Place, player: Seat, lands: u8) -> Opening {
    let label = format!("activate a power-up ability as {player} with {lands} lands");
    let mut out = activate_other(def, place, player, (&label, names::BRAVE_BRAWLER, 0));
    for _ in 0..lands {
        out.permanent(player, names::PLAINS);
    }
    out
}

/// `player` activates the first ability of `card`, embalm or eternalize, from their graveyard with
/// `lands` lands of one name.
fn graveyard_copy(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    (label, card): (&str, &'static str),
    (lands, land): (u8, &'static str),
) -> Opening {
    let mut out = Opening::new(def, place, label);
    out.own_turn(player);
    for _ in 0..lands {
        out.permanent(player, land);
    }
    let setup = &mut out.start.setup.players[player.index()];
    setup.graveyard = Vec::leak([setup.graveyard, &[card]].concat());
    out.admit(def, card);
    out.stimuli
        .push(Stimulus::Try(Action::activate(player, card, 0)));
    out
}

/// `player` activates Arcane Investigator's "{5}{U}: Roll a d20." with six Islands.
pub(super) fn roll_die(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let investigator = ("roll a die", names::ARCANE_INVESTIGATOR, 0);
    let mut out = activate_other(def, place, player, investigator);
    for _ in 0..6 {
        out.permanent(player, names::ISLAND);
    }
    out
}

/// `player` activates Tavern Swindler's "{T}, Pay 3 life: Flip a coin." with each of three, so that
/// flips are both won and lost: the seed says how each falls.
pub(super) fn flip_coins(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let swindler = ("flip coins", names::TAVERN_SWINDLER, 0);
    let mut out = activate_other(def, place, player, swindler);
    for _ in 0..2 {
        out.permanent(player, names::TAVERN_SWINDLER);
        (out.stimuli).push(Stimulus::Try(Action::activate(
            player,
            names::TAVERN_SWINDLER,
            0,
        )));
    }
    out
}

/// `player` activates ability `index` of `card`, a permanent of theirs, which the card can
/// pay for by tapping: Smuggler's Copter's crew or Caustic Bronco's saddle.
fn activate_other(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    (label, card, index): (&str, &'static str, u8),
) -> Opening {
    let mut out = Opening::new(def, place, label);
    out.own_turn(player);
    out.permanent(player, card);
    out.admit(def, card);
    out.stimuli
        .push(Stimulus::Try(Action::activate(player, card, index)));
    out
}

/// `player` activates the card's own outlast ability, with the lands that pay its cost.
fn outlast(def: &'static CardDef, place: Place, player: Seat) -> Option<Opening> {
    let is_outlast = vellum_card::Ability::is_outlast;
    let price = (def.faces.first()?.abilities.iter()).find(|ability| is_outlast(ability))?;
    let lands = super::opening::lands_for_mana_spent(price.cost().mana, ManaCost::NONE)?;
    let mut out = activate_own(def, place, player, "activate outlast", is_outlast)?;
    let setup = &mut out.start.setup.players[player.index()];
    setup.permanents = Vec::leak([setup.permanents, &lands].concat());
    Some(out)
}

/// `player` activates the card's own ability that `is` picks, a crew or saddle ability, with
/// a vanilla 2/2 to tap for it.
fn activate_own(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    label: &str,
    is: impl Fn(&vellum_card::Ability) -> bool,
) -> Option<Opening> {
    let index = def.faces.first()?.abilities.iter().position(is)?;
    let mut out = Opening::new(def, place, label);
    out.own_turn(player);
    out.permanent(player, props::VANILLA.card);
    out.stimuli.push(Stimulus::Try(Action::activate(
        player,
        def.name,
        u8::try_from(index).ok()?,
    )));
    Some(out)
}
