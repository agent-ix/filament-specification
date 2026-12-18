// SPDX-License-Identifier: AGPL-3.0-or-later
//! Structural transport controls only; no frame execution or backend evidence.

use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::trace;
use serde_json::{Value, json};

#[path = "support/operand_slots.rs"]
mod operand_slots;

const SCHEMA: &str = include_str!("../proposals/conformance-corpus-v1/schema.json");
const PACKAGE_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const REQUEST: &str =
    include_str!("../proposals/conformance-corpus-v1/fixtures/replay-request.json");
const PACKET: &str =
    include_str!("../proposals/conformance-corpus-v1/fixtures/frame-replay-structural/packet.json");
const CHANGES: &str = include_str!(
    "../proposals/conformance-corpus-v1/fixtures/frame-replay-structural/changes.json"
);
const INPUT_SOURCE: &str = include_str!(
    "../proposals/conformance-corpus-v1/fixtures/frame-replay-structural/input-source.json"
);
const DUPLICATE: &[u8] = include_bytes!(
    "../proposals/conformance-corpus-v1/fixtures/frame-replay-structural/duplicate-member.json"
);
const PREFIX: &str = "proposals/conformance-corpus-v1/fixtures/frame-replay-structural/";
const CAPTURED_PREFIX: &str = "proposals/conformance-corpus-v1/fixtures/frame-replay-captured/";

fn parsed(text: &str) -> Value {
    operand_slots::index_view(&serde_json::from_str(text).unwrap())
}

fn validator(name: &str) -> jsonschema::Validator {
    let schema = parsed(SCHEMA);
    let wrapper = json!({
        "$schema": schema["$schema"], "$defs": schema["$defs"],
        "$ref": format!("#/$defs/{name}")
    });
    let registry = jsonschema::Registry::new()
        .add("urn:filament:checked-package:v3", parsed(PACKAGE_SCHEMA))
        .unwrap()
        .prepare()
        .unwrap();
    jsonschema::options()
        .with_registry(&registry)
        .build(&wrapper)
        .unwrap()
}

fn fixture() -> Value {
    let packet = parsed(PACKET);
    let mut request = parsed(REQUEST);
    request.as_object_mut().unwrap().remove("invocation");
    request.as_object_mut().unwrap().remove("observation");
    request["replay_target"] = json!({
        "members":{"frame_operation":{"object":"Config.ConfigVersion","operation":"attemptUpdate"}},
        "arguments":false,"occurrence_key":null,"over":null
    });
    request["source"] = packet["source"].clone();
    request["obligation_identity"] = packet["obligation_identity"].clone();
    request["backend"] = json!("structural-fixture-only");
    request["accounting_limits"] = packet["run_limits"].clone();
    request["profile_selections"] = packet["profile_selections"].clone();
    assert_eq!(
        request["declared_domains"][0],
        packet["declared_domains"][0]
    );
    request["declared_domains"]
        .as_array_mut()
        .unwrap()
        .push(packet["declared_domains"][1].clone());
    assert_eq!(request["declared_domains"], packet["declared_domains"]);
    request["byte_provision"] = json!([
        {"authority":"outer-model-label","identity":"not-the-package-key","bytes_path":"frame-replay-structural/model.semantic-ir.json"},
        {"authority":"frame-structural","identity":"attemptUpdate","bytes_path":"frame-replay-structural/invocation.json"},
        {"authority":"frame-structural","identity":"pre","bytes_path":"frame-replay-structural/pre.json"},
        {"authority":"frame-structural","identity":"post","bytes_path":"frame-replay-structural/post.json"}
    ]);
    json!({
        "format":"native-frame-replay/2",
        "accounting_identity":"filament.value.accounting/v2",
        "request":request,
        "envelope":packet
    })
}

fn assert_refuses(schema: &jsonschema::Validator, value: &Value, case: &str) {
    assert!(!schema.is_valid(value), "structural refusal: {case}");
}

