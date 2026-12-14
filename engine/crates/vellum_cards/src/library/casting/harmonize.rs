//! Rules-library scenarios for harmonize
//! ([CR 702.180a](https://yawgatog.com/resources/magic-rules/#R702180a)): "“You may cast this
//! card from your graveyard by paying [cost] and tapping up to one untapped creature you
//! control rather than paying this spell’s mana cost,” “If you cast this spell using its
//! harmonize ability, its total cost is reduced by an amount of generic mana equal to the
//! tapped creature’s power,” and “If the harmonize cost was paid, exile this card instead of
//! putting it anywhere else any time it would leave the stack.”"

use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::{Action, P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::{names, props};

const BELLOW: &str = names::MAMMOTH_BELLOW;

/// Mammoth Bellow cast from the graveyard with the 3-power creature tapped: {5}{G}{U}{R} less
/// {3} is {2}{G}{U}{R}, which five of the six lands pay, and the card is exiled as it
/// resolves. The 2-power creature would leave {3}{G}{U}{R}, which the six lands pay too, so
/// the pick is a real one.
pub const HARMONIZE: &[Scenario] = &[Scenario::new(
    "A card cast with harmonize taps a 3-power creature for {3} less and is exiled",
)
.battlefield(
    P0,
    &[
        names::FOREST,
        names::ISLAND,
        names::MOUNTAIN,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        props::FLIER.card,
        props::VANILLA.card,
    ],
)
.graveyard(P0, &[BELLOW])
.actions(&[
    Action::Cast {
        player: P0,
        card: BELLOW,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    },
    ME.picks_up_to(props::FLIER.card),
    Resolve,
    ME.tapped(props::FLIER.card, 1),
    ME.tapped(props::VANILLA.card, 0),
    ME.tapped(names::FOREST, 3),
    ME.has(Zone::Exile, BELLOW, 1),
    ME.has(Zone::Graveyard, BELLOW, 0),
])];
