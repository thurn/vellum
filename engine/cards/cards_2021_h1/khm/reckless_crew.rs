// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Crew {3}{R}
//! Sorcery
//!
//! Create X 2/1 red Dwarf Berserker creature tokens, where X is the number of Vehicles you control
//! plus the number of Equipment you control. For each of those tokens, you may attach an Equipment
//! you control to it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DWARF_BERSERKER: CardDef = Token::DwarfBerserkerToken.card();

const VEHICLES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Vehicle),
    Filter::Whose(&Players::You),
])));

const EQUIPMENT: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::RecklessCrew
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &DWARF_BERSERKER,
            Amount::Sum(&VEHICLES, &EQUIPMENT),
            Arrival::NONE,
        ),
        // One Equipment can't become attached to two of the tokens, so what an earlier token took
        // is no choice for a later one.
        for_each_object(
            those(),
            &sequence(&[
                may_choose(
                    you(),
                    permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                        Filter::Not(&Filter::AttachedTo(&Objects::Those)),
                    ])),
                    Prompt::new(Purpose::AttachWhich).most(1),
                ),
                attach(those(), Objects::Each),
            ]),
        ),
    ]))])
    .card()
    .creating(&[&DWARF_BERSERKER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// Two Equipment make two tokens. Were the first one offered again, the second token's
    /// controller would have to choose between them.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each of two Equipment is attached to a token of its own")
                .interaction(&[Card::ShortSword])
                .battlefield(
                    P0,
                    &[
                        Prop::Equipment,
                        Card::ShortSword,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::RecklessCrew])
                .actions(&[
                    ME.casts(Card::RecklessCrew),
                    Resolve,
                    ME.yes(),
                    ME.picks(Prop::Equipment),
                    ME.yes(),
                    ME.controls(Token::DwarfBerserkerToken.name, 2),
                    ME.token_pt(Token::DwarfBerserkerToken.name, 3, 2),
                ]),
        ];
}
