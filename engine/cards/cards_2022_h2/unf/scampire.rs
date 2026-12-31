// Generated from the card store by `just card header`: notes go below the end marker.
//! Scampire {2}{B}
//! Creature — Vampire Employee, 1/3
//!
//! When Scampire enters, you get {TK}, then you may put a sticker on a creature card in your
//! graveyard.
//! {3}{B}: Return target creature card with a sticker on it from your graveyard to the battlefield.
//! That creature gains haste. Exile it at the beginning of the next end step. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scampire
    .abilities(&[
        when_enters(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 1),
            may_put_sticker(Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::You),
                ]),
            }),
        ])),
        Ability::activated(Cost::mana(mana("{3}{B}")))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::You),
                    Filter::Stickered(None),
                ]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope", whose first power and toughness is 1/4 for two tickets.
    const SHEETS: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature card with no sticker can't be returned")
            .hand(P0, &[Card::Swamp])
            .graveyard(P0, &[Card::HillGiant])
            .battlefield(
                P0,
                &[
                    Card::Scampire,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[ME.can_activate(Card::Scampire, false)]),
        Scenario::new("a sticker stays on the creature card as it is reanimated and exiled")
            .hand(P0, &[Card::Scampire])
            .graveyard(P0, &[BEARS, Card::HillGiant])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 1,
                }],
            )
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(Card::Scampire),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 8),
                ME.pt_in(Zone::Graveyard, BEARS, 1, 4),
                ME.activates(Card::Scampire, 1),
                Resolve,
                ME.pt(BEARS, 1, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
                ME.pt_in(Zone::Exile, BEARS, 1, 4),
                THEM.life(19),
            ]),
    ];
}
