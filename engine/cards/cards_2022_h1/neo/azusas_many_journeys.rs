// Generated from the card store by `just card header`: notes go below the end marker.
//! Azusa's Many Journeys {1}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — You may play an additional land this turn.
//! II — You gain 3 life.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Likeness of the Seeker
//! Enchantment Creature — Human Monk, 3/3
//!
//! Whenever this creature becomes blocked, untap up to three lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AzusasManyJourneys,
    PrintedShape::AzusasManyJourneys,
    &[
        Printed::AzusasManyJourneys.abilities(&[
            Ability::chapter(1).effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::ExtraLandPlays(1),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
            Ability::chapter(2).effect(&gain_life(you(), 3)),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::LikenessOfTheSeeker.abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED)
            .effect(&untap_up_to(
                you(),
                3,
                permanents(Filter::All(&[land(), yours()])),
            ))]),
    ],
);
