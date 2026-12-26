## ADDED Requirements

### Requirement: Preserve saved times across time zones

The hero's last save SHALL use whole seconds since midnight UTC on January 1, 1970. Time stamps written as text, including Deep mission times and the start of a voyage, SHALL use UTC with a trailing `Z`. Whole seconds have no fraction. Otherwise the game writes the shortest of 3, 6 or 9 fractional digits that preserves the time. Reading a time with an explicit offset SHALL preserve the same instant.

#### Scenario: Mission saved in another time zone

- **WHEN** a mission ends at `2024-03-10T10:30:00+02:30` in an older save
- **THEN** the next save writes `2024-03-10T08:00:00Z` and the mission ends at the same instant

#### Scenario: Fractional seconds survive a round trip

- **WHEN** a crossing begins 123,450 microseconds after `2024-03-10T08:00:00Z`
- **THEN** its start time is saved as `2024-03-10T08:00:00.123450Z` and loads with the same precision
