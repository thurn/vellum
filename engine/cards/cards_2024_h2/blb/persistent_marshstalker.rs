// Generated from the card store by `just card header`: notes go below the end marker.
//! Persistent Marshstalker {1}{B}
//! Creature — Rat Berserker, 3/1
//!
//! This creature gets +1/+0 for each other Rat you control.
//! Threshold — Whenever you attack with one or more Rats, if there are seven or more cards in your
//! graveyard, you may pay {2}{B}. If you do, return this card from your graveyard to the
//! battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::PersistentMarshstalker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::ModifyPtBy {
                power: &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Rat),
                    yours(),
                ])))),
                toughness: &Amount::Fixed(0),
                signs: PtSigns::Plus,
            }],
        }),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Rat),
            Declared::at_least(1),
        ))
        .in_graveyard()
        .only_if(&THRESHOLD)
        .effect(&sequence(&[
            Effect::MayPay {
                player: you(),
                cost: Cost::mana(mana("{2}{B}")),
            },
            if_then(
                if_you_do(),
                &put_onto_battlefield(&PutOnto {
                    objects: this(),
                    under: Some(Players::You),
                    tapped: true,
                    linked: false,
                    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
