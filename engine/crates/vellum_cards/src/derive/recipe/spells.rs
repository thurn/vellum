//! Openings that play spells at the other player: crimes, and a spell copied; and spells whose
//! resolution is an act of their caster: a scry, a surveil, a search of their library.

use vellum_card::{
    Ability, AbilityKind, Act, Behavior, CardDef, CastingOption, Castings, Colors, Effect, FaceIx,
    Filter, ManaCost, Node, Seat, Subject, Subtype, TargetKind, TriggerEvent, Zone,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick};

use super::opening::{Opening, lands_for_mana_spent, matches};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, with_filter_partners};
use crate::{names, props};

/// Aims the spell `player` is casting at the other player: the first seat of the scenario's
/// setup, in seat order, that is not `player`.
fn at_other(out: &mut Opening, player: Seat) {
    let other = (0..out.start.setup.players.len())
        .filter_map(|i| Seat::try_new(i as u8))
        .find(|&seat| seat != player)
        .expect("a scenario with a spell aimed at an opponent has one");
    out.stimuli.push(Stimulus::Aim(Action::answer(
        player,
        DecisionKind::Target,
        Pick::Player { player: other },
    )));
}

/// `player` commits two crimes in one turn: Lightning Bolt at the other player, twice. The
/// second shows an ability that triggers only once each turn apart from one that triggers on
/// each crime.
pub(super) fn crimes(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let mut out = Opening::new(def, place, "commit two crimes");
    out.own_turn(player);
    out.permanent(player, names::MOUNTAIN);
    out.permanent(player, names::MOUNTAIN);
    for _ in 0..2 {
        out.cast(def, player, names::LIGHTNING_BOLT);
        at_other(&mut out, player);
    }
    // The second Bolt is a second card in the hand.
    let setup = &mut out.start.setup.players[player.index()];
    setup.hand = Vec::leak([setup.hand, &[names::LIGHTNING_BOLT]].concat());
    out
}

/// `player` casts Enraged Huorn, whose ability makes the Ring tempt them as it enters.
pub(super) fn ring_tempts(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let mut out = Opening::new(def, place, "the Ring tempts a player");
    out.own_turn(player);
    for _ in 0..5 {
        out.permanent(player, names::FOREST);
    }
    out.cast(def, player, names::ENRAGED_HUORN);
    out
}

/// `player` casts Lightning Bolt at the other player and copies it with Fork: a spell cast,
/// then a spell cast and a copy put on the stack.
pub(super) fn copy_spell(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let mut out = Opening::new(def, place, "cast a spell and copy it");
    out.own_turn(player);
    for _ in 0..3 {
        out.permanent(player, names::MOUNTAIN);
    }
    out.cast(def, player, names::LIGHTNING_BOLT);
    at_other(&mut out, player);
    // Fork answers with Lightning Bolt still on the stack.
    out.cast(def, player, names::FORK);
    out.stimuli.pop();
    out.stimuli.push(Stimulus::TryRespond(
        player,
        Action::cast(player, names::FORK),
    ));
    out.aim(player, names::LIGHTNING_BOLT);
    out
}

/// `caster` casts a spell that targets the source, `source` by name. The opponent casts removal,
/// which targets only what an opponent controls. The source's controller casts a sorcery that
/// targets any creature.
pub(super) fn target_source(
    def: &'static CardDef,
    place: Place,
    source: &'static str,
    caster: Seat,
) -> Opening {
    let mut out = Opening::new(def, place, "target the source with removal");
    if place == Place::Hand {
        out.permanent(P0, props::VANILLA.card);
        let setup = &mut out.start.setup.players[P1.index()];
        setup.graveyard = Vec::leak([setup.graveyard, &[props::VANILLA.card]].concat());
        out.cast(def, P0, def.name);
    }
    out.own_turn(caster);
    let spell = if caster == P0 {
        props::SORCERY
    } else {
        props::REMOVAL
    };
    out.cast(def, caster, spell.card);
    out.aim(caster, source);
    out
}

