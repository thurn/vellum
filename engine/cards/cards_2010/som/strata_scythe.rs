// Generated from the card store by `just card header`: notes go below the end marker.
//! Strata Scythe {3}
//! Artifact — Equipment
//!
//! Imprint — When this Equipment enters, search your library for a land card, exile it, then
//! shuffle.
//! Equipped creature gets +1/+1 for each land on the battlefield with the same name as the exiled
//! card.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each land on the battlefield with the same name as the exiled card".
const SAME_NAME: Amount = Amount::Count(&permanents(Filter::All(&[
    land(),
    Filter::SameNameAs(&Objects::ExiledWithThis),
])));

pub static CARD: CardDef = Printed::StrataScythe
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .effect(&search(
                you(),
                Filter::Types(Types::LAND),
                Found::ExileWithThis,
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&SAME_NAME, &SAME_NAME)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EQUIP: Action = ME.activates(Card::StrataScythe, 2);

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "the equipped creature grows for each land named as the one searched for",
            )
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Card::Forest])
            .hand(P0, &[Card::StrataScythe])
            .library(P0, &[Card::Forest, Card::Island, Card::Plains])
            .actions(&[
                ME.casts(Card::StrataScythe),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Forest),
                ME.has(Zone::Exile, Card::Forest, 1),
                EQUIP,
                Resolve,
                ME.pt(Prop::GreenCreature, 5, 5),
            ]),
        ];
}
