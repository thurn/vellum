package org.mage.test.cards.fixtures;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class ActivatedAbilityTest extends CardTestPlayerBase {

    @Test
    public void testPingThePlayer() {
        addCard(Zone.BATTLEFIELD, playerA, "Prodigal Sorcerer");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: {this} deals", playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerB, 19);
        assertTapped("Prodigal Sorcerer", true);
    }
}