/// Player 0 casts the card in hand for its casting option at index `option`, then targets it
/// with their own sorcery, which puts it into its owner's library: the card leaves the
/// battlefield without dying, and the cost counts as paid as it leaves.
pub(super) fn paid_removal(
    def: &'static CardDef,
    place: Place,
    source: &'static str,
    option: u8,
) -> Opening {
    let mut out = Opening::new(def, place, format!("cast for option {option}, then remove"));
    out.stimuli.push(Stimulus::Try(Action::Cast {
        player: P0,
        card: def.name,
        face: FaceIx::FRONT,
        costs: Castings::only(option),
    }));
    out.cast(def, P0, props::SORCERY.card);
    out.aim(P0, source);
    out
}

const EXPLORER: &str = names::MERFOLK_BRANCHWALKER;

/// `player` performs `act` with a spell of their own: Era of Enlightenment's first chapter
/// scries 2 as it enters, Consider surveils 1, Demonic Tutor searches their library, Airbending
/// Lesson airbends a vanilla creature of theirs and Earthbending Lesson earthbends 4. Merfolk
/// Branchwalker explores as it enters, Hit the Mother Lode discovers 10, Steady Progress
/// proliferates, Thraben Inspector investigates as it enters, Gilt-Leaf Ambush clashes, which
/// the player wins, Raffine's Informant connives as it
/// enters, Goblin Surprise has the player choose one of its modes, and Contact Other Plane has
/// them roll a die. `None` for an act no spell performs.
pub(super) fn act(def: &'static CardDef, place: Place, player: Seat, act: Act) -> Option<Opening> {
    let (label, land, lands, spell) = match act {
        Act::Scry => ("scry", names::PLAINS, 2, names::ERA_OF_ENLIGHTENMENT),
        Act::Surveil => ("surveil", names::ISLAND, 1, names::CONSIDER),
        Act::SearchOwnLibrary => (
            "search their library",
            names::SWAMP,
            2,
            names::DEMONIC_TUTOR,
        ),
        Act::ShuffleLibrary | Act::ShuffleLibraryByOwnEffect => (
            "shuffle their library",
            names::SWAMP,
            2,
            names::DEMONIC_TUTOR,
        ),
        Act::Airbends => ("airbend", names::PLAINS, 3, names::AIRBENDING_LESSON),
        // Its enters ability has it explore, revealing the top card of the library set below.
        Act::ExploresLand => ("explore a land", names::FOREST, 2, EXPLORER),
        Act::ExploresNonland => ("explore a nonland", names::FOREST, 2, EXPLORER),
        Act::Earthbends => ("earthbend", names::FOREST, 4, names::EARTHBENDING_LESSON),
        Act::Discovers => ("discover", names::MOUNTAIN, 7, names::HIT_THE_MOTHER_LODE),
        Act::Proliferates => ("proliferate", names::ISLAND, 3, names::STEADY_PROGRESS),
        Act::Investigate => ("investigate", names::PLAINS, 1, names::THRABEN_INSPECTOR),
        Act::Clashes | Act::WinsClash => ("win a clash", names::FOREST, 3, names::GILT_LEAF_AMBUSH),
        Act::Connives => ("connive", names::PLAINS, 2, names::RAFFINES_INFORMANT),
        // Neither of its modes has a target.
        Act::FacesDilemma => ("face a dilemma", names::MOUNTAIN, 3, names::GOBLIN_SURPRISE),
        // A die roll that every engine replays, unlike which cards are discarded at random.
        Act::Randomizes => ("roll a die", names::ISLAND, 4, names::CONTACT_OTHER_PLANE),
        // The rules library gives a player a sheet, which no spell does.
        Act::PlacesNameSticker
        | Act::PlacesArtSticker
        | Act::PlacesAbilitySticker
        | Act::PlacesPowerToughnessSticker
        | Act::Crews
        | Act::Saddles
        | Act::Enlists
        | Act::Champions
        | Act::BecomesCrewed
        | Act::BecomesSaddled
        | Act::DayNightChanges
        | Act::GivesGift
        | Act::ManifestsDread
        | Act::Expend
        | Act::PaysFromSubtype
        | Act::ActivatesExhaust
        | Act::ActivatesExhaustMana
        | Act::ActivatesAbility
        | Act::ActivatesBySacrifice
        | Act::ActivatesWithoutTap
        | Act::ActivatesNinjutsu
        | Act::ActivatesBoast
        | Act::ActivatesPowerUp
        | Act::ActivatesOutlast
        | Act::ActivatesEmbalm
        | Act::ActivatesEternalize
        | Act::ActivatesLoyalty
        | Act::Firebends
        | Act::Waterbends
        | Act::Forages
        | Act::CollectsEvidence
        | Act::SolvesCase
        | Act::CompletesDungeon
        | Act::PaysLife
        | Act::Foretells
        | Act::ExploresNoCard
        | Act::ScryBottom
        | Act::Exerts
        | Act::PaysEcho
        | Act::ActivatesMana
        | Act::ActivatesManaWithX
        | Act::CountersSpell
        | Act::HasCastSpellCountered
        | Act::Milled
        | Act::TapsForTeamwork => return None,
    };
    let mut out = Opening::new(def, place, label);
    out.own_turn(player);
    for _ in 0..lands {
        out.permanent(player, land);
    }
    if act == Act::Airbends {
        out.permanent(player, props::VANILLA.card);
    }
    match act {
        Act::ExploresLand => out.start = out.start.library(player, &[names::ISLAND; 4]),
        Act::ExploresNonland => out.start = out.start.library(player, &[props::VANILLA.card; 4]),
        // Their creature card has a higher mana value than the other player's land.
        Act::Clashes | Act::WinsClash => {
            out.start = out.start.library(player, &[props::VANILLA.card; 4]);
        }
        _ => {}
    }
    out.cast(def, player, spell);
    if act == Act::Airbends {
        out.aim(player, props::VANILLA.card);
    }
    Some(out)
}

