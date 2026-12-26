// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance of the Manse {X}{W}{U}
//! Sorcery
//!
//! Return up to X target artifact and/or non-Aura enchantment cards each with mana value X or less
//! from your graveyard to the battlefield. If X is 6 or more, those permanents are 4/4 creatures in
//! addition to their other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanceOfTheManse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    ]),
                ]),
                yours(),
                mana_value_at_most_x(),
            ]),
        ))
        .effect(&if_else(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(6)),
            &put_onto_battlefield(&PutOnto {
                changed: &[
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                ],
                ..onto_battlefield(target())
            }),
            &return_to_battlefield(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::DanceOfTheManse;
    const BASE: Scenario = Scenario::setup()
        .interaction(&[Card::SoulWarden])
        .hand(P0, &[SPELL])
        .battlefield(
            P0,
            &[
                Card::SoulWarden,
                Card::Island,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .graveyard(P0, &[Prop::Equipment]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("at X six the artifact enters as a creature")
            .actions(&[
                ME.casts(SPELL),
                ME.x(6),
                ME.target_count(1),
                Resolve,
                stack(1),
                Resolve,
                ME.pt(Prop::Equipment, 4, 4),
                ME.life(21),
            ]),
        BASE.titled("at X five the artifact does not trigger Soul Warden")
            .actions(&[
                ME.casts(SPELL),
                ME.x(5),
                ME.target_count(1),
                Resolve,
                ME.controls(Prop::Equipment, 1),
                stack(0),
            ]),
    ];
}
