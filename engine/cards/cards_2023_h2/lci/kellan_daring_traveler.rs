// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellan, Daring Traveler {1}{W}
//! Legendary Creature — Human Faerie Scout, 2/3
//!
//! Whenever Kellan attacks, reveal the top card of your library. If it's a creature card with mana
//! value 3 or less, put it into your hand. Otherwise, you may put it into your graveyard.
//!
//! Journey On {G}
//! Sorcery — Adventure
//!
//! Create X Map tokens, where X is one plus the number of opponents who control an artifact. (Then
//! exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MAP;

const SMALL_CREATURE: Filter = Filter::All(&[creature(), mana_value_at_most(3)]);

const AN_ARTIFACT_OF_YOURS: Objects =
    permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]));

/// "One plus the number of opponents who control an artifact": each is "you" in turn.
static MAPS: Amount = Amount::Plus(
    1,
    &Amount::PlayersWho(Players::EachOpponent, &exists(&AN_ARTIFACT_OF_YOURS)),
);

pub static CARD: CardDef = card_with_shape(
    Card::KellanDaringTraveler,
    PrintedShape::KellanDaringTraveler,
    &[
        Printed::KellanDaringTraveler.abilities(&[whenever_attacks(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(
                Condition::Is(those(), SMALL_CREATURE),
                &return_to_hand(those()),
                &may(you(), &put_into_graveyard(those())),
            ),
        ]))]),
        Printed::JourneyOn.abilities(&[Ability::spell()
            .effect(&create_tokens_arriving(you(), &MAP, MAPS, Arrival::NONE))
            .where_x()]),
    ],
)
.creating(&[&MAP]);
