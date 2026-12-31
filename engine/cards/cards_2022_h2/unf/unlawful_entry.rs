// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlawful Entry {1}{U}
//! Instant
//!
//! Target creature gets +1/+0 and gains flying until end of turn.
//! Whenever you put an art sticker on a creature, you may return this card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnlawfulEntry
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::puts_sticker(
            Players::You,
            Some(StickerKind::Art),
            // A creature card in a graveyard takes stickers too and is no creature (see CR 109.2).
            vellum_card::Subject::A(Filter::All(&[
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

    /// "Eldrazi Guacamole Tightrope": slot 3 is an art sticker and slot 8 a power and toughness
    /// sticker for two tickets.
    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    const ENTRY: &str = Card::UnlawfulEntry;
    const BEARS: &str = Card::GrizzlyBears;
    /// Puts an art sticker as it enters.
    const DANCER: &str = Card::ProficientPyrodancer;
    /// Gives a ticket and puts a sticker of any kind as it enters.
    const ROBOT: &str = Card::Ticketomaton;
    const CRYPT: &str = Card::TormodsCrypt;
    const PULL: &str = Card::PullFromEternity;
    const RING: &str = Card::SolRing;
    const MAGIC: &str = Card::ControlMagic;
    /// Puts a sticker on a creature card in its controller's graveyard as it enters.
    const SCAMPIRE: &str = Card::Scampire;
    const LANDS: &[&str] = &[BEARS, Card::Mountain, Card::Mountain, Card::Mountain];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the target gets +1/+0 until end of turn")
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(P0, &[ENTRY])
            .battlefield(P0, &[BEARS, Card::Island, Card::Island])
            .actions(&[
                ME.casts(ENTRY),
                Resolve,
                ME.pt(BEARS, 3, 2),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(BEARS, 2, 2),
            ]),
        Scenario::new("an art sticker on your creature offers to return it, and you accept")
            .hand(P0, &[DANCER])
            .graveyard(P0, &[ENTRY])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, ENTRY, 1),
            ]),
        Scenario::new("the return can be declined")
            .hand(P0, &[DANCER])
            .graveyard(P0, &[ENTRY])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, ENTRY, 1),
            ]),
        Scenario::new("a power and toughness sticker does not trigger it")
            .hand(P0, &[ROBOT])
            .graveyard(P0, &[ENTRY])
            .battlefield(P0, LANDS)
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 1,
                }],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[ROBOT])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 8),
                stack(0),
                ME.has(Zone::Graveyard, ENTRY, 1),
            ]),
        Scenario::new("an art sticker on a noncreature does not trigger it")
            .hand(P0, &[DANCER])
            .graveyard(P0, &[ENTRY])
            .battlefield(P0, &[RING, Card::Mountain, Card::Mountain, Card::Mountain])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER, RING])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(RING),
                ME.puts_sticker(0, 3),
                stack(0),
                ME.has(Zone::Graveyard, ENTRY, 1),
            ]),
        Scenario::new("an art sticker on a creature card in a graveyard does not trigger it")
            .hand(P0, &[SCAMPIRE])
            .graveyard(P0, &[ENTRY, BEARS])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[SCAMPIRE])
            .actions(&[
                ME.casts(SCAMPIRE),
                Resolve,
                Resolve,
                ME.puts_sticker(0, 3),
                stack(0),
                ME.has(Zone::Graveyard, ENTRY, 1),
            ]),
        Scenario::new("another player's art sticker does not trigger it")
            .at(1, P1, TurnStep::PrecombatMain)
            .hand(P1, &[DANCER])
            .graveyard(P0, &[ENTRY])
            .battlefield(P1, LANDS)
            .sticker_sheets(P1, SHEETS)
            .interaction(&[DANCER])
            .actions(&[
                THEM.casts(DANCER),
                Resolve,
                Resolve,
                THEM.picks_up_to(BEARS),
                THEM.puts_sticker(0, 3),
                stack(0),
                ME.has(Zone::Graveyard, ENTRY, 1),
            ]),
        Scenario::new("your sticker on a creature an opponent controls triggers it")
            .at(1, P1, TurnStep::PrecombatMain)
            .hand(P0, &[DANCER])
            .hand(P1, &[MAGIC])
            .graveyard(P0, &[ENTRY])
            .battlefield(P0, LANDS)
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER, MAGIC])
            .actions(&[
                THEM.casts(MAGIC),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, ENTRY, 1),
            ]),
        Scenario::new("exiled in response, it is not returned")
            .hand(P0, &[DANCER])
            .graveyard(P0, &[ENTRY])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[CRYPT])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER, CRYPT])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                ME.has(Zone::Exile, ENTRY, 1),
                Resolve,
                // The card is gone, so nothing is asked and the ability leaves the stack.
                stack(0),
                ME.has(Zone::Exile, ENTRY, 1),
            ]),
        Scenario::new("exiled and put back in the graveyard, the new card is not returned")
            .hand(P0, &[DANCER, PULL])
            .graveyard(P0, &[ENTRY])
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[CRYPT])
            .sticker_sheets(P0, SHEETS)
            .interaction(&[DANCER, CRYPT, PULL])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                ME.casts(PULL),
                Resolve,
                ME.has(Zone::Graveyard, ENTRY, 1),
                Resolve,
                // The card is gone, so nothing is asked and the ability leaves the stack.
                stack(0),
                ME.has(Zone::Graveyard, ENTRY, 1),
            ]),
    ];
}
