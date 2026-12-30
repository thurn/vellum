use crate::prelude::*;

/// "When this creature enters or dies".
const ENTERS_OR_DIES: Trigger = Trigger::ENTERS.also(&Trigger::DIES);

pub static CARD: CardDef = Printed::ChaosDefiler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&ENTERS_OR_DIES).effect(&sequence(&[
        Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
            players: Players::EachOpponent,
            among: nonland(),
            prompt: Prompt::new(Purpose::Choose).most(1),
        }),
        // An indestructible permanent is never the one picked (ruling of 2022-10-07).
        choose_at_random(Objects::Matching(
            &those(),
            Filter::Not(&Filter::Keywords(Keywords::INDESTRUCTIBLE)),
        )),
        destroy(those()),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Battle Cannon")])
    .card();
