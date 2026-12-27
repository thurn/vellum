// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Prison {5}
//! Artifact
//!
//! Imprint — When this artifact enters, you may have target player reveal their hand. If you do,
//! choose a nonland card from it and exile that card.
//! Whenever a player casts a spell that shares a color or mana value with the exiled card, this
//! artifact deals 2 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Shares a color or mana value".
const COLOR_OR_MANA_VALUE: &[vellum_card::SharedQuality] = &[
    vellum_card::SharedQuality::Color,
    vellum_card::SharedQuality::ManaValue,
];

pub static CARD: CardDef = Printed::ThoughtPrison
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                may(you(), &reveal(hand_of(&target_player()))),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        choose(
                            you(),
                            cards_in(
                                Zone::Hand,
                                &target_player(),
                                Filter::Not(&Filter::Types(Types::LAND)),
                            ),
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                        exile_linked(those()),
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::casts(
            Players::EachPlayer,
            Filter::SharesOneOf(&COLOR_OR_MANA_VALUE, &Objects::ExiledWithThis),
        ))
        .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRISON: &str = Card::ThoughtPrison;

    /// Player 0's Thought Prison exiles Lightning Bolt, a red card of mana value 1, from player
    /// 1's hand.
    const IMPRINT: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Island; 6])
        .battlefield(
            P1,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[PRISON, Card::Opt]);

    pub const SCENARIOS: &[Scenario] = &[
        IMPRINT
            .titled("a spell with the exiled card's mana value and another color is punished")
            .interaction(&[Card::LightningBolt, Card::Opt])
            .hand(P1, &[Card::LightningBolt, Card::Forest])
            .actions(&[
                ME.casts(PRISON),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, Card::LightningBolt, 1),
                ME.casts(Card::Opt),
                stack(2),
                Resolve,
                ME.life(18),
                THEM.life(20),
            ]),
        IMPRINT
            .titled("a spell that shares neither a color nor the mana value is not")
            .interaction(&[Card::LightningBolt, Card::Divination])
            .hand(P0, &[PRISON, Card::Divination])
            .battlefield(P0, &[Card::Island; 8])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(PRISON),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, Card::LightningBolt, 1),
                ME.casts(Card::Divination),
                stack(0),
                ME.life(20),
            ]),
        IMPRINT
            .titled("a declined reveal exiles nothing, and no spell is punished")
            .interaction(&[Card::LightningBolt, Card::Opt])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(PRISON),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.no(),
                THEM.has(Zone::Hand, Card::LightningBolt, 1),
                ME.casts(Card::Opt),
                stack(1),
                ME.life(20),
            ]),
    ];
}
