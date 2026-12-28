// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief Montgomery Scott {2}{G}{U}
//! Legendary Creature — Human Artificer, 3/3
//!
//! Strange new worlds — {6}, {T}: You may put a creature or Spacecraft card from your hand onto the
//! battlefield. It enters with X additional +1/+1 counters on it if it's a creature and X
//! additional charge counters on it if it's a Spacecraft, where X is the number of differently
//! named lands you control.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_BY_NAME: Amount = Amount::Distinct(
    Quality::Name,
    &permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
);

static ENTERS_WITH_COUNTERS: PutOnto = PutOnto {
    counters: &[
        (CounterKind::PlusOne, LANDS_BY_NAME),
        (CounterKind::Charge, LANDS_BY_NAME),
    ],
    ..onto_battlefield(those())
};

pub static CARD: CardDef = Printed::ChiefMontgomeryScott
    .abilities(
        &[Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Spacecraft),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                Effect::Bring(Bring::ReturnCountedByFilter {
                    put: &ENTERS_WITH_COUNTERS,
                    only: &[
                        (CounterKind::PlusOne, &Filter::Types(Types::CREATURE)),
                        (CounterKind::Charge, &Filter::Subtype(Subtype::Spacecraft)),
                    ],
                }),
            ]))
            .where_x()],
    )
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCOTT: &str = Card::ChiefMontgomeryScott;
    const DAWNSIRE: &str = Card::DawnsireSunstarDreadnought;
    const ISLAND: &str = Card::Island;
    /// Six lands with two names.
    const BOARD: [&str; 7] = [SCOTT, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, Card::Forest];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Scott's creature enters with a +1/+1 counter for each land name")
            .battlefield(P0, &BOARD)
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.activates(SCOTT, 0),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
                ME.counters(Prop::Vanilla, CounterKind::Charge, 0),
            ]),
        Scenario::new("Scott's Spacecraft enters with a charge counter for each land name")
            .interaction(&[DAWNSIRE])
            .battlefield(P0, &BOARD)
            .hand(P0, &[DAWNSIRE])
            .actions(&[
                ME.activates(SCOTT, 0),
                Resolve,
                ME.picks_up_to(DAWNSIRE),
                ME.counters(DAWNSIRE, CounterKind::Charge, 2),
                ME.counters(DAWNSIRE, CounterKind::PlusOne, 0),
            ]),
    ];
}
