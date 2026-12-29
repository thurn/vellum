// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke Prejudice {U}{U}{U}{U}
//! Enchantment
//!
//! Whenever an opponent casts a creature spell that doesn't share a color with a creature you
//! control, counter that spell unless that player pays {X}, where X is its mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature spell that doesn't share a color with a creature you control". A colorless spell
/// shares none, and neither does any spell while you control no creatures.
const UNLIKE_YOURS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::SharesColorWith(&Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))),
]);

pub static CARD: CardDef = Printed::InvokePrejudice
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, UNLIKE_YOURS))
            .where_x()
            .effect(&unless(
                &counter(Objects::TriggeredOn),
                that_player(),
                Cost::part(&CostPart::GenericFor(&Amount::ManaValue(
                    Objects::TriggeredOn,
                ))),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PREJUDICE: &str = Card::InvokePrejudice;

    /// The second player has Invoke Prejudice and `theirs`, and the first casts from `hand`.
    const fn facing(
        name: &'static str,
        theirs: &'static [&'static str],
        hand: &'static [&'static str],
    ) -> Scenario {
        Scenario::new(name)
            .battlefield(P1, theirs)
            .hand(P0, hand)
            .battlefield(
                P0,
                &[Card::Island, Card::Forest, Card::Plains, Card::Island],
            )
    }

    pub const SCENARIOS: &[Scenario] = &[
        facing(
            "A colorless creature spell is countered when its caster declines to pay",
            &[PREJUDICE, Prop::GreenCreature],
            &[Prop::ColorlessCreature],
        )
        .actions(&[
            ME.casts(Prop::ColorlessCreature),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, Prop::ColorlessCreature, 1),
        ]),
        facing(
            "A creature spell is countered when you control no creatures",
            &[PREJUDICE],
            &[Prop::Vanilla],
        )
        .actions(&[
            ME.casts(Prop::Vanilla),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ]),
        facing(
            "Paying the spell's mana value keeps it from being countered",
            &[PREJUDICE, Prop::GreenCreature],
            &[Prop::Vanilla],
        )
        .actions(&[
            ME.casts(Prop::Vanilla),
            Resolve,
            ME.yes(),
            Resolve,
            ME.controls(Prop::Vanilla, 1),
            ME.tapped(Card::Island, 2),
            ME.tapped(Card::Forest, 1),
            ME.tapped(Card::Plains, 1),
        ]),
        facing(
            "A spell of two colors that shares one with your creature does not trigger",
            &[PREJUDICE, Prop::GreenCreature],
            &[Prop::GreenWhiteCreature],
        )
        .actions(&[
            ME.casts(Prop::GreenWhiteCreature),
            Resolve,
            ME.controls(Prop::GreenWhiteCreature, 1),
        ]),
        Scenario::new("Your own creature spell does not trigger")
            .battlefield(P0, &[PREJUDICE, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("The second opponent among three players must pay")
            .seats(3)
            .at(3, P2, TurnStep::PrecombatMain)
            .battlefield(P0, &[PREJUDICE])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .battlefield(
                P2,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P2, &[Prop::Vanilla])
            .actions(&[
                Player(P2).casts(Prop::Vanilla),
                Resolve,
                Player(P2).yes(),
                Resolve,
                Player(P2).controls(Prop::Vanilla, 1),
                Player(P2).tapped(Card::Island, 4),
                THEM.tapped(Card::Forest, 0),
            ]),
    ];
}
