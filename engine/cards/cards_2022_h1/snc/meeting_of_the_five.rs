// Generated from the card store by `just card header`: notes go below the end marker.
//! Meeting of the Five {3}{W}{U}{B}{R}{G}
//! Sorcery
//!
//! Exile the top ten cards of your library. You may cast spells with exactly three colors from
//! among them this turn. Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}. Spend this mana only to cast spells
//! with exactly three colors.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THREE_COLOR_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::ColorCount(3),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::MeetingOfTheFive
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 10)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN
                .spells(&Filter::ColorCount(3))
                .worded_this_turn(),
        ),
        add_restricted_mana_of_kind(
            you(),
            ManaColor::White,
            Amount::Fixed(2),
            &THREE_COLOR_SPELLS,
        ),
        add_restricted_mana_of_kind(
            you(),
            ManaColor::Blue,
            Amount::Fixed(2),
            &THREE_COLOR_SPELLS,
        ),
        add_restricted_mana_of_kind(
            you(),
            ManaColor::Black,
            Amount::Fixed(2),
            &THREE_COLOR_SPELLS,
        ),
        add_restricted_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2), &THREE_COLOR_SPELLS),
        add_restricted_mana_of_kind(
            you(),
            ManaColor::Green,
            Amount::Fixed(2),
            &THREE_COLOR_SPELLS,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEETING: &str = Card::MeetingOfTheFive;
    const THREE: &str = Card::IncandescentAria;
    const TWO: &str = Card::LightningHelix;
    const MORPH: &str = Card::AbzanGuide;
    const PAINTER: &str = Card::PaintersServant;
    const LANDS: [&str; 12] = [
        Card::Plains,
        Card::Plains,
        Card::Island,
        Card::Island,
        Card::Swamp,
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];

    const fn can_cast(zone: Zone, card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the exiled three-color spell is cast with the mana, and nothing else is")
            .interaction(&[THREE, TWO, Card::LightningBolt])
            .hand(P0, &[MEETING, Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P0, &[THREE, TWO, Card::Forest])
            .actions(&[
                ME.casts(MEETING),
                Resolve,
                can_cast(Zone::Exile, THREE, true),
                can_cast(Zone::Exile, TWO, false),
                can_cast(Zone::Hand, Card::LightningBolt, false),
                ME.casts(THREE),
                Resolve,
                ME.has(Zone::Graveyard, THREE, 1),
            ]),
        // A face-down spell has no color (CR 708.4), so the permission does not reach it.
        Scenario::new("a three-color morph card is not cast face down")
            .interaction(&[MORPH])
            .hand(P0, &[MEETING])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P0, &[MORPH, Card::Forest])
            .actions(&[
                ME.casts(MEETING),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                can_cast(Zone::Exile, MORPH, false),
            ]),
        // CR 601.3e: the permission asks about the spell the card would be, with the color that
        // Painter's Servant adds to it. Green makes Lightning Helix three colors.
        Scenario::new("a card made three colors by Painter's Servant is cast")
            .interaction(&[PAINTER, TWO])
            .hand(P0, &[PAINTER, MEETING])
            .battlefield(P0, &LANDS)
            .library(P0, &[TWO, Card::Forest])
            .actions(&[
                ME.casts(PAINTER),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                ME.casts(MEETING),
                Resolve,
                can_cast(Zone::Exile, TWO, true),
                ME.casts(TWO),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        // Blue makes Abzan Guide four colors, so it is no longer "exactly three".
        Scenario::new("a card made four colors by Painter's Servant is not cast")
            .interaction(&[PAINTER, MORPH])
            .hand(P0, &[PAINTER, MEETING])
            .battlefield(P0, &LANDS)
            .library(P0, &[MORPH, Card::Forest])
            .actions(&[
                ME.casts(PAINTER),
                Resolve,
                ME.chooses_color(Colors::BLUE),
                ME.casts(MEETING),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                can_cast(Zone::Exile, MORPH, false),
            ]),
    ];
}
