//! Placing the permanents of a scenario's position with what each remembers, the cards that a player
//! exiled before the game, and the Ring's emblem and bearer.

use vellum_engine::card::{CardShape, FaceIx};
use vellum_engine::state::{CounterKind, LinkKind, Memo, Tracker};
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, Layout, Seat, State, Zone};
use vellum_scenario_types::PlayerSetup;

use super::{library_slot, matches_name, setup_failure, token_index};
use crate::{Failure, Scenario};

/// Puts into exile the cards that `p` exiled before the game for a card such as Arcane Savant.
pub(super) fn exile_before_the_game<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    p: Seat,
    player: &PlayerSetup,
) -> Result<(), Failure> {
    let full = |_| setup_failure(scenario, "a zone is full".to_string());
    for noted in player
        .draft_notes
        .iter()
        .filter(|noted| !noted.exiled.is_empty())
    {
        let with = t.index_named(noted.card).ok_or_else(|| {
            setup_failure(scenario, format!("no card of the game is {}", noted.card))
        })?;
        for &name in noted.exiled {
            let slot = library_slot(s, t, p, name);
            s.board().place(slot, Zone::Exile).map_err(full)?;
            let memo = Memo::ExiledBeforeShuffle(with);
            s.board().remember(slot, memo).map_err(full)?;
        }
    }
    Ok(())
}

pub(super) fn place_permanent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    p: Seat,
    b: vellum_scenario_types::Permanent,
    shared: bool,
) -> Result<(), Failure> {
    let full = |_| setup_failure(scenario, "a zone is full".to_string());
    let slot = if b.token {
        s.board()
            .place_token(
                p,
                token_index(t, b.card).map_err(|message| setup_failure(scenario, message))?,
                b.face,
                &[],
            )
            .map_err(full)?
    } else {
        let slot = library_slot(s, t, p, b.card);
        if shared {
            s.claim(slot, p);
        }
        s.board().place(slot, Zone::Battlefield).map_err(full)?;
        s.board().set_face(slot, b.face);
        slot
    };
    if b.manifested {
        s.board().remember(slot, Memo::Manifested).map_err(full)?;
    } else if b.face == FaceIx::DOWN && disguised(s, t, slot) {
        // A card with disguise is face down as a disguise spell resolved (CR 702.168b).
        s.board().set_face(slot, FaceIx::DOWN_WARD);
        s.board().remember(slot, Memo::Morphed).map_err(full)?;
    }
    if b.face == FaceIx::BACK && s.copiable(slot).shape(t) == CardShape::Flip {
        let permanent = s.permanent_at(slot).expect("a permanent in the scenario");
        s.flip_permanent(permanent, true);
    }
    s.board().set_tapped(slot, b.tapped);
    s.board().set_sick(slot, b.sick);
    // A scenario's permanents entered the battlefield the turn it begins in, as its
    // setup has always had them: a permanent whose abilities are faster that turn
    // may use them so, and the scripts recorded from scenarios stop where it may.
    let permanent = s.permanent_at(slot).expect("a permanent in the scenario");
    s.track(t, Tracker::EnteredThisTurn, permanent);
    // It entered, so a permanent with echo owes its echo cost at its controller's first upkeep
    // (CR 702.30a), as it does in the other engines' scenarios.
    if t.can(Capability::Echo) {
        vellum_engine::echo_came_under_control(s, t, permanent)
            .map_err(|_| setup_failure(scenario, "the memo store is full".to_string()))?;
    }
    // CR 306.5b: a planeswalker "enters with a number of loyalty counters on it equal
    // to its printed loyalty number." CR 310.4b says the same of a battle's defense.
    let face = s.copiable(slot).turned(t, b.face).face(t);
    let printed = face
        .loyalty
        .map(|n| (CounterKind::Loyalty, n))
        .or(face.defense.map(|n| (CounterKind::Defense, n)));
    let counters = b.counters.map(|c| (c.kind, c.count)).or(printed);
    // CR 310.9a and 310.12a: a Siege's protector is an opponent of its controller, and
    // another battle's is its controller.
    if face.types.contains(vellum_card::Types::BATTLE) {
        let siege = face
            .subtypes
            .read(&vellum_card::Words::NONE)
            .contains(vellum_card::Subtype::Siege);
        let protector = if siege {
            s.players_in_turn_order_from(p, s.opponents_of(p)).next()
        } else {
            Some(p)
        };
        if let Some(protector) = protector {
            s.board()
                .remember(slot, Memo::Protector(protector))
                .map_err(full)?;
        }
    }
    if let Some((kind, n)) = counters {
        s.board()
            .set_counters(slot, kind, L::Count::from(n))
            .map_err(full)?;
    }
    let crafts = s.card_def(t, slot).is_some_and(|def| {
        (def.faces.iter()).any(|face| {
            face.abilities
                .iter()
                .any(vellum_engine::card::Ability::is_craft)
        })
    });
    for &name in b.exiled_with {
        let card = library_slot(s, t, p, name);
        if shared {
            s.claim(card, p);
        }
        s.board().place(card, Zone::Exile).map_err(full)?;
        let with = Memo::linked(LinkKind::ExiledWith, s.object_ref(slot));
        s.board().remember(card, with).map_err(full)?;
        // Its own ability exiled the card, not one it has from another card (see CR 607.5).
        if !crafts && t.can(Capability::LendsAbilities) {
            let (by, _) = s.definition(slot).record(t);
            s.note_exiling_card(t, vellum_engine::Bitboard::single(card), by)
                .map_err(full)?;
        }
        // A card with craft refers to the cards used to craft it (see CR 702.167c).
        if crafts {
            s.board()
                .remember(card, Memo::CraftMaterial)
                .map_err(full)?;
        }
    }
    Ok(())
}

