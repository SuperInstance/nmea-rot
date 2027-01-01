use nmea_rot::{facts_as_lines, lift_log, lift_sentence, xor_checksum, Arg, Lifted, Reject};

fn sentence(payload: &str) -> String {
    format!("${payload}*{:02X}", xor_checksum(payload))
}

fn int_pred(facts: &[nmea_rot::Fact], pred: &str) -> i64 {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Int(value)) => *value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn atom_pred<'a>(facts: &'a [nmea_rot::Fact], pred: &str) -> &'a str {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Atom(value)) => value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn assert_source(facts: &[nmea_rot::Fact], source_id: &str, line: &str) {
    assert!(facts
        .iter()
        .all(|f| f.source_id == source_id && f.sentence == line));
}

fn assert_no_pred(facts: &[nmea_rot::Fact], pred: &str) {
    assert!(facts.iter().all(|f| f.pred != pred), "unexpected {pred}");
}

#[test]
fn valid_rate_stores_integer_tenths() {
    let line = "$HEROT,-12.5,A*30";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            assert_eq!(atom_pred(&facts, "sentence"), "rot");
            assert_eq!(int_pred(&facts, "rot_e1deg_min"), -125);
            assert_eq!(atom_pred(&facts, "rot_status"), "A");
            assert_source(&facts, "nmea1", line);
        }
        other => panic!("{other:?}"),
    }
}

/// First falsifier named by the job: status `V` emits status and no rate.
#[test]
fn status_v_emits_status_and_no_rate() {
    let line = "$HEROT,-12.5,V*27";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            assert_eq!(atom_pred(&facts, "rot_status"), "V");
            assert_no_pred(&facts, "rot_e1deg_min");
            assert_source(&facts, "nmea1", line);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_rate_is_not_zero() {
    let line = "$HEROT,,A*05";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            assert_eq!(atom_pred(&facts, "rot_status"), "A");
            assert_no_pred(&facts, "rot_e1deg_min");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn zero_rate_stays_zero() {
    match lift_sentence("nmea1", "$HEROT,0.0,A*2B") {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "rot_e1deg_min"), 0);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_status_stays_absent() {
    let line = sentence("HEROT,-12.5,");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "rot_e1deg_min"), -125);
            assert_no_pred(&facts, "rot_status");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_checksum_emits_no_facts() {
    match lift_sentence("nmea1", "$HEROT,-12.5,A*00") {
        Lifted::Rejected(Reject::BadChecksum { expected, found }) => {
            assert_eq!(expected, 0x30);
            assert_eq!(found, 0x00);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_checksum_emits_no_facts() {
    match lift_sentence("nmea1", "$HEROT,-12.5,A") {
        Lifted::Rejected(Reject::MissingChecksum) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn unknown_sentence_is_rejected() {
    match lift_sentence("nmea1", &sentence("HCHDG,123.4,1.2,E,2.3,W")) {
        Lifted::Rejected(Reject::UnknownSentence(id)) => assert_eq!(id, "HDG"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn extra_fractional_digit_is_malformed() {
    match lift_sentence("nmea1", &sentence("HEROT,-12.55,A")) {
        Lifted::Rejected(Reject::Malformed(_)) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn unknown_status_is_malformed() {
    match lift_sentence("nmea1", &sentence("HEROT,-12.5,X")) {
        Lifted::Rejected(Reject::Malformed(_)) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn facts_as_lines_quotes_atoms() {
    let line = "$HEROT,-12.5,A*30";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            let text = facts_as_lines(&facts);
            assert!(text.contains("sentence('nmea1', 'rot', 'HE')."));
            assert!(text.contains("rot_e1deg_min('nmea1', -125)."));
            assert!(text.contains("rot_status('nmea1', 'A')."));
            assert!(text.contains(&format!("lifted_from('nmea1', '{line}').")));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn rejected_lines_do_not_consume_ids() {
    let log = "$HEROT,-12.5,A*30\n$HEROT,-12.5,A*00\n$TIROT,35.0,A*0D\n";
    let lifted = lift_log(log);
    let ids: Vec<_> = lifted
        .iter()
        .filter_map(|(_, item)| match item {
            Lifted::Facts(facts) => Some(facts[0].source_id.clone()),
            Lifted::Rejected(_) => None,
        })
        .collect();
    assert_eq!(ids, vec!["nmea1", "nmea2"]);
}

#[test]
fn every_single_bit_checksum_flip_is_rejected() {
    let good = "$HEROT,-12.5,A*30";
    let Lifted::Facts(_) = lift_sentence("nmea1", good) else {
        panic!("fixture");
    };
    let (payload, _) = good[1..].split_once('*').unwrap();
    for bit in 0..8 {
        let bad = format!("${payload}*{:02X}", xor_checksum(payload) ^ (1 << bit));
        match lift_sentence("nmea1", &bad) {
            Lifted::Rejected(Reject::BadChecksum { .. }) => {}
            other => panic!("bit {bit}: {other:?}"),
        }
    }
}

#[test]
fn rate_stays_integer_not_float() {
    match lift_sentence("nmea1", "$TIROT,35.0,A*0D") {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "rot_e1deg_min"), 350);
            assert_ne!(int_pred(&facts, "rot_e1deg_min"), 35);
        }
        other => panic!("{other:?}"),
    }
}
