// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuktuk Scrapper {3}{R}
//! Creature — Goblin Artificer Ally, 2/2
//!
//! Whenever this creature or another Ally you control enters, you may destroy target artifact. If
//! that artifact is put into a graveyard this way, this creature deals damage to that artifact's
//! controller equal to the number of Allies you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALLY_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);
const YOUR_ALLIES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Ally),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::TuktukScrapper
    .abilities(&[Ability::triggered(&ALLY_ENTERS)
        .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
        .effect(&sequence(&[
            may(you(), &destroy(target())),
            if_then(
                Condition::Is(those(), Filter::InZone(Zone::Graveyard)),
                &Effect::DealDamage {
                    to: Recipients::Players(its_controller()),
                    amount: Amount::Count(&YOUR_ALLIES),
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a destroyed artifact token counts as put into a graveyard")
                .interaction(&[Card::StrikeItRich])
                .battlefield(P0, &[Card::Mountain; 4])
                .hand(P0, &[Card::TuktukScrapper])
                .hand(P1, &[Card::StrikeItRich])
                .permanents(P1, &[Permanent::token(TREASURE)])
                .actions(&[
                    ME.casts(Card::TuktukScrapper),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    THEM.controls(TREASURE, 0),
                    THEM.life(19),
                ]),
        ];
}
