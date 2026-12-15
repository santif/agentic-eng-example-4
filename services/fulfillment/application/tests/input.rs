use fulfillment::Command;
use serde_json::json;

#[test]
fn reject_ambiguous_picker_intent() {
    for input in [
        json!({"action":"measure","order":"o","version":1,"line":"g","reason":"Damaged"}),
        json!({"action":"claim","order":"o","version":0,"quantity":"450"}),
        json!({"action":"withdraw","order":"o","version":1}),
    ] {
        assert!(
            serde_json::from_value::<Command>(input.clone()).is_err(),
            "{input}"
        );
    }
}

#[test]
fn picker_commands_use_only_their_own_fields() {
    for action in ["claim", "takeover", "release", "submit"] {
        let cmd: Command =
            serde_json::from_value(json!({"action":action,"order":"o","version":1})).unwrap();
        assert_eq!(
            serde_json::to_value(cmd).unwrap(),
            json!({"order":"o","version":1,"action":action})
        );
    }
    let withdraw: Command =
        serde_json::from_value(json!({"action":"withdraw","order":"o","version":1,"line":"g"}))
            .unwrap();
    assert_eq!(serde_json::to_value(withdraw).unwrap()["line"], "g");
    for quantity in [json!(450), json!("450"), json!("0450.00")] {
        let cmd: Command = serde_json::from_value(
            json!({"action":"measure","order":"o","line":"g","version":1,"quantity":quantity}),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(cmd).unwrap(),
            json!({"action":"measure","order":"o","line":"g","version":1,"quantity":"450","reason":""})
        );
    }
}
