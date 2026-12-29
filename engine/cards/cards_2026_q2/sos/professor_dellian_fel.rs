// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor Dellian Fel {2}{B}{G}
//! Legendary Planeswalker — Dellian, loyalty 5
//!
//! +2: You gain 3 life.
//! 0: You draw a card and lose 1 life.
//! −3: Destroy target creature.
//! −6: You get an emblem with "Whenever you gain life, target opponent loses that much life."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static EMBLEM: CardDef = card(
    "Professor Dellian Fel Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Carried,
            })]),
    ],
);

pub static CARD: CardDef = Printed::ProfessorDellianFel
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&gain_life(you(), 3)),
        Ability::activated(Cost::loyalty(0))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DELLIAN: &str = Card::ProfessorDellianFel;

    pub const SCENARIOS: &[Scenario] = &[
        // No emblem yet, so the opponent loses nothing.
        Scenario::new("Professor Dellian Fel's zero draws a card and costs its controller 1 life")
            .battlefield(P0, &[DELLIAN])
            .actions(&[
                ME.activates(DELLIAN, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(19),
                THEM.life(20),
                ME.has_loyalty(DELLIAN, 5),
            ]),
    ];
}
