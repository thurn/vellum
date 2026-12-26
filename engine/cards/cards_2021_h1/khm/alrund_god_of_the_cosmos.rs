// Generated from the card store by `just card header`: notes go below the end marker.
//! Alrund, God of the Cosmos {3}{U}{U}
//! Legendary Creature — God, 1/1
//!
//! Alrund gets +1/+1 for each card in your hand and each foretold card you own in exile.
//! At the beginning of your end step, choose a card type, then reveal the top two cards of your
//! library. Put all cards of the chosen type revealed this way into your hand and the rest on the
//! bottom of your library in any order.
//!
//! Hakka, Whispering Raven {1}{U}
//! Legendary Creature — Bird, 2/3
//!
//! Flying
//! Whenever Hakka deals combat damage to a player, return it to its owner's hand, then scry 2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEM: Objects = Objects::RevealedBy(&Players::You);
const CHOSEN: Filter = Filter::Chosen(ChosenKind::CardType);

static IN_HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));
static FORETOLD: Amount = Amount::Count(&Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[Filter::Foretold, Filter::Owned(&Players::You)]),
});

pub static CARD: CardDef = card_with_shape(
    Card::AlrundGodOfTheCosmos,
    PrintedShape::AlrundGodOfTheCosmos,
    &[
        Printed::AlrundGodOfTheCosmos.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: this(),
                condition: None,
                modifications: &[
                    Modification::plus_pt_by(&IN_HAND, &IN_HAND),
                    Modification::plus_pt_by(&FORETOLD, &FORETOLD),
                ],
            }),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
                choose_value(you(), ChosenKind::CardType),
                reveal(top_of_library(&Players::You, 2)),
                return_to_hand(matching(&THEM, CHOSEN)),
                put_into_library(
                    matching(&THEM, Filter::Not(&CHOSEN)),
                    LibraryPosition::BottomAnyOrder,
                ),
            ])),
        ]),
        Printed::HakkaWhisperingRaven
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&sequence(&[return_to_hand(this()), scry(you(), 2)])),
            ]),
    ],
);
