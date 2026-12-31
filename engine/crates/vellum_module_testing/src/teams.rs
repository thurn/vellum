//! Each team format of the Comprehensive Rules, stated with the options of a format alone. No
//! module ships them. They show that a team format needs nothing outside its module, so tests of
//! the engine, the AI and the client play them in place of formats of their own.
//!
//! This file uses only what `vellum_module` exports, as a module must.

use vellum_module::{
    DeckRoles, Format, FormatRules, Seat, SeatRange, StartingLife, StartingPlayer, TeamHands,
    TeamRules, Teams,
};

/// Every format here, with its name.
pub const ALL: [(&str, Format); 6] = [
    ("TWO_HEADED_GIANT", TWO_HEADED_GIANT),
    ("THREE_HEADED_GIANT", THREE_HEADED_GIANT),
    ("TEAM_VS_TEAM", TEAM_VS_TEAM),
    ("ARCHENEMY", ARCHENEMY),
    ("EMPEROR", EMPEROR),
    ("ALTERNATING_TEAMS", ALTERNATING_TEAMS),
];

/// Constructed's, without a sideboard.
const DECK_RULES: FormatRules = FormatRules {
    decks: DeckRoles::Library,
    maximum_sideboard: 0,
    ..Format::CONSTRUCTED.rules()
};

/// Two teams of two with one turn and one life total each ([CR 810.4]): "Each team has a shared
/// life total, which starts at 30 life."
///
/// [CR 810.4]: https://yawgatog.com/resources/magic-rules/#R8104
pub const TWO_HEADED_GIANT: Format = Format::new(FormatRules {
    seats: SeatRange { min: 4, max: 4 },
    starting_life: StartingLife::Each(30),
    poison: 15,
    starts: StartingPlayer::PlayOrDraw,
    teams: Teams::Of(TeamRules {
        of_seat: [0, 0, 1, 1, 0, 0],
        shared_turns: true,
        shared_totals: true,
        leaders: [false; Seat::MAX],
        hands: TeamHands::All,
        first_team_skips_draw: true,
        deploy_creatures: false,
    }),
    ..DECK_RULES
});

/// Two teams of three with one turn and one life total each ([CR 810.11]): "For each player a team
/// has beyond the second, that team's starting life total is increased by 15 and the number of
/// poison counters required for the team to lose is increased by five."
///
/// [CR 810.11]: https://yawgatog.com/resources/magic-rules/#R81011
pub const THREE_HEADED_GIANT: Format = Format::new(FormatRules {
    seats: SeatRange { min: 6, max: 6 },
    starting_life: StartingLife::Each(45),
    poison: 20,
    starts: StartingPlayer::PlayOrDraw,
    teams: Teams::Of(TeamRules {
        of_seat: [0, 0, 0, 1, 1, 1],
        shared_turns: true,
        shared_totals: true,
        leaders: [false; Seat::MAX],
        hands: TeamHands::All,
        first_team_skips_draw: true,
        deploy_creatures: false,
    }),
    ..DECK_RULES
});

/// Two players against three, each with their own turn ([CR 808.2]): "Each team sits together on
/// one side of the table."
///
/// [CR 808.2]: https://yawgatog.com/resources/magic-rules/#R8082
pub const TEAM_VS_TEAM: Format = Format::new(FormatRules {
    seats: SeatRange { min: 5, max: 5 },
    starting_life: StartingLife::Each(20),
    poison: 10,
    starts: StartingPlayer::MiddleOfRandomTeam,
    teams: Teams::Of(TeamRules {
        of_seat: [0, 0, 1, 1, 1, 0],
        shared_turns: false,
        shared_totals: false,
        leaders: [false; Seat::MAX],
        hands: TeamHands::All,
        first_team_skips_draw: false,
        deploy_creatures: false,
    }),
    ..DECK_RULES
});

/// One player against all the others, who take their turn together ([CR 904.5]): "The archenemy's
/// starting life total is 40. Each other player's starting life total is 20." A module would add
/// schemes.
///
/// [CR 904.5]: https://yawgatog.com/resources/magic-rules/#R9045
pub const ARCHENEMY: Format = Format::new(FormatRules {
    seats: SeatRange { min: 3, max: 6 },
    starting_life: StartingLife::BySeat([40, 20, 20, 20, 20, 20]),
    poison: 10,
    starts: StartingPlayer::Seat(Seat::P0),
    teams: Teams::Of(TeamRules {
        of_seat: [0, 1, 1, 1, 1, 1],
        shared_turns: true,
        shared_totals: false,
        leaders: [false; Seat::MAX],
        hands: TeamHands::All,
        first_team_skips_draw: false,
        deploy_creatures: false,
    }),
    ..DECK_RULES
});

/// Two teams of three, each led by the player in its middle ([CR 809.5b]): "A team loses the game
/// if its emperor loses." A module would add a limited range of influence, and attacks on
/// neighbors alone.
///
/// [CR 809.5b]: https://yawgatog.com/resources/magic-rules/#R8095b
pub const EMPEROR: Format = Format::new(FormatRules {
    seats: SeatRange { min: 6, max: 6 },
    starting_life: StartingLife::Each(20),
    poison: 10,
    starts: StartingPlayer::MiddleOfRandomTeam,
    teams: Teams::Of(TeamRules {
        of_seat: [0, 0, 0, 1, 1, 1],
        shared_turns: false,
        shared_totals: false,
        leaders: [false, true, false, false, true, false],
        hands: TeamHands::All,
        first_team_skips_draw: false,
        deploy_creatures: true,
    }),
    ..DECK_RULES
});

/// Two teams of two who sit apart ([CR 811.3]): "players are seated so that no one is next to a
/// teammate and each team is equally spaced out." A module would add attacks on neighbors alone.
///
/// [CR 811.3]: https://yawgatog.com/resources/magic-rules/#R8113
pub const ALTERNATING_TEAMS: Format = Format::new(FormatRules {
    seats: SeatRange { min: 4, max: 4 },
    starting_life: StartingLife::Each(20),
    poison: 10,
    starts: StartingPlayer::PlayOrDraw,
    teams: Teams::Of(TeamRules {
        of_seat: [0, 1, 0, 1, 0, 0],
        shared_turns: false,
        shared_totals: false,
        leaders: [false; Seat::MAX],
        hands: TeamHands::Neighbors,
        first_team_skips_draw: false,
        deploy_creatures: false,
    }),
    ..DECK_RULES
});