/// `player` casts enough 2-mana Grizzly Bears to spend at least `n` mana on spells this turn.
pub(super) fn expend(def: &'static CardDef, place: Place, player: Seat, n: u8) -> Opening {
    let mut out = Opening::new(def, place, "expend mana on spells");
    out.own_turn(player);
    let count = usize::from(n).div_ceil(2).max(1);
    for _ in 0..count * 2 {
        out.permanent(player, names::FOREST);
    }
    for _ in 0..count {
        out.cast(def, player, names::GRIZZLY_BEARS);
    }
    if count > 1 {
        let setup = &mut out.start.setup.players[player.index()];
        let mut hand = setup.hand.to_vec();
        hand.extend(std::iter::repeat_n(names::GRIZZLY_BEARS, count - 1));
        setup.hand = Vec::leak(hand);
    }
    out
}

/// `player` casts Lightning Bolt at the other player with the mana of a Treasure token, the one
/// subtype whose token pays for a spell alone. None for any other subtype.
pub(super) fn pay_from(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    from: Subtype,
) -> Option<Opening> {
    if from != Subtype::Treasure {
        return None;
    }
    let mut out = Opening::new(def, place, "cast a spell with a Treasure's mana");
    out.own_turn(player);
    let setup = &mut out.start.setup.players[player.index()];
    let treasure = Permanent::token(crate::tokens::TREASURE_TOKEN);
    setup.permanents = Vec::leak([setup.permanents, &[treasure]].concat());
    out.cast(def, player, names::LIGHTNING_BOLT);
    at_other(&mut out, player);
    Some(out)
}

/// The casts of `face` that wait for a point in combat.
pub(super) fn combat_casts(face: &vellum_card::Face) -> impl Iterator<Item = super::Recipe> {
    let during = face.cast_condition.and_then(cast_during_combat);
    during
        .into_iter()
        .chain(cast_at_an_attacking_player(face.abilities))
}

/// A spell that targets "a player who attacked this turn" has no legal target until someone
/// attacks, so let the opponent declare attackers before trying it.
fn cast_at_an_attacking_player(abilities: &[vellum_card::Ability]) -> Option<super::Recipe> {
    use vellum_card::{Filter, Players};
    abilities
        .iter()
        .filter(|ability| ability.kind() == AbilityKind::Spell)
        .flat_map(Ability::targets)
        .any(|target| target.filter == Filter::Whose(&Players::AttackedThisTurn))
        .then_some(super::Recipe::TargetAttacker {
            attacker: P1,
            action: super::CombatAction::Cast,
            step: TurnStep::DeclareAttackers,
            through_damage: false,
        })
}

