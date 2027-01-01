# nmea-rot agent contract

## Call

- `lift_sentence(source_id, line) -> Lifted`
- `lift_log(text) -> Vec<(line_number, Lifted)>`
- `facts_as_lines(facts) -> String`
- `xor_checksum(payload) -> u8` where `payload` excludes `$` and `*hh`
- `ROT_STATUS_LETTERS` is `AV`

## Success

`Lifted::Facts` is a non-empty vector. Every fact has the same `source_id` and the same original `sentence`. Predicates are only `sentence`, `rot_e1deg_min`, `rot_status`, and `lifted_from`.

| Predicate | Arguments | When emitted |
|---|---|---|
| `sentence` | `source_id`, `'rot'`, talker | every accepted ROT |
| `rot_e1deg_min` | `source_id`, integer tenths | rate present and status is not `V` |
| `rot_status` | `source_id`, `'A'` or `'V'` | status present |
| `lifted_from` | `source_id`, original sentence | every accepted ROT |

## Failure

`Lifted::Rejected` means emit nothing for that line. Record the line number and the `Reject` value. Do not retry by stripping the checksum.

## Invariants

- A rejected line does not consume a `nmeaN` id.
- Integers are the stored values. Do not round-trip them through `f64`.
- Status `V` emits status and no rate.
- A missing rate is not zero. Rate `0.0` is stored as `0`.
- Source identity stays on every fact.
- Unknown sentence ids are `UnknownSentence`.

## Out of scope

Serial I/O, framing, HDG, HDM, RSA, VBW, AIS, unit conversion, and classifying VOID. Status `V` is a later `nmea-void` input if the caller passes `rot_status`.

## Does not prove

A successful lift does not prove that the gyro is certified.

Status `V` does not prove a zero rate.

A missing rate does not prove rate `0`.

A good checksum does not prove the talker.