/// Whether the card in `slot` has disguise, so a scenario's face-down one is a disguise spell
/// resolved.
fn disguised<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.card_def(t, slot).is_some_and(|def| {
        def.faces.first().is_some_and(|face| {
            face.casting
                .iter()
                .any(|o| matches!(o.face_down_cast(), Some((_, FaceIx::DOWN_WARD))))
        })
    })
}

/// Gives each player the Ring's emblem of their setup's level and makes their setup's
/// Ring-bearer theirs (CR 701.54): a permanent they own, which a setup puts under its owner's
/// control. Every Ring-bearer is found before any emblem is given,
/// since giving one leaves the layer results to recompute.
pub(super) fn ring<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    setup: &vellum_scenario_types::Setup,
) -> Result<(), Failure> {
    let mut found = Vec::new();
    for player in s.seated().in_seat_order() {
        let ours = &setup.players[player.index()];
        let emblem = match ours.ring_level {
            0 => None,
            level => match t.ring_level::<L::Card>(level.min(4)) {
                Some((card, _)) => Some(card),
                None => {
                    return Err(setup_failure(
                        scenario,
                        "a Ring level in a game with no card that makes the Ring tempt".to_owned(),
                    ));
                }
            },
        };
        let bearer = match ours.ring_bearer {
            None => None,
            Some(name) => {
                let bearer = (s.battlefield().iter().copied()).find(|&slot| {
                    s.object(slot).owner() == Some(player) && matches_name(s, t, slot, name)
                });
                let Some(bearer) = bearer else {
                    return Err(setup_failure(
                        scenario,
                        format!("no Ring-bearer {name} of theirs"),
                    ));
                };
                Some(bearer)
            }
        };
        found.push((player, emblem, bearer));
    }
    let full = |_| setup_failure(scenario, "no room for the Ring".to_owned());
    for (player, emblem, bearer) in found {
        if let Some(card) = emblem {
            s.add_emblem(player, card).map_err(full)?;
        }
        if let Some(bearer) = bearer {
            s.set_ring_bearer(player, bearer).map_err(full)?;
        }
    }
    Ok(())
}
