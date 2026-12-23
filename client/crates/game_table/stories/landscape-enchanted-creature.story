story table 852x393 phone
// Each player has a creature with an Aura under it and room to spare. The opponent's cards are
// about 36 points wide here, too small for the profile's whole press square, and their creature
// must still be shown.
card "Grizzly Bears" #1 battlefield.yours.creatures stats(2/2)
card "Rancor" #2 battlefield.yours.others on(#1)
card "Wetland Sambar" #3 battlefield.theirs.creatures stats(2/1)
card "Pacifism" #4 battlefield.theirs.others on(#3)
card "Island" #5 battlefield.yours.lands
card "Island" #6 battlefield.theirs.lands
card library.yours x20
card library.theirs x20
