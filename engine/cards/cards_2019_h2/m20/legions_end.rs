// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion's End {1}{B}
//! Sorcery
//!
//! Exile target creature an opponent controls with mana value 2 or less and all other creatures
//! that player controls with the same name as that creature. Then that player reveals their hand
//! and exiles all cards with that name from their hand and graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const THAT_PLAYER: Players = controller_of(THAT);
const SAME_NAME: Filter = Filter::SameNameAs(&THAT);
const OTHERS: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &THAT_PLAYER,
    filter: Filter::All(&[creature(), SAME_NAME]),
};
const IN_HAND: Objects = cards_in(Zone::Hand, &THAT_PLAYER, SAME_NAME);
const IN_GRAVEYARD: Objects = cards_in(Zone::Graveyard, &THAT_PLAYER, SAME_NAME);

pub static CARD: CardDef = Printed::LegionsEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(2)),
            ]),
        ))
        .effect(&sequence(&[
            exile(Objects::And(&THAT, &OTHERS)),
            reveal(cards_in(Zone::Hand, &THAT_PLAYER, Filter::Any)),
            exile(Objects::And(&IN_HAND, &IN_GRAVEYARD)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const END: &str = Card::LegionsEnd;

    pub const SCENARIOS: &[Scenario] = &[
        // The name and controller are read after the target has left the battlefield.
        Scenario::new("Legion's End exiles every copy of the name from one player's zones")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::GreenCreature])
            .hand(P0, &[END])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenCreature])
            .hand(P1, &[Prop::GreenCreature])
            .graveyard(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(END),
                Resolve,
                THEM.has(Zone::Exile, Prop::GreenCreature, 4),
                THEM.has(Zone::Hand, Prop::GreenCreature, 0),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 0),
                ME.has(Zone::Battlefield, Prop::GreenCreature, 1),
            ]),
    ];
}
