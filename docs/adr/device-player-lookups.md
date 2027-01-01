# Device player lookups

- Status: Accepted

Give devices a separate response and database query that exclude email and other
staff-only information. Devices need player identity and display information,
not registration contact details. Include affiliation IDs for stable identity
and names to avoid a second management lookup; let operators filter categories
so devices receive only what they need.

Trim surrounding whitespace when creating or renaming players, teams,
affiliations, and affiliation categories so padding cannot distinguish names.
Require printable ASCII because the PDN uses that subset of TenFatGuys for
normal text. Each character takes one byte, so the API can enforce the PDN's
byte limit when users enter a name. All four name types share the same
punctuation restrictions. Apply the same rules to hidden categories since
operators can enable them later.

Return names exactly as stored so users see the same spelling on the device
and in the staff UI. Enforcing the rules on writes gives every client a chance
to correct a name before saving it. Keep Unicode support in the database so we
can relax the rules for future devices without changing the schema. Anyone
writing directly to the database must respect the same display limits.

Raw UUID bytes reduce size without the collision risk of shortened hashes.
Use UUIDs for identity because names can change. Limiting each name does not
bound the whole response or the memory needed to hold all affiliations.

## References

- [Device contract](../../proto/device_api.proto)
- [Shared name validation](../../src/domain/display_name.rs)
- [Player lookups](../../src/routes/players/get.rs)
- [Affiliation management](../../src/routes/affiliations.rs)
- [Event affiliations](event-affiliations.md)