#[test]
#[trace("FR-336-AC-24")]
fn every_change_and_source_preserves_the_complete_packet_shape() {
    let schema = validator("FrameReplayRequest");
    let expected_members = [
        "backend",
        "clause_node",
        "declared_domains",
        "family_payload",
        "obligation_identity",
        "occurrence_key",
        "profile_selections",
        "replay_target",
        "run_limits",
        "source",
        "trace_position",
    ];
    let changes = parsed(CHANGES);
    assert_eq!(
        changes.as_array().unwrap().len(),
        6,
        "five variants and both link differences"
    );
    for change in changes.as_array().unwrap() {
        for source in [
            json!({"kind":"witness","transcript":"<<<assertion|structural_frame|wire_shape_only|>>>"}),
            parsed(INPUT_SOURCE),
        ] {
            let mut value = fixture();
            value["envelope"]["family_payload"]["change"] = change.clone();
            value["request"]["source"] = source.clone();
            value["envelope"]["source"] = source;
            assert!(schema.is_valid(&value), "schema-only variant {change}");
            let packet = value["envelope"].as_object().unwrap();
            assert_eq!(
                packet.keys().map(String::as_str).collect::<Vec<_>>(),
                expected_members
            );
            assert_eq!(packet["family_payload"].as_object().unwrap().len(), 5);
            assert_eq!(packet["run_limits"].as_object().unwrap().len(), 11);
            assert_eq!(value["accounting_identity"], "filament.value.accounting/v2");
            assert_eq!(
                value["request"]["package"]["accounting_identity"],
                "filament.value.accounting/v2"
            );
            assert_eq!(
                value["request"]["accounting_limits"]
                    .as_object()
                    .unwrap()
                    .len(),
                11
            );
            assert_eq!(value["request"]["accounting_limits"]["work_units"], "0");
            assert_eq!(value["request"]["accounting_limits"], packet["run_limits"]);
            assert_eq!(packet["trace_position"], Value::Null);
            assert_eq!(
                value["request"]["replay_target"]["members"],
                packet["replay_target"]
            );
            let bytes = jcs_canonicalize(&value).unwrap();
            let roundtrip: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                roundtrip, value,
                "original keys, optional presence and order survive JCS"
            );
            for side in ["request", "envelope"] {
                assert_eq!(
                    roundtrip[side]["profile_selections"],
                    json!([
                        {"profile":"zeta","value":"filament.model.complete/v1"},
                        {"profile":"alpha","value":"filament.value.complete/v1"}
                    ])
                );
                let domains = &roundtrip[side]["declared_domains"];
                assert_eq!(domains.as_array().unwrap().len(), 2);
                assert_eq!(domains[0]["domain"]["kind"], "node");
                assert_eq!(domains[0]["domain"]["node"]["package"], "test/predicates");
                assert_eq!(
                    domains[0]["bound"],
                    json!({"kind":"integer_range","lower":"0","upper":"9"})
                );
                assert_eq!(domains[1]["domain"]["kind"], "population");
                assert_eq!(domains[1]["domain"]["ordinal"], "1");
                assert_eq!(
                    domains[1]["bound"],
                    json!({"kind":"cardinality","maximum":"17"})
                );
                if roundtrip[side]["source"]["kind"] == "input" {
                    assert_eq!(
                        roundtrip[side]["source"]["assignments"],
                        json!([
                            {"parameter":{"package":"test/predicates","path":["scalar_type","integer"],"ordinal":0},"value":{"kind":"integer","decimal":"-7"}},
                            {"parameter":{"package":"test/predicates","path":["scalar_type","boolean"],"ordinal":0},"value":{"kind":"boolean","value":true}}
                        ])
                    );
                }
            }
        }
    }
}