/// Even a spell that can target any creature may require a particular combat step.
/// Let the opponent declare attackers before trying a defensive spell.
fn cast_during_combat(condition: &vellum_card::Condition) -> Option<super::Recipe> {
    use vellum_card::{Condition, Players, TurnPhase, TurnPoint, TurnStep};
    let (attacker, step) = if condition.any(&|c| {
        matches!(
            c,
            Condition::During {
                point: TurnPoint::Step(TurnStep::DeclareBlockers),
                turn: None | Some(Players::EachOpponent),
            } | Condition::During {
                point: TurnPoint::AfterBlockersDeclared,
                ..
            }
        )
    }) {
        (P1, TurnStep::DeclareBlockers)
    } else if condition.any(&|c| {
        matches!(
            c,
            Condition::During {
                point: TurnPoint::Step(TurnStep::DeclareBlockers),
                turn: Some(Players::You),
            }
        )
    }) {
        (P0, TurnStep::DeclareBlockers)
    } else if condition.any(&|c| {
        matches!(
            c,
            Condition::BeenAttackedThisStep(_)
                | Condition::During {
                    point: TurnPoint::Phase(TurnPhase::Combat),
                    turn: Some(Players::EachOpponent),
                }
                | Condition::During {
                    point: TurnPoint::Step(TurnStep::DeclareAttackers),
                    ..
                }
        )
    }) {
        (P1, TurnStep::DeclareAttackers)
    } else if condition.any(&|c| {
        matches!(
            c,
            Condition::During {
                point: TurnPoint::Phase(TurnPhase::Combat)
                    | TurnPoint::BeforeStep(TurnStep::DeclareBlockers)
                    | TurnPoint::InPhaseBefore(TurnStep::DeclareBlockers),
                ..
            }
        )
    }) {
        (P0, TurnStep::BeginningOfCombat)
    } else {
        return None;
    };
    Some(super::Recipe::TargetAttacker {
        attacker,
        action: super::CombatAction::Cast,
        step,
        through_damage: false,
    })
}

/// Openings that exercise casting options (`Conspire`, `Buyback`, `Miracle`, `Foretell`)
/// when ordinary casting is unavailable or needs extra setup, plus exact-mana `Cascade`
/// openings where paying for the exiled spell would fail if `free: true` were dropped.
pub(in crate::derive) fn casting_option_and_free_cast_openings(
    def: &'static CardDef,
) -> Vec<Opening> {
    let front = def.front();
    let mut openings = Vec::new();
    let spell = front.spell_ability();
    let combat_step = spell.and_then(spell_combat_step);
    let targets_spell = spell.is_some_and(|a| {
        a.targets()
            .iter()
            .any(|t| matches!(t.kind, TargetKind::Spell | TargetKind::SpellOrPermanent))
    });

    for (option_ix, option) in front.casting.iter().enumerate() {
        let Ok(option_ix) = u8::try_from(option_ix) else {
            continue;
        };
        match *option {
            CastingOption::Conspire => {
                if let Some(opening) = conspire_opening(def, spell, combat_step, option_ix) {
                    openings.push(opening);
                }
            }
            CastingOption::Buyback(cost) => {
                if let Some(opening) = buyback_opening(def, spell, cost, option_ix) {
                    openings.push(opening);
                }
            }
            CastingOption::Miracle(cost) => {
                openings.extend(miracle_openings(def, spell, cost, option_ix));
            }
            CastingOption::Foretell(cost) => {
                if let Some(opening) = foretell_opening(def, spell, targets_spell, cost, option_ix)
                {
                    openings.push(opening);
                }
            }
            _ => {}
        }
    }

    if let Some(cascade) = exact_cascade_opening(def, spell) {
        openings.push(cascade);
    }

    openings
}

