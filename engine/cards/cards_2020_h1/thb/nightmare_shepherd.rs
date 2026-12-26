// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare Shepherd {2}{B}{B}
//! Enchantment Creature — Demon, 4/4
//!
//! Flying
//! Whenever another nontoken creature you control dies, you may exile it. If you do, create a token
//! that's a copy of that creature, except it's 1/1 and it's a Nightmare in addition to its other
//! types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NightmareShepherd
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &exile(that_card_from_your_graveyard())),
        if_then(
            Condition::Did,
            &create_copy_except(you(), that_card(), ExceptIx::new(0)),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::AddSubtype(Subtype::Nightmare),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Nightmare Shepherd exiles the dead card and makes a 1/1")
                .interaction(&[Card::Murder])
                .hand(P0, &[Card::Murder])
                .battlefield(
                    P0,
                    &[
                        Card::NightmareShepherd,
                        Prop::Vanilla,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .actions(&[
                    ME.casts(Card::Murder),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.token_pt(Prop::Vanilla, 1, 1),
                ]),
        ];
}