#[test]
#[trace("FR-336-AC-24")]
fn missing_and_extra_members_refuse_each_closed_frame_object() {
    let schema = validator("FrameReplayRequest");
    for change in parsed(CHANGES).as_array().unwrap() {
        let mut value = fixture();
        value["envelope"]["family_payload"]["change"] = change.clone();
        assert!(schema.is_valid(&value), "the unmutated variant must admit");
        let mut objects = vec![
            "",
            "/request",
            "/request/replay_target",
            "/request/replay_target/members",
            "/request/replay_target/members/frame_operation",
            "/envelope",
            "/envelope/obligation_identity",
            "/envelope/occurrence_key",
            "/envelope/replay_target",
            "/envelope/replay_target/frame_operation",
            "/envelope/run_limits",
            "/envelope/source",
            "/envelope/family_payload",
            "/envelope/family_payload/occurrence",
            "/envelope/family_payload/invocation",
            "/envelope/family_payload/change",
        ];
        for field in [
            "object",
            "type_name",
            "pre_type",
            "post_type",
            "relationship",
            "difference",
            "source",
            "target",
        ] {
            if change.get(field).is_some() {
                objects.push(match field {
                    "object" => "/envelope/family_payload/change/object",
                    "type_name" => "/envelope/family_payload/change/type_name",
                    "pre_type" => "/envelope/family_payload/change/pre_type",
                    "post_type" => "/envelope/family_payload/change/post_type",
                    "relationship" => "/envelope/family_payload/change/relationship",
                    "difference" => "/envelope/family_payload/change/difference",
                    "source" => "/envelope/family_payload/change/source",
                    _ => "/envelope/family_payload/change/target",
                });
            }
        }
        for path in objects {
            let object = value.pointer(path).unwrap().as_object().unwrap();
            for member in object.keys() {
                let mut missing = value.clone();
                missing
                    .pointer_mut(path)
                    .unwrap()
                    .as_object_mut()
                    .unwrap()
                    .remove(member);
                assert_refuses(&schema, &missing, &format!("{path}/{member} missing"));
            }
            let mut extra = value.clone();
            extra
                .pointer_mut(path)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert("unknown".into(), json!(true));
            assert_refuses(&schema, &extra, &format!("{path} extra member"));
        }
    }
}

#[test]
#[trace("FR-336-AC-24")]
fn target_sentinels_and_family_specific_members_refuse_wrong_shapes() {
    let schema = validator("FrameReplayRequest");
    let base = fixture();
    assert!(schema.is_valid(&base), "the unmutated request must admit");
    for (member, malformed) in [
        ("operation", "bad.name"),
        ("operation", "step\n"),
        ("operation", ""),
        ("object", "Config..ConfigVersion"),
        ("object", ".ConfigVersion"),
        ("object", "ConfigVersion."),
        ("object", "Config.ConfigVersion\n"),
        ("object", "9Config.Version"),
    ] {
        for (request, envelope) in [(true, false), (false, true), (true, true)] {
            let mut value = base.clone();
            if request {
                value["request"]["replay_target"]["members"]["frame_operation"][member] =
                    json!(malformed);
            }
            if envelope {
                value["envelope"]["replay_target"]["frame_operation"][member] = json!(malformed);
            }
            assert_refuses(
                &schema,
                &value,
                &format!("{member}={malformed:?}, R={request}, E={envelope}"),
            );
        }
    }
    for (path, wrong) in [
        ("/format", json!("native-frame-replay/1")),
        ("/format", json!("native-replay/1")),
        ("/request/replay_target/arguments", json!(true)),
        (
            "/request/replay_target/occurrence_key",
            base["envelope"]["occurrence_key"].clone(),
        ),
        (
            "/request/replay_target/over",
            json!({"population":"p","key":"k"}),
        ),
        (
            "/request/replay_target/members",
            json!({"function":"entry"}),
        ),
        ("/envelope/replay_target", json!({"state_clause":"Clause"})),
        (
            "/envelope/replay_target",
            json!({"members":base["envelope"]["replay_target"]}),
        ),
        ("/envelope/trace_position", json!("0")),
        (
            "/envelope/source",
            json!({"kind":"model_trace","states":[]}),
        ),
    ] {
        let mut value = base.clone();
        *value.pointer_mut(path).unwrap() = wrong;
        assert_refuses(&schema, &value, path);
    }
    for path in ["/request", "/request/source", "/envelope/source"] {
        let mut value = base.clone();
        value
            .pointer_mut(path)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert(
                "invocation".into(),
                json!({"authority":"a","identity":"i","revision_namespace":"r","revision":"1"}),
            );
        assert_refuses(&schema, &value, path);
    }
    let mut value = base;
    value["request"]["observation"] = json!({"authority":"a","identity":"i"});
    assert_refuses(&schema, &value, "function-only observation");
}

