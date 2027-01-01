# nmea-rot

`nmea-rot` lifts one checksum-checked NMEA 0183 ROT sentence into integer rate of turn and status. Rate is tenths of a degree per minute. Status `V` emits status and no rate. A missing rate is not zero.

Community `nmea-0183-rs` 0.9.16 stores `rate_of_turn: Option<f32>`. This crate keeps integers and requires the checksum.

This crate does not open a serial port. Source identity stays on every fact.

This is an independent crate. The library has no dependencies.

## Install

The library name is `nmea_rot`.

```rust
use nmea_rot::{lift_sentence, Arg, Lifted};

match lift_sentence("nmea1", "$HEROT,-12.5,A*30") {
    Lifted::Facts(facts) => {
        let rate = facts.iter().find(|fact| fact.pred == "rot_e1deg_min").unwrap();
        assert_eq!(rate.args[1], Arg::Int(-125));
    }
    Lifted::Rejected(reason) => println!("rejected: {reason:?}"),
}
```

## Level 1 — checksum required

A missing or bad checksum emits no facts.

## Level 2 — integers stay integers

`-12.5` degrees per minute is stored as `-125`. It is not stored as a float.

## Level 3 — status `V` and a missing rate

Status `V` emits `rot_status` and no `rot_e1deg_min`. An empty rate field emits no rate fact. Zero rate `0.0` is stored as `0`.

## Level 4 — what a successful lift does not prove

A good checksum does not prove the gyro. Status `V` is not a zero rate. A missing rate is not zero.

## For agents

1. Require the checksum.
2. Keep `rot_e1deg_min` as an integer.
3. On status `V`, keep status and drop the rate.
4. Do not invent a missing rate as zero.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
