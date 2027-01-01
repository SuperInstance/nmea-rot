# nmea-rot guide

## Sentence

```text
$--ROT,x.x,A*hh
```

Field 1 is rate of turn in degrees per minute. A leading minus means the bow turns to port. Field 2 is status `A` or `V`.

## Integer storage

Rate is stored as tenths of a degree per minute on predicate `rot_e1deg_min`. `-12.5` becomes `-125`. Extra fractional digits are `Malformed`.

## Status `V`

When status is `V`, the lift emits `sentence`, `rot_status` `V`, and `lifted_from`. It emits no `rot_e1deg_min`, even when the rate field is present.

## Missing fields

An empty rate field emits no `rot_e1deg_min`. That absence is not zero. An empty status field emits no `rot_status`.

## Checksum

The checksum is required. The payload excludes `$` and `*hh`. A bad checksum emits no facts.

## Community parse

`nmea-0183-rs` 0.9.16 stores `rate_of_turn: Option<f32>` and a valid letter. `parse_frame` accepts a missing checksum. This crate is a different contract: checksum required, integers stay integers, missing stays absent, source identity stays on every fact.