#[test]
#[trace("FR-336-AC-24")]
fn identity_integer_and_variant_mutations_refuse_without_alternate_spellings() {
    let schema = validator("FrameReplayRequest");
    let base = fixture();
    assert!(schema.is_valid(&base), "the unmutated request must admit");
    let mut unknown_policy_member = base.clone();
    unknown_policy_member["request"]["accounting_policy"] = json!("filament.value.accounting/v2");
    assert_refuses(
        &schema,
        &unknown_policy_member,
        "accounting_policy is an unknown extra ReplayRequest member",
    );
    let mut missing_accounting_identity = base.clone();
    missing_accounting_identity
        .as_object_mut()
        .unwrap()
        .remove("accounting_identity");
    assert_refuses(
        &schema,
        &missing_accounting_identity,
        "missing fixed accounting identity",
    );
    for (path, wrong) in [
        (
            "/accounting_identity",
            json!("filament.value.accounting/v1"),
        ),
        ("/envelope/obligation_identity/model", json!("")),
        ("/envelope/obligation_identity/ordinal", json!("0")),
        ("/envelope/occurrence_key/ordinal", json!(0)),
        ("/envelope/occurrence_key/ordinal", json!("00")),
        ("/envelope/clause_node", json!("node-text")),
        ("/envelope/clause_node/path", json!([{"nested":0}])),
        ("/envelope/run_limits/work_units", json!(0)),
        ("/envelope/run_limits/work_units", json!("01")),
        (
            "/envelope/family_payload/invocation",
            json!({"authority":"a","identity":"i","revision_namespace":"r","revision":"1"}),
        ),
        ("/envelope/family_payload/change/kind", json!("field-write")),
        (
            "/envelope/family_payload/change/object",
            json!(["population", "key"]),
        ),
    ] {
        let mut value = base.clone();
        *value.pointer_mut(path).unwrap() = wrong;
        assert_refuses(&schema, &value, path);
    }
    let mut link = base.clone();
    link["envelope"]["family_payload"]["change"] = parsed(CHANGES)[4].clone();
    for wrong in [json!("added"), json!({"kind":"changed"})] {
        link["envelope"]["family_payload"]["change"]["difference"] = wrong;
        assert_refuses(&schema, &link, "closed tagged link difference");
    }
    let mut input = base;
    input["request"]["source"] = parsed(INPUT_SOURCE);
    input["envelope"]["source"] = parsed(INPUT_SOURCE);
    assert!(
        schema.is_valid(&input),
        "the populated Input pair must admit"
    );
    for side in ["request", "envelope"] {
        for (member, malformed) in [
            ("value", json!({"kind":"integer","decimal":"-07"})),
            ("parameter", json!("positional-0")),
        ] {
            let mut value = input.clone();
            value[side]["source"]["assignments"][0][member] = malformed;
            assert_refuses(
                &schema,
                &value,
                &format!("{side} malformed assignment {member}"),
            );
        }
    }
}

#[test]
#[trace("FR-336-AC-24")]
fn schema_admits_separate_limit_fields_without_equality_semantics() {
    let schema = validator("FrameReplayRequest");
    let base = fixture();
    let mut mismatched_limits = base.clone();
    mismatched_limits["envelope"]["run_limits"]["work_units"] = json!("1");
    assert!(
        schema.is_valid(&mismatched_limits),
        "schema admits the separately represented limit fields"
    );
}

