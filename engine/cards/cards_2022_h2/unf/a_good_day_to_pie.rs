// Generated from the card store by `just card header`: notes go below the end marker.
//! A Good Day to Pie {1}{W}
//! Instant
//!
//! Tap up to two target creatures.
//! Whenever you put a name sticker on a creature, you may return this card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::AGoodDayToPie
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(target())),
        Ability::triggered(&Trigger::puts_sticker(
            Players::You,
            Some(StickerKind::Name),
            // A creature card in a graveyard takes stickers too, and is no creature (CR 109.2).
            Subject::A(Filter::All(&[
                Filter::InZone(Zone::Battlefield),
                creature(),
            ])),
        ))
        .in_zones(ZoneSet::GRAVEYARD)
        .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope": a name sticker comes first and the first picture fourth.
    const SHEETS: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    const PIE: &str = Card::AGoodDayToPie;
    const ROBOT: &str = Card::Ticketomaton;
    const BEARS: &str = Prop::GreenCreature;

    /// Ticketomaton in hand and the mana for it, with the instant already in the graveyard.
    const fn board(title: &'static str) -> Scenario {
        Scenario::new(title)
            .interaction(&[Card::Ticketomaton])
            .hand(P0, &[Card::Ticketomaton])
            .graveyard(P0, &[Card::AGoodDayToPie])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .sticker_sheets(P0, SHEETS)
    }

    pub const SCENARIOS: &[Scenario] = &[
        board("a name sticker on your creature lets you return the instant").actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, 0),
            ME.puts_words_after(0),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, PIE, 1),
        ]),
        board("the return can be refused").actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, 0),
            ME.puts_words_after(0),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, PIE, 1),
        ]),
        board("an art sticker on a creature does not trigger").actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, 3),
            stack(0),
            ME.has(Zone::Graveyard, PIE, 1),
        ]),
        board("a name sticker on a noncreature does not trigger")
            .permanents(P0, &[Permanent::new(Card::TormodsCrypt)])
            .interaction(&[Card::Ticketomaton, Card::TormodsCrypt])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::TormodsCrypt),
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                stack(0),
                ME.has(Zone::Graveyard, PIE, 1),
            ]),
        board("an exiled instant is not returned")
            .permanents(P0, &[Permanent::new(Card::TormodsCrypt)])
            .interaction(&[Card::Ticketomaton, Card::TormodsCrypt])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                ME.activates(Card::TormodsCrypt, 0),
                ME.targets_player(ME),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, PIE, 1),
                ME.has(Zone::Hand, PIE, 0),
            ]),
        Scenario::new("an instant exiled and put back is a new object that stays")
            .hand(P0, &[Card::Ticketomaton, Card::PullFromEternity])
            .graveyard(P0, &[Card::AGoodDayToPie])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .permanents(P0, &[Permanent::new(Card::TormodsCrypt)])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[
                Card::Ticketomaton,
                Card::TormodsCrypt,
                Card::PullFromEternity,
            ])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                ME.activates(Card::TormodsCrypt, 0),
                ME.targets_player(ME),
                Resolve,
                ME.casts(Card::PullFromEternity),
                ME.targets(PIE),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, PIE, 1),
                ME.has(Zone::Hand, PIE, 0),
            ]),
        board("a name sticker on your creature that an opponent controls counts")
            .interaction(&[Card::Ticketomaton, Card::ControlMagic])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::ControlMagic])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                THEM.casts(Card::ControlMagic),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 0),
                // The controller chooses where the words go (CR 123.6b).
                THEM.puts_words_after(0),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, PIE, 1),
            ]),
        board("an opponent's name sticker does not trigger")
            .interaction(&[Card::Ticketomaton])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::Ticketomaton])
            .battlefield(
                P1,
                &[
                    Prop::GreenWhiteCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .sticker_sheets(P1, SHEETS)
            .actions(&[
                THEM.casts(ROBOT),
                Resolve,
                Resolve,
                THEM.picks_up_to(Prop::GreenWhiteCreature),
                THEM.puts_sticker(0, 0),
                THEM.puts_words_after(0),
                stack(0),
                ME.has(Zone::Graveyard, PIE, 1),
            ]),
        Scenario::new("a name sticker on a creature card in a graveyard does not trigger")
            .hand(P0, &[Card::Scampire])
            .graveyard(P0, &[Card::AGoodDayToPie, Card::HillGiant])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[Card::Scampire])
            .actions(&[
                ME.casts(Card::Scampire),
                Resolve,
                Resolve,
                ME.puts_sticker(0, 0),
                ME.puts_words_after(0),
                stack(0),
                ME.has(Zone::Graveyard, PIE, 1),
            ]),
    ];
}
