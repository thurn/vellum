// Generated from the card store by `just card header`: notes go below the end marker.
//! Victor, Valgavoth's Seneschal {1}{W}{B}
//! Legendary Creature — Human Warlock, 3/3
//!
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, surveil
//! 2 if this is the first time this ability has resolved this turn. If it's the second time, each
//! opponent discards a card. If it's the third time, put a creature card from a graveyard onto the
//! battlefield under your control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
use vellum_card::Subject;

const fn resolved(time: u8) -> Condition {
    Condition::Compare(
        Amount::TimesResolvedThisTurn,
        Comparison::Equal,
        Amount::Fixed(time),
    )
}

static REANIMATE: Effect = sequence(&[
    choose(
        you(),
        cards_in(
            Zone::Graveyard,
            &Players::EachPlayer,
            Filter::Types(Types::CREATURE),
        ),
        Prompt::new(Purpose::Choose).most(1),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: Some(you()),
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
]);

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::VictorValgavothsSeneschal
    .abilities(&[Ability::triggered(&EERIE).effect(&sequence(&[
        if_then(resolved(1), &surveil(you(), 2)),
        if_then(resolved(2), &discard(each_opponent(), 1)),
        if_then(resolved(3), &REANIMATE),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANTHEM: &str = Card::GloriousAnthem;

    pub const SCENARIOS: &[Scenario] = &[
        // Three enchantments enter in one turn: surveil, then a discard, then the opponent's
        // discarded creature card comes back under Victor's controller.
        Scenario::new("the second and third enchantment discard and then reanimate")
            .interaction(&[ANTHEM])
            .hand(P0, &[ANTHEM, ANTHEM, ANTHEM])
            .hand(P1, &[Prop::Vanilla])
            .graveyard(P0, &[Prop::Flier])
            .library(P0, &[Card::Island, Card::Island])
            .battlefield(
                P0,
                &[
                    Card::VictorValgavothsSeneschal,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.casts(ANTHEM),
                Resolve,
                Resolve,
                ME.done_picking(),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ME.casts(ANTHEM),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.casts(ANTHEM),
                Resolve,
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
