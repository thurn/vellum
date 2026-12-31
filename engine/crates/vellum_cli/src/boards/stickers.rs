//! The questions a sticker asks beside which one: which object gets it, which name it makes, asked of
//! the opponent who controls the creature, and which card keeps it when a permanent becomes two.

use vellum_card_names::names::{
    CONTROL_MAGIC, FOREST, GRIZZLY_BEARS, HILL_GIANT, ISLAND, MOUNTAIN, MURDER, ORNITHOPTER,
    PORCUPARROT, SERRA_ANGEL, SWAMP, TICKETOMATON,
};
use vellum_engine::TurnStep;
use vellum_engine::card::{Castings, FaceIx, SheetId};
use vellum_engine::state::CounterKind;
use vellum_scenario::prelude::{Action, ME, Resolve, THEM, advance_to};
use vellum_scenario::{Counters, P0, P1, Scenario};

use super::shorthand::LANDS;

/// "Eldrazi Guacamole Tightrope", "Trendy Circus Pirate" and "Night Brushwagg Ringmaster".
const SHEETS: &[SheetId] = &[SheetId::new(1), SheetId::new(2), SheetId::new(3)];
/// The place on a sheet of its first name and of its first picture.
const NAME: u8 = 0;
const ART: u8 = 3;
const TICKETS: &[Counters] = &[Counters {
    kind: CounterKind::Ticket,
    count: 2,
}];

const fn board(name: &'static str) -> Scenario {
    Scenario::new(name)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEETS)
        .library(P0, LANDS)
        .library(P1, LANDS)
}

pub(super) const STICKERS: &[Scenario] = &[
    // Lands are no nonland permanents, and the opponent's creatures are not the player's.
    board("sticker-object")
        .hand(P0, &[TICKETOMATON])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                ORNITHOPTER,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT, ISLAND])
        .actions(&[ME.casts(TICKETOMATON), Resolve, Resolve]),
    // The creature's controller chooses its new name.
    board("sticker-name-stolen")
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[TICKETOMATON])
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[CONTROL_MAGIC])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(CONTROL_MAGIC),
            THEM.targets(GRIZZLY_BEARS),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(TICKETOMATON),
            Resolve,
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.puts_sticker(1, NAME),
        ]),
    // The merged permanent dies, and its owner chooses which of the two cards keeps the picture.
    board("sticker-keep")
        .hand(P0, &[TICKETOMATON, PORCUPARROT])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                FOREST,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(TICKETOMATON),
            Resolve,
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.puts_sticker(0, ART),
            Action::Cast {
                player: P0,
                card: PORCUPARROT,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            ME.yes(),
            THEM.casts(MURDER),
            THEM.targets(PORCUPARROT),
            Resolve,
        ]),
];
