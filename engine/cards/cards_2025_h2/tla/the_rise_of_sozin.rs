// Generated from the card store by `just card header`: notes go below the end marker.
//! The Rise of Sozin {4}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Destroy all creatures.
//! II — Choose a card name. Search target opponent's graveyard, hand, and library for up to four
//! cards with that name and exile them. Then that player shuffles.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Fire Lord Sozin
//! Legendary Creature — Human Noble, 5/5
//!
//! Menace, firebending 3 (Whenever this creature attacks, add {R}{R}{R}. This mana lasts until end
//! of combat.)
//! Whenever Fire Lord Sozin deals combat damage to a player, you may pay {X}. When you do, put any
//! number of target creature cards with total mana value X or less from that player's graveyard
//! onto the battlefield under your control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Search target opponent's graveyard, hand, and library for up to four cards with that name
/// and exile them."
static SEARCH: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &target_player(),
    zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
    filter: Filter::Chosen(ChosenKind::CardName),
    count: Amount::Fixed(4),
    found: Found::Exile,
    either: false,
};

pub static CARD: CardDef = card_with_shape(
    Card::TheRiseOfSozin,
    PrintedShape::TheRiseOfSozin,
    &[
        Printed::TheRiseOfSozin.abilities(&[
            Ability::chapter(1).effect(&destroy(permanents(creature()))),
            Ability::chapter(2)
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    choose_value(you(), ChosenKind::CardName),
                    SEARCH,
                ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::FireLordSozin
            .keywords(Keywords::MENACE)
            .abilities(&[
                firebending(3),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
                    may_pay(you(), mana("{X}")),
                    reflexive_carrying(if_you_do(), 2, &Amount::ThatMany),
                ])),
                Ability::triggered(&Trigger::REFLEXIVE)
                    .target(
                        &TargetSpec::up_to(u8::MAX, TargetKind::GraveyardCard, creature())
                            .that_player_controls()
                            .total_at_most(Stat::ManaValue, &Amount::Carried),
                    )
                    .effect(&put_onto_battlefield(&onto_battlefield_under(
                        target(),
                        you(),
                    ))),
            ]),
    ],
);
