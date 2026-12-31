//! Choices of a kind of card: land or nonland, then revealing until one, and a creature type for
//! each player.
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{
    ChosenKind, Filter, LibraryOrder, LibraryRest, Players, Prompt, Purpose, PutTo, Revealed, Types,
};
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::filter::Evaluate as _;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::state::{Zone, ZoneKey};

/// "Choose land or nonland. Reveal cards from the top of your library until you reveal a card of
/// the chosen kind." The controller chooses as the instruction is reached (see CR 608.2d). The
/// rest goes on the bottom in `order`.
#[cold]
#[inline(never)]
pub(super) fn land_or_nonland_until<L: Layout>(
    run: &mut Run<'_, '_, L>,
    order: LibraryOrder,
) -> Result<Outcome<L>, Stop> {
    const fn then(order: LibraryOrder) -> Revealed {
        Revealed {
            matches: 1,
            found: PutTo::Hand { reveal: false },
            rest: LibraryRest::Bottom(order),
        }
    }
    static RANDOM: Revealed = then(LibraryOrder::Random);
    static ANY: Revealed = then(LibraryOrder::Any);
    let then = match order {
        LibraryOrder::Random => &RANDOM,
        LibraryOrder::Any => &ANY,
    };
    let you = run.you();
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ChooseLandOrNonland);
    let land = choices::yes_no(game, resolution, you, prompt, Bitboard::EMPTY)?;
    let filter = if land {
        Filter::Types(Types::LAND)
    } else {
        Filter::Not(&Filter::Types(Types::LAND))
    };
    crate::actions::reveal::until_instruction(run, Players::You, filter, Some(then), None, None)
}

/// [`vellum_card::ChoiceEffect::RevealUntilCapped`]: a reveal-until that also stops once its
/// number of cards is revealed.
#[cold]
#[inline(never)]
pub(super) fn until_capped<L: Layout>(
    run: &mut Run<'_, '_, L>,
    capped: vellum_card::RevealCapped,
) -> Result<Outcome<L>, Stop> {
    let vellum_card::RevealCapped {
        player,
        filter,
        cards,
        then,
    } = capped;
    crate::actions::reveal::until_instruction(run, player, filter, Some(then), None, Some(cards))
}

/// The type each player chooses, in turn order from the active player, knowing the types chosen
/// before theirs (see CR 101.4), as the instruction is reached (see CR 608.2d), as a filter
/// reads each.
#[cold]
#[inline(never)]
fn creature_type_of_each<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Vec<u32>, Stop> {
    let kind = ChosenKind::CreatureType;
    let mut types = Vec::new();
    for player in run.in_turn_order(Players::EachPlayer) {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(kind.purpose());
        let about = Bitboard::EMPTY;
        let value =
            choices::catalog_among(game, resolution, player, kind, prompt, about, |_| true)?;
        game.sink.note(Event::ValueChosen { player, value });
        // "Another creature type" too, which a card with every creature type has.
        types.push(value.x());
    }
    Ok(types)
}

/// "Each player chooses a creature type. Destroy all creatures that aren't of a type chosen this
/// way." The outcome is every permanent that `among` accepts and that has none of the chosen
/// types, for the next instruction to destroy at once (see CR 701.8a). A creature with no
/// creature type has none of them.
#[cold]
#[inline(never)]
pub(super) fn each_chooses_creature_type_sparing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let types = creature_type_of_each(run)?;
    let battlefield = run.state().battlefield().iter().copied().collect();
    let accepted = run.scene().passing(battlefield, among);
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let of_a_type = Filter::Chosen(ChosenKind::CreatureType);
    let others = accepted.filter(|slot| {
        let has = |&n| of_a_type.matches_x(game.state, game.table, slot, you, &words, n);
        !types.iter().any(has)
    });
    Ok(Outcome::acted_on(run.state(), others))
}

/// "Each player chooses a creature type and returns any number of cards of that type from their
/// graveyard." In turn order from the active player, each chooses a type and then any number of
/// their own cards that have it (see CR 101.4, see CR 608.2d). A card with every creature type
/// has the one chosen. The outcome is every card chosen, for the next instruction to move at once.
#[cold]
#[inline(never)]
pub(super) fn each_chooses_type_then_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Stop> {
    let kind = ChosenKind::CreatureType;
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(Players::EachPlayer) {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(kind.purpose());
        let about = Bitboard::EMPTY;
        let value =
            choices::catalog_among(game, resolution, player, kind, prompt, about, |_| true)?;
        game.sink.note(Event::ValueChosen { player, value });
        let graveyard = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        // Players who share a graveyard can't take a card twice.
        let cards = run.state().only_cards(graveyard) & !chosen;
        let (game, resolution) = run.resolving();
        let words = resolution.words(game);
        let of_a_type = Filter::Chosen(ChosenKind::CreatureType);
        let theirs = cards.filter(|slot| {
            of_a_type.matches_x(game.state, game.table, slot, player, &words, value.x())
        });
        if theirs.is_empty() {
            continue;
        }
        let most = game.state.unstacked(theirs).count();
        let prompt = Prompt::new(Purpose::Choose);
        let picked = choices::pick_up_to(game, resolution, player, theirs, 0, most, prompt)?;
        // The choices are public, so those choosing later see them before anything moves.
        for &slot in run.in_game_order(picked)?.iter() {
            crate::actions::reveal::reveal(run.game(), player, slot);
        }
        chosen |= picked;
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// "Each player chooses a creature type." Each chooses in turn order from the active player (see
/// CR 101.4), as the instruction is reached (see CR 608.2d). The outcome is every card in every
/// graveyard that `among` accepts and that has a chosen type, for the next instruction to move
/// at once.
#[cold]
#[inline(never)]
pub(super) fn each_chooses_creature_type<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let types = creature_type_of_each(run)?;
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(Players::EachPlayer) {
        let graveyard = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        let theirs = run
            .scene()
            .passing(run.state().only_cards(graveyard), among);
        let (game, resolution) = run.resolving();
        let words = resolution.words(game);
        let of_a_type = Filter::Chosen(ChosenKind::CreatureType);
        chosen |= theirs.filter(|slot| {
            let has = |&n| of_a_type.matches_x(game.state, game.table, slot, player, &words, n);
            types.iter().any(has)
        });
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}
