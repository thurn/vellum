// Generated from the card store by `just card header`: notes go below the end marker.
//! Evershrike {3}{W/B}{W/B}
//! Creature — Elemental Spirit, 2/2
//!
//! Flying
//! This creature gets +2/+2 for each Aura attached to it.
//! {X}{W/B}{W/B}: Return this card from your graveyard to the battlefield. You may put an Aura card
//! with mana value X or less from your hand onto the battlefield attached to it. If you don't,
//! exile this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AURAS: Amount = Amount::Times(
    2,
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Aura),
        Filter::AttachedTo(&Objects::This),
    ]))),
);

pub static CARD: CardDef = Printed::Evershrike
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(&AURAS, &AURAS, PtSigns::Plus)],
        }),
        Ability::activated(Cost::mana(mana("{X}{W/B}{W/B}")))
            .in_graveyard()
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    linked: true,
                    ..onto_battlefield(this())
                }),
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &Players::You,
                        Filter::All(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::CouldEnchant(&Objects::PutOntoBattlefieldWithThis),
                            mana_value_at_most_x(),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                if_else(
                    if_you_do(),
                    &put_onto_attached(
                        &onto_battlefield(those()),
                        &Filter::OneOf(&Objects::PutOntoBattlefieldWithThis),
                    ),
                    &exile(Objects::PutOntoBattlefieldWithThis),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHRIKE: &str = Card::Evershrike;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Evershrike returns with an Aura attached and stays")
            .interaction(&[Card::HolyStrength])
            .graveyard(P0, &[SHRIKE])
            .hand(P0, &[Card::HolyStrength])
            .battlefield(P0, &[Card::Plains; 3])
            .actions(&[
                ME.activates(SHRIKE, 1),
                ME.x(1),
                Resolve,
                ME.picks_up_to(Card::HolyStrength),
                ME.has(Zone::Battlefield, SHRIKE, 1),
                ME.has(Zone::Battlefield, Card::HolyStrength, 1),
                ME.pt(SHRIKE, 5, 6),
            ]),
        Scenario::new("Evershrike is exiled when its controller declines the Aura")
            .interaction(&[Card::HolyStrength])
            .graveyard(P0, &[SHRIKE])
            .hand(P0, &[Card::HolyStrength])
            .battlefield(P0, &[Card::Plains; 3])
            .actions(&[
                ME.activates(SHRIKE, 1),
                ME.x(1),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Exile, SHRIKE, 1),
                ME.has(Zone::Hand, Card::HolyStrength, 1),
            ]),
        Scenario::new("Evershrike is exiled when no Aura in hand can enchant it")
            .interaction(&[Card::WildGrowth])
            .graveyard(P0, &[SHRIKE])
            .hand(P0, &[Card::WildGrowth])
            .battlefield(P0, &[Card::Plains; 3])
            .actions(&[
                ME.activates(SHRIKE, 1),
                ME.x(1),
                Resolve,
                ME.has(Zone::Exile, SHRIKE, 1),
                ME.has(Zone::Hand, Card::WildGrowth, 1),
            ]),
    ];
}
