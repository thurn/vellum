story table 1728x1117 desktop
// Dragging the Report bug window by its title moves it aside to reveal the Multiplayer
// menu card underneath while keeping the sheet within the window bounds.
message {"kind":"event","event":"vellum-client-open","payload":"start"}
action still
action press button "Multiplayer"
action still
action key Cmd+B
action still
action key Space
action still
action drag text "Report bug" to 260,360
action still