#[test]
#[trace("FR-336-AC-24")]
fn schema_admits_structural_mutations_without_reader_claims() {
    let schema = validator("FrameReplayRequest");
    let base = fixture();
    for (path, different) in [
        ("/envelope/backend", json!("another-backend")),
        (
            "/envelope/replay_target/frame_operation/operation",
            json!("anotherOperation"),
        ),
        ("/envelope/source", json!({"kind":"input","assignments":[]})),
    ] {
        let mut value = base.clone();
        *value.pointer_mut(path).unwrap() = different;
        assert!(
            schema.is_valid(&value),
            "the published schema admits this structural mutation"
        );
    }
}

#[test]
#[trace("FR-336-AC-24")]
fn duplicate_member_fixture_is_published_and_parsed_schema_shape_is_valid() {
    let collapsed: Value = serde_json::from_slice(DUPLICATE).unwrap();
    assert_eq!(collapsed, parsed(PACKET));
    assert!(
        validator("FrameWitnessPacket").is_valid(&collapsed),
        "schema validation applies to the parsed object shape and does not inspect duplicate lexical members"
    );
    let bytes =
        filament_specification::published_file(&format!("{PREFIX}duplicate-member.json")).unwrap();
    assert_eq!(
        bytes, DUPLICATE,
        "the published raw fixture retains its duplicate lexical member"
    );
}

#[test]
#[trace("FR-336-AC-24")]
fn published_document_examples_preserve_the_two_identity_domains() {
    let value = fixture();
    assert!(validator("FrameReplayRequest").is_valid(&value));
    assert_eq!(value["format"], "native-frame-replay/2");
    assert_eq!(value["accounting_identity"], "filament.value.accounting/v2");
    assert_eq!(value["request"]["accounting_limits"]["work_units"], "0");
    assert_eq!(
        value["request"]["accounting_limits"],
        value["envelope"]["run_limits"]
    );
    assert_eq!(value["envelope"]["run_limits"]["work_units"], "0");
    let file = |name: &str| {
        let bytes = filament_specification::published_file(&format!("{PREFIX}{name}")).unwrap();
        serde_json::from_slice::<Value>(bytes).unwrap()
    };
    let model = file("model.semantic-ir.json");
    assert_eq!(model["package"]["identity"], "example/config-version");
    assert!(model["package"].get("authority").is_none());
    assert_ne!(
        value["request"]["byte_provision"][0]["identity"],
        model["package"]["identity"]
    );
    let invocation = file("invocation.json");
    assert_eq!(invocation["identity"].as_object().unwrap().len(), 2);
    assert_eq!(
        invocation["identity"],
        value["envelope"]["family_payload"]["invocation"]
    );
    for (index, name) in [(1, "invocation.json"), (2, "pre.json"), (3, "post.json")] {
        let document = file(name);
        let row = &value["request"]["byte_provision"][index];
        assert_eq!(
            document["identity"],
            json!({"authority":row["authority"],"identity":row["identity"]})
        );
    }
    assert_eq!(invocation["pre"]["identity"], file("pre.json")["identity"]);
    assert_eq!(
        invocation["post"]["identity"],
        file("post.json")["identity"]
    );
    // These are byte/identity examples, not document admission or frame execution.
}

fn captured_file(path: &str) -> &'static [u8] {
    filament_specification::published_file(&format!("{CAPTURED_PREFIX}{path}"))
        .unwrap_or_else(|| panic!("missing captured fixture {path}"))
}

