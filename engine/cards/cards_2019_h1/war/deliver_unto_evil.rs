// Generated from the card store by `just card header`: notes go below the end marker.
//! Deliver Unto Evil {2}{B}
//! Sorcery
//!
//! Choose up to four target cards in your graveyard. If you control a Bolas planeswalker, return
//! those cards to your hand. Otherwise, an opponent chooses two of them. Leave the chosen cards in
//! your graveyard and put the rest into your hand.
//! Exile Deliver Unto Evil.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TARGETS: Objects = target();

const BOLAS_PLANESWALKER: Filter = Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Subtype(Subtype::Bolas),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::DeliverUntoEvil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(4, TargetKind::GraveyardCard, yours()))
        .effect(&sequence(&[
            if_else(
                exists(&permanents(BOLAS_PLANESWALKER)),
                &return_to_hand(target()),
                &sequence(&[
                    choose_value(you(), ChosenKind::Opponent),
                    choose_cards_among(Players::Chosen, target(), 2),
                    return_to_hand(Objects::ExceptThose(&TARGETS)),
                ]),
            ),
            exile(this()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVIL: &str = Card::DeliverUntoEvil;
    const BOLAS: &str = Card::NicolBolasGodPharaoh;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[EVIL])
        .battlefield(P0, &[Card::Swamp; 3])
        .graveyard(P0, &[Prop::Vanilla, Prop::Flier, Prop::Instant]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("an opponent leaves two of the three targets and the third returns")
            .actions(&[
                ME.casts(EVIL),
                ME.target_count(3),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.picks(Prop::Vanilla),
                THEM.picks(Prop::Flier),
                ME.has(Zone::Hand, Prop::Instant, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                ME.has(Zone::Exile, EVIL, 1),
            ]),
        BASE.titled("with a Bolas planeswalker every target returns")
            .interaction(&[BOLAS])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, BOLAS])
            .actions(&[
                ME.casts(EVIL),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 1),
                ME.has(Zone::Exile, EVIL, 1),
            ]),
    ];
}