fn conspire_opening(
    def: &'static CardDef,
    spell: Option<&Ability>,
    combat_step: Option<TurnStep>,
    option_ix: u8,
) -> Option<Opening> {
    let front = def.front();
    let (first, second) = conspire_creatures(front.colors)?;
    let fixed = ManaCost { x: 0, ..front.cost };
    let mut resources = lands_for_mana_spent(fixed, ManaCost::NONE)?;
    resources.push(Permanent::new(first));
    resources.push(Permanent::new(second));
    let mut out = Opening::new(
        def,
        Place::Hand,
        format!("cast with conspire option {option_ix}"),
    );
    out.fund(def, &resources);
    out.admit(def, first);
    out.admit(def, second);
    if let Some(spell) = spell {
        prepare_spell_targets(&mut out, def, spell, true);
    }
    let cast = Action::Cast {
        player: P0,
        card: def.name,
        face: FaceIx::FRONT,
        costs: Castings::only(option_ix),
    };
    if let Some(step) = combat_step {
        // Avoid name collisions between P0's conspire creatures and P1's attackers so target
        // selection during combat is unambiguous, while ensuring P1 still has an untapped
        // attacker.
        let theirs = &mut out.start.setup.players[P1.index()];
        let mut perms: Vec<Permanent> = theirs
            .permanents
            .iter()
            .copied()
            .filter(|p| p.card != first && p.card != second)
            .collect();
        if perms.len() != theirs.permanents.len() {
            perms.push(Permanent::new(props::GREEN_CREATURE.card));
        }
        theirs.permanents = Vec::leak(perms);
        out.start = out.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
        out.stimuli = vec![
            Stimulus::PassUntil(LAST_TURN, step),
            Stimulus::PassPriorityTo(P0),
            Stimulus::Try(cast),
        ];
    } else {
        out.stimuli.push(Stimulus::Try(cast));
    }
    Some(out)
}

fn buyback_opening(
    def: &'static CardDef,
    spell: Option<&Ability>,
    cost: ManaCost,
    option_ix: u8,
) -> Option<Opening> {
    let combined = add_mana_costs(def.front().cost, cost);
    let fixed = ManaCost { x: 0, ..combined };
    let lands = lands_for_mana_spent(fixed, ManaCost::NONE)?;
    let mut out = Opening::new(
        def,
        Place::Hand,
        format!("cast with buyback option {option_ix}"),
    );
    out.fund(def, &lands);
    if let Some(spell) = spell {
        prepare_spell_targets(&mut out, def, spell, false);
    }
    out.stimuli.push(Stimulus::Try(Action::Cast {
        player: P0,
        card: def.name,
        face: FaceIx::FRONT,
        costs: Castings::only(option_ix),
    }));
    Some(out)
}

fn miracle_openings(
    def: &'static CardDef,
    spell: Option<&Ability>,
    cost: ManaCost,
    option_ix: u8,
) -> Vec<Opening> {
    let fixed = ManaCost { x: 0, ..cost };
    let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
        return Vec::new();
    };
    let build = |label: String, funded: &[Permanent]| {
        let mut out = Opening::new(def, Place::Hand, label);
        out.start = out.start.at(TURN, P0, TurnStep::Upkeep);
        out.fund(def, funded);
        let mine = &mut out.start.setup.players[P0.index()];
        mine.hand = Vec::leak(
            mine.hand
                .iter()
                .copied()
                .filter(|&c| c != def.name)
                .collect(),
        );
        let mut lib = Vec::with_capacity(mine.library.len() + 1);
        lib.push(def.name);
        lib.extend_from_slice(mine.library);
        mine.library = Vec::leak(lib);
        if let Some(spell) = spell {
            prepare_spell_targets(&mut out, def, spell, false);
        }
        out.stimuli = vec![Stimulus::PassUntil(TURN, TurnStep::PrecombatMain)];
        out
    };
    let mut out = vec![build(
        format!("draw and cast for miracle option {option_ix}"),
        &lands,
    )];
    // With 0 lands, ordinary miracle cannot be paid while mutating `free: false -> true` casts
    // it for free.
    if !fixed.is_zero() {
        let mut no_mana = build(format!("draw miracle option {option_ix} without mana"), &[]);
        no_mana.stimuli.push(Stimulus::Keep);
        out.push(no_mana);
    }
    out
}

