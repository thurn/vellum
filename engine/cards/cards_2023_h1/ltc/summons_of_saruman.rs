// Generated from the card store by `just card header`: notes go below the end marker.
//! Summons of Saruman {X}{U}{R}
//! Sorcery
//!
//! Amass Orcs X. Mill X cards. You may cast an instant or sorcery spell with mana value X or less
//! from among them without paying its mana cost. (To amass Orcs X, put X +1/+1 counters on an Army
//! you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army
//! creature token first.)
//! Flashback—{3}{U}{R}, Exile X cards from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Read of the face that would be cast, not of the card (see CR 601.3e).
static TERMS: CastTerms = CastTerms::FREE.spells(&Filter::AnyOf(&[
    Filter::Types(Types::INSTANT),
    Filter::Types(Types::SORCERY),
]));

pub static CARD: CardDef = Printed::SummonsOfSaruman
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}{R}"),
        parts: &[CostPart::exile_x_from_graveyard(Filter::Any)],
    }])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Amass {
            player: you(),
            army: crate::tokens::ORCS,
            count: Amount::X,
        },
        Effect::Mill {
            player: you(),
            count: Amount::X,
        },
        may_cast_below(you(), Objects::Milled, &TERMS, Amount::Plus(1, &Amount::X)),
    ]))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUMMONS: &str = Card::SummonsOfSaruman;
    const ALARM: &str = Card::RaiseTheAlarm;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Summons of Saruman with X 2 offers mana value 2 and not 3")
                .interaction(&[ALARM])
                .hand(P0, &[SUMMONS])
                .battlefield(
                    P0,
                    &[Card::Island, Card::Mountain, Card::Mountain, Card::Mountain],
                )
                .library(P0, &[ALARM, Prop::UntargetedSpell, Card::Island])
                .actions(&[
                    ME.casts(SUMMONS),
                    ME.x(2),
                    Resolve,
                    ME.deciding(DecisionKind::CastOffer, 2),
                    ME.chooses(DecisionKind::CastOffer, ALARM),
                    Resolve,
                    ME.has(Zone::Graveyard, ALARM, 1),
                ]),
        ];
}
