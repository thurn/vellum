// Generated from the card store by `just card header`: notes go below the end marker.
//! Selvala's Stampede {4}{G}{G}
//! Sorcery
//!
//! Council's dilemma — Starting with you, each player votes for wild or free. Reveal cards from the
//! top of your library until you reveal a creature card for each wild vote. Put those creature
//! cards onto the battlefield, then shuffle the rest into your library. You may put a permanent
//! card from your hand onto the battlefield for each free vote.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

const WILD: Amount = Amount::Votes(0);
const FREE: Amount = Amount::Votes(1);

const REVEALED: Revealed =
    Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled);

const PUT_FROM_HAND: PutOnto = PutOnto {
    objects: those(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::SelvalasStampede
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["wild", "free"],
        &sequence(&[
            Effect::RevealUntilCounted {
                player: you(),
                filter: creature(),
                count: WILD,
                then: &REVEALED,
            },
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &you(), Filter::Types(Types::PERMANENT)),
                count: FREE,
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Look).places(Place::Battlefield, Place::None),
            },
            put_onto_battlefield(&PUT_FROM_HAND),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STAMPEDE: &str = Card::SelvalasStampede;
    const LANDS: &[&str] = &[Card::Forest; 6];
    const WILD: u8 = 0;
    const FREE: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("One wild and one free vote puts one from library and one from hand")
            .battlefield(P0, LANDS)
            .hand(P0, &[STAMPEDE, Prop::GreenCreature])
            .library(P0, &[Card::Forest, Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(STAMPEDE),
                Resolve,
                ME.chooses_number(WILD),
                THEM.chooses_number(FREE),
                ME.picks_up_to(Prop::GreenCreature),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::GreenCreature, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
        Scenario::new("Two wild votes and zero free votes reveals two creatures and skips hand offer")
            .battlefield(P0, LANDS)
            .hand(P0, &[STAMPEDE, Prop::GreenCreature])
            .library(P0, &[Card::Forest, Prop::Vanilla, Card::Plains, Prop::Flier])
            .actions(&[
                ME.casts(STAMPEDE),
                Resolve,
                ME.chooses_number(WILD),
                THEM.chooses_number(WILD),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
        Scenario::new("Zero wild votes and two free votes skips library reveal and offers up to two from hand")
            .battlefield(P0, LANDS)
            .hand(P0, &[STAMPEDE, Prop::Vanilla, Prop::Flier])
            .library(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(STAMPEDE),
                Resolve,
                ME.chooses_number(FREE),
                THEM.chooses_number(FREE),
                ME.picks_up_to(Prop::Vanilla),
                ME.done_picking(),
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        Scenario::new("Wild votes with an empty library do nothing and free votes still resolve")
            .battlefield(P0, LANDS)
            .hand(P0, &[STAMPEDE, Prop::Vanilla])
            .library(P0, &[])
            .actions(&[
                ME.casts(STAMPEDE),
                Resolve,
                ME.chooses_number(WILD),
                THEM.chooses_number(FREE),
                ME.picks_up_to(Prop::Vanilla),
                ME.controls(Prop::Vanilla, 1),
                ME.has_cards(Zone::Library, 0),
            ]),
    ];
}
