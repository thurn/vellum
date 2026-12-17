story table 1600x900 desktop
// Open Settings from the main menu and close it again, stopping in the middle of each
// exchange so the motion check sees the contents cross-fade inside a panel that stays still.
message {"kind":"event","event":"vellum-client-open","payload":"amethyst"}
action still
action nav down
action nav down
action nav confirm
action step 90ms
action still
action nav cancel
action step 90ms
action still