fn foretell_opening(
    def: &'static CardDef,
    spell: Option<&Ability>,
    targets_spell: bool,
    cost: ManaCost,
    option_ix: u8,
) -> Option<Opening> {
    let special_ix = def
        .front()
        .abilities
        .iter()
        .position(Ability::is_special_action)
        .and_then(|i| u8::try_from(i).ok())?;
    let fixed = ManaCost { x: 0, ..cost };
    let mut lands = lands_for_mana_spent(fixed, ManaCost::NONE)?;
    while lands.len() < 2 {
        lands.push(Permanent::new(names::PLAINS));
    }
    let mut out = Opening::new(
        def,
        Place::Hand,
        format!("foretell and cast with exact mana for option {option_ix}"),
    );
    out.start = out.start.at(TURN - 2, P0, TurnStep::PrecombatMain);
    out.fund(def, &lands);
    let foretell = Stimulus::Try(Action::activate(P0, def.name, special_ix));
    if targets_spell {
        let lead = props::VANILLA.card;
        out.hand(P1, lead);
        let theirs = &mut out.start.setup.players[P1.index()];
        let mut perms = theirs.permanents.to_vec();
        perms.push(Permanent::new(names::ISLAND));
        perms.push(Permanent::new(names::ISLAND));
        theirs.permanents = Vec::leak(perms);
        out.stimuli = vec![
            foretell,
            Stimulus::PassUntil(TURN + 1, TurnStep::PrecombatMain),
            Stimulus::Act(Action::cast(P1, lead)),
            Stimulus::TryRespond(
                P0,
                Action::Cast {
                    player: P0,
                    card: def.name,
                    face: FaceIx::FRONT,
                    costs: Castings::only(option_ix),
                },
            ),
        ];
    } else {
        if let Some(spell) = spell {
            prepare_spell_targets(&mut out, def, spell, false);
        }
        out.stimuli = vec![
            foretell,
            Stimulus::PassUntil(TURN, TurnStep::PrecombatMain),
            Stimulus::CastFrom(P0, def.name, Zone::Exile),
        ];
    }
    Some(out)
}

/// "You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost", with only the lands for
/// that cost. The usual lands lack a color, and the card can't be cast without the option.
pub(in crate::derive) fn exact_alternative_openings(def: &'static CardDef) -> Vec<Opening> {
    let front = def.front();
    let mut out = Vec::new();
    for (index, option) in front.casting.iter().enumerate() {
        let cost = match *option {
            CastingOption::Alternative {
                condition: None,
                cost,
                parts: [],
            } if cost.x == 0 && cost.total(0) < front.cost.total(0) => cost,
            // The lands funding the more expensive cast are also its legal targets.
            CastingOption::Awaken { cost, .. } => cost,
            _ => continue,
        };
        let (Some(lands), Ok(index)) = (
            lands_for_mana_spent(cost, ManaCost::NONE),
            u8::try_from(index),
        ) else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            Place::Hand,
            format!("cast with exact mana for option {index}"),
        );
        opening.fund(def, &lands);
        if let Some(spell) = front.spell_ability() {
            prepare_spell_targets(&mut opening, def, spell, false);
        }
        opening.stimuli.push(Stimulus::Try(Action::Cast {
            player: P0,
            card: def.name,
            face: FaceIx::FRONT,
            costs: Castings::only(index),
        }));
        out.push(opening);
    }
    out
}

