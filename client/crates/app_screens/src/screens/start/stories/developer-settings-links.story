story table 1600x900 desktop
// A host with two guests: one through a relay, one directly.
message {"kind":"event","event":"vellum-client-open","payload":"start"}
message {"kind":"event","event":"vellum-client-handoff","payload":{"screen":"start","menu":{"route":"developer-settings"}}}
message {"kind":"event","event":"vellum-client-links","payload":[{"player":"Sam","relayed":true,"round_trip_ms":84},{"player":"Alexandria the Great of Macedon","relayed":false,"round_trip_ms":12}]}
action still
