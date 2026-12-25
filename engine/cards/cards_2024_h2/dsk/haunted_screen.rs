// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Screen {3}
//! Artifact
//!
//! {T}: Add {W} or {B}.
//! {T}, Pay 1 life: Add {G}, {U}, or {R}.
//! {7}: Put seven +1/+1 counters on this artifact. It becomes a 0/0 Spirit creature in addition to
//! its other types. Activate only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedScreen
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet {
                colors: 0b01_1010,
                amount: 1,
            },
        ),
        Ability::activated(Cost::mana(mana("{7}")))
            .activate_only_once()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 7),
                modify(
                    this(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Spirit),
                    ],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