fn exact_cascade_opening(def: &'static CardDef, spell: Option<&Ability>) -> Option<Opening> {
    let front = def.front();
    let has_cascade = front.abilities.iter().any(|a| {
        a.trigger()
            .is_some_and(|t| t.event == TriggerEvent::Casts && matches!(t.subject, Subject::This))
            && matches!(a.body(), Behavior::Data(effect) if effect.any(&|e| {
                matches!(e, Effect::MayCast { terms, .. } if terms.free)
            }))
    });
    if !has_cascade
        || front.cost.x != 0
        || front.cost.total(0) < 2
        || def.name == names::LEONIN_SCIMITAR
    {
        return None;
    }
    let lands = lands_for_mana_spent(front.cost, ManaCost::NONE)?;
    let mut out = Opening::new(def, Place::Hand, "cast with exact mana for cascade");
    out.fund(def, &lands);
    out.admit(def, names::LEONIN_SCIMITAR);
    let mine = &mut out.start.setup.players[P0.index()];
    let mut lib = Vec::with_capacity(mine.library.len() + 1);
    lib.push(names::LEONIN_SCIMITAR);
    lib.extend_from_slice(mine.library);
    mine.library = Vec::leak(lib);
    if let Some(spell) = spell {
        prepare_spell_targets(&mut out, def, spell, false);
    }
    out.stimuli.push(Stimulus::Try(Action::cast(P0, def.name)));
    Some(out)
}

fn add_mana_costs(a: ManaCost, b: ManaCost) -> ManaCost {
    let mut symbols = a.symbols;
    for (s, add) in symbols.iter_mut().zip(b.symbols) {
        *s = s.saturating_add(add);
    }
    ManaCost {
        generic: a.generic.saturating_add(b.generic),
        symbols,
        x: a.x.saturating_add(b.x),
        ..a
    }
}

/// Two creatures of the first of `colors` that has a pair, to tap for conspire (see CR 702.78a). They
/// have different names, so that a script can pick either.
pub(super) fn conspire_creatures(colors: Colors) -> Option<(&'static str, &'static str)> {
    let pairs = [
        (Colors::WHITE, props::FLIER.card, names::SAVANNAH_LIONS),
        (
            Colors::BLUE,
            props::VANILLA.card,
            names::MERFOLK_OF_THE_PEARL_TRIDENT,
        ),
        (
            Colors::BLACK,
            props::FLASH_CREATURE.card,
            names::SCATHE_ZOMBIES,
        ),
        (Colors::RED, names::GRAY_OGRE, names::HILL_GIANT),
        (
            Colors::GREEN,
            props::GREEN_CREATURE.card,
            names::BALDUVIAN_BEARS,
        ),
    ];
    pairs
        .into_iter()
        .find(|(c, ..)| colors.intersects(*c))
        .map(|(_, first, second)| (first, second))
}

fn spell_combat_step(ability: &Ability) -> Option<TurnStep> {
    let (mut attacking, mut blocking) = (false, false);
    for target in ability.targets() {
        target.filter.walk(&mut |node| match node {
            Node::Filter(Filter::Attacking) => attacking = true,
            Node::Objects(
                vellum_card::Objects::BlockedEarlierBy(_)
                | vellum_card::Objects::BlockedThisTurnBy(_)
                | vellum_card::Objects::BlockedOrWasBlockedByThisTurn(_),
            )
            | Node::Filter(Filter::Blocking | Filter::Blocked | Filter::InCombatWith(..)) => {
                blocking = true;
            }
            _ => {}
        });
    }
    if attacking {
        Some(TurnStep::DeclareAttackers)
    } else if blocking {
        Some(TurnStep::DeclareBlockers)
    } else {
        None
    }
}

fn prepare_spell_targets(
    out: &mut Opening,
    def: &'static CardDef,
    spell: &Ability,
    two_graveyard_targets: bool,
) {
    if spell.targets().iter().any(|t| {
        matches!(
            t.kind,
            TargetKind::Permanent | TargetKind::PermanentOrPlayer
        ) && t.filter != Filter::Any
    }) && let Some(partnered) = with_filter_partners(def, Place::Hand, &out.start)
    {
        out.start = partnered;
    }
    for target in spell.targets() {
        if target.kind == TargetKind::GraveyardCard {
            out.graveyard_target(def, target.filter);
            if two_graveyard_targets
                && let Some(card) = crate::derive::partner_cards()
                    .iter()
                    .copied()
                    .find(|c| c.name != def.name && matches(target.filter, c, P0, Zone::Graveyard))
            {
                let setup = &mut out.start.setup.players[P0.index()];
                setup.graveyard = Vec::leak([setup.graveyard, &[card.name]].concat());
                out.admit(def, card.name);
            }
        }
    }
}