fn grouped_decimal(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn common_prefix_len(left: &[u8], right: &[u8]) -> usize {
    left.iter()
        .zip(right)
        .take_while(|(left, right)| left == right)
        .count()
}

#[test]
#[trace("FR-336-AC-24")]
fn captured_frame_replay_requests_and_provenance_counts_match_raw_bytes() {
    let schema = validator("FrameReplayRequest");
    let cases = [
        ("reproduced", "reproduced/request.json"),
        ("refused", "refused/request.json"),
        ("permitted-sibling", "permitted-sibling/request.json"),
    ];
    let mut requests = Vec::new();
    for (directory, path) in cases {
        let bytes = captured_file(path);
        let request: Value = serde_json::from_slice(bytes).expect("captured request JSON");
        assert!(
            request["request"].get("accounting_policy").is_none(),
            "{path} has no request-level accounting_policy member"
        );
        assert_eq!(
            request["request"]["package"]["accounting_identity"],
            "filament.value.accounting/v2",
            "{path} keeps the package's root accounting binding"
        );
        assert!(
            request["request"]["package"]["lock"]["definition_selections"]
                .as_array()
                .expect("package definition selections")
                .iter()
                .all(|selection| !selection["identity"]
                    .as_str()
                    .is_some_and(|identity| identity.starts_with("filament.value.accounting/"))),
            "{path} has no accounting-prefixed definition selection"
        );
        assert_eq!(jcs_canonicalize(&request).expect("canonical request"), bytes);
        assert!(
            schema.is_valid(&request),
            "{path} is admitted as FrameReplayRequest"
        );
        let provisions = request["request"]["byte_provision"]
            .as_array()
            .expect("request provision list");
        let provision_bytes = provisions.iter().fold(0u64, |total, provision| {
            let path = provision["bytes_path"].as_str().expect("provision path");
            total
                .checked_add(captured_file(&format!("{directory}/{path}")).len() as u64)
                .expect("provision byte total fits u64")
        });
        requests.push((directory, bytes, request, provision_bytes));
    }

    let reproduced = &requests[0];
    let refused = &requests[1];
    let reproduced_operation =
        reproduced.2["envelope"]["replay_target"]["frame_operation"]["operation"]
            .as_str()
            .expect("reproduced operation");
    let refused_operation = refused.2["envelope"]["replay_target"]["frame_operation"]["operation"]
        .as_str()
        .expect("refused operation");
    assert_ne!(reproduced_operation, refused_operation);

    let readme = std::str::from_utf8(captured_file("README.md")).expect("captured README UTF-8");
    let offset = readme
        .split_once("at byte offset ")
        .expect("documented refusal offset")
        .1
        .split_whitespace()
        .next()
        .expect("offset integer")
        .parse::<usize>()
        .expect("numeric byte offset");
    let derived_offset = common_prefix_len(reproduced.1, refused.1);
    assert_eq!(
        offset, derived_offset,
        "README offset is derived from the captured request pair"
    );
    let start = offset;
    let end = start
        .checked_add(refused_operation.len())
        .expect("replacement end offset");
    assert_eq!(
        refused.1.get(start..end),
        Some(refused_operation.as_bytes()),
        "README offset points at the changed UTF-8 operation bytes"
    );
    let mut restored = refused.1[..start].to_vec();
    restored.extend_from_slice(reproduced_operation.as_bytes());
    restored.extend_from_slice(&refused.1[end..]);
    assert_eq!(
        restored, reproduced.1,
        "reversing the documented operation replacement reconstructs reproduced/request.json"
    );

    let provenance: Value =
        serde_json::from_slice(captured_file("provenance/transport-accounting.json"))
            .expect("transport accounting JSON");
    let transport_bytes = reproduced.1.len() as u64;
    assert_eq!(
        provenance["transport_bytes"].as_u64(),
        Some(transport_bytes)
    );
    assert_eq!(
        provenance["provision_bytes"].as_u64(),
        Some(reproduced.3),
        "provision bytes are the raw bytes at the request's listed paths"
    );
    let actual_total = transport_bytes
        .checked_add(reproduced.3)
        .expect("actual byte total fits u64");
    assert_eq!(provenance["actual_total"].as_u64(), Some(actual_total));
    let provenance_readme = std::str::from_utf8(captured_file("provenance/README.md"))
        .expect("provenance README UTF-8")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(provenance_readme.contains(&format!(
        "[Transport accounting](transport-accounting.json) records {} bytes for the current request document and its provisions",
        grouped_decimal(actual_total)
    )));

    for request in &requests[1..] {
        assert_eq!(request.3, reproduced.3, "{} provisions", request.0);
    }
}
