// Generated from the card store by `just card header`: notes go below the end marker.
//! Custodi Soulbinders {3}{W}
//! Creature — Human Cleric, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the number of other creatures on
//! the battlefield.
//! {2}{W}, Remove a +1/+1 counter from this creature: Create a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Custodi Soulbinders
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CustodiSoulbinders
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
            ])))),
        ))
        .where_x(),
        Ability::activated(Cost::of(
            mana("{2}{W}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BINDERS: &str = Card::CustodiSoulbinders;
    const PLAINS: &str = Card::Plains;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It counts every player's other creatures and spends a counter on a Spirit")
            .hand(P0, &[BINDERS])
            .battlefield(
                P0,
                &[BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
            )
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.casts(BINDERS),
                Resolve,
                ME.pt(BINDERS, 2, 2),
                ME.activates(BINDERS, 1),
                Resolve,
                ME.pt(BINDERS, 1, 1),
                ME.controls("Spirit Token", 1),
            ]),
        Scenario::new("A second one counts the first")
            .hand(P0, &[BINDERS])
            .permanents(
                P0,
                &[Permanent::new(BINDERS).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
            .actions(&[
                ME.casts(BINDERS),
                Resolve,
                ME.controls(BINDERS, 2),
                ME.pt(BINDERS, 1, 1),
            ]),
        Scenario::new("With no other creature it dies, on the other player's turn as well")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[BINDERS])
            .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
            .actions(&[
                THEM.casts(BINDERS),
                Resolve,
                THEM.has(Zone::Graveyard, BINDERS, 1),
            ]),
    ];
}
