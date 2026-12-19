//! `SV-AST-SHAPE-FIDELITY.18`, `SV-PARSE-STRICT.10`: the examples of IEEE 1800-2017 23.2.2.3 (`mh_nonansi`, `mh0` to
//! `mh22`, the same in 1800-2023), read by the parser and judged by the rules the integration contract gives a consumer
//! (*A port says what is written*). The fixture `rust/test_data/sv_port_kinds/lrm_23_2_2_3.json` holds each text and,
//! per port, what the standard's comment says of it: direction, net or variable, net type, data type, unpacked
//! dimensions. The parser returns only what is written; the rules below derive the rest, as a consumer would, and must
//! reach the standard's answer for every port. An example the standard calls an error must be refused.

use crate::embedding_api::{parse_grammar_profile_ast_dump_named, AstDumpOptions, ParseStatus};
use serde_json::Value;

const FIXTURE: &str = include_str!("../../../test_data/sv_port_kinds/lrm_23_2_2_3.json");

/// One port as the standard describes it; `kind`, `net_type` and `data_type` are `None` where the fixture has `null`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Port {
    port: String,
    direction: String,
    kind: Option<String>,
    net_type: Option<String>,
    data_type: Option<String>,
    unpacked: String,
}

/// The texts of a node, fields in name order, `kind` left out.
fn leaves(node: &Value) -> Vec<String> {
    match node {
        Value::String(text) => vec![text.clone()],
        Value::Array(items) => items.iter().flat_map(leaves).collect(),
        Value::Object(fields) => {
            let mut names: Vec<&String> = fields.keys().filter(|name| name.as_str() != "kind").collect();
            names.sort();
            names.into_iter().flat_map(|name| leaves(&fields[name])).collect()
        }
        _ => Vec::new(),
    }
}

fn first_leaf(node: &Value) -> String {
    leaves(node).into_iter().next().unwrap_or_default()
}

fn dims_text(dims: &Value) -> String {
    let empty = Vec::new();
    let dims = dims.as_array().unwrap_or(&empty);
    dims.iter().map(|dim| format!("[{}]", leaves(dim).join(":"))).collect()
}

fn is_absent(node: &Value) -> bool {
    node.is_null() || node.as_array().is_some_and(Vec::is_empty)
}

fn kind_of(node: &Value) -> Option<&str> {
    node.get("kind").and_then(Value::as_str)
}

/// The data type as the standard's comment writes it, with its packed dimensions; `None` when nothing is written.
fn type_text(data_type: &Value) -> Option<String> {
    if is_absent(data_type) {
        return None;
    }
    let signing = |body: &Value| match body.get("signing").filter(|signing| !is_absent(signing)) {
        Some(signing) => format!(" {}", kind_of(signing).unwrap_or("?")),
        None => String::new(),
    };
    let body = &data_type["body"];
    if kind_of(data_type) == Some("implicit") {
        let (sign, dims) = (signing(body), dims_text(&body["dims"]));
        if sign.is_empty() && dims.is_empty() {
            return None;
        }
        return Some(format!("logic{sign}{}", if dims.is_empty() { String::new() } else { format!(" {dims}") }));
    }
    let base = body.get("base").and_then(kind_of).unwrap_or("?");
    let dims = dims_text(body.get("dims").unwrap_or(&Value::Null));
    Some(format!("{base}{}{}", signing(body), if dims.is_empty() { String::new() } else { format!(" {dims}") }))
}

/// Net or variable, net type and data type of a port whose own header writes `port_type` (`net_type`, `var_keyword`,
/// `data_type`), under the direction it has: the rules of 23.2.2.3 as the contract gives them.
fn by_rules(direction: &str, port_type: &Value, default_nettype: &str) -> (String, Option<String>, Option<String>) {
    let written = type_text(&port_type["data_type"]);
    let or_logic = |text: Option<String>| Some(text.unwrap_or_else(|| "logic".to_string()));
    let net_type = &port_type["net_type"];
    if !is_absent(net_type) {
        let name = match kind_of(net_type) {
            Some("nettype") => first_leaf(&net_type["name"]),
            other => other.unwrap_or("?").to_string(),
        };
        return ("net".into(), Some(name), or_logic(written));
    }
    if !is_absent(&port_type["var_keyword"]) || direction == "ref" {
        return ("variable".into(), None, or_logic(written));
    }
    if direction == "input" || direction == "inout" {
        return ("net".into(), Some(default_nettype.into()), or_logic(written));
    }
    // An output is a net unless its data type is explicit.
    if kind_of(&port_type["data_type"]) == Some("data_type") {
        ("variable".into(), None, written)
    } else {
        ("net".into(), Some(default_nettype.into()), or_logic(written))
    }
}

fn collect<'a>(node: &'a Value, found: &mut dyn FnMut(&'a Value) -> bool) {
    if found(node) {
        return;
    }
    match node {
        Value::Array(items) => items.iter().for_each(|item| collect(item, found)),
        Value::Object(fields) => fields.values().for_each(|value| collect(value, found)),
        _ => {}
    }
}

fn derive(tree: &Value, non_ansi: bool, default_nettype: &str) -> Vec<Port> {
    let mut ports = Vec::new();
    if non_ansi {
        collect(tree, &mut |node| {
            let direction = kind_of(node).filter(|kind| ["input", "output", "inout", "ref"].contains(kind));
            let body = &node["body"];
            let (Some(direction), Some(items)) = (direction, body.get("items").filter(|_| body.get("port_type").is_some()))
            else {
                return false;
            };
            for item in items.as_array().into_iter().flatten() {
                let (kind, net_type, data_type) = by_rules(direction, &body["port_type"], default_nettype);
                ports.push(Port {
                    port: first_leaf(&item["name"]),
                    direction: direction.into(),
                    kind: Some(kind),
                    net_type,
                    data_type,
                    unpacked: dims_text(item.get("dims").unwrap_or(&Value::Null)),
                });
            }
            true
        });
        return ports;
    }
    let mut written = Vec::new();
    collect(tree, &mut |node| {
        let port = &node["port"];
        let is_port = node.get("attributes").is_some()
            && matches!(kind_of(port), Some("declared" | "inherited" | "named_dot" | "interface"));
        if is_port {
            written.push(port);
        }
        is_port
    });
    // The port before: its derived reading, and whether it was an explicit port.
    let mut previous: Option<(Port, bool)> = None;
    for port in written {
        let name = first_leaf(&port["name"]);
        let previous_direction = previous.as_ref().map(|(before, _)| before.direction.clone());
        let current = match kind_of(port) {
            Some("named_dot") => {
                let direction = match kind_of(&port["direction"]) {
                    Some(direction) => direction.to_string(),
                    None => previous_direction.unwrap_or_else(|| "inout".into()),
                };
                let current = Port { port: name, direction, kind: None, net_type: None, data_type: None, unpacked: String::new() };
                previous = Some((current.clone(), true));
                current
            }
            Some("inherited") => {
                let (before, explicit) = previous.clone().expect("an inherited port has a port before it");
                let (kind, net_type, data_type) = if explicit {
                    let nothing = serde_json::json!({"net_type": [], "var_keyword": [], "data_type": []});
                    let (kind, net_type, data_type) = by_rules(&before.direction, &nothing, default_nettype);
                    (Some(kind), net_type, data_type)
                } else {
                    (before.kind, before.net_type, before.data_type)
                };
                let unpacked = dims_text(&port["dims"]);
                let current = Port { port: name, direction: before.direction, kind, net_type, data_type, unpacked };
                previous = Some((current.clone(), false));
                current
            }
            Some("declared") => {
                let header = &port["header"];
                let direction = match kind_of(&header["direction"]) {
                    Some(direction) => direction.to_string(),
                    None => previous_direction.unwrap_or_else(|| "inout".into()),
                };
                let (kind, net_type, data_type) = by_rules(&direction, &header["port_type"], default_nettype);
                let unpacked = dims_text(&port["dims"]);
                let current = Port { port: name, direction, kind: Some(kind), net_type, data_type, unpacked };
                previous = Some((current.clone(), false));
                current
            }
            _ => continue,
        };
        ports.push(current);
    }
    ports
}

fn optional(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

#[test]
fn the_examples_of_23_2_2_3_read_as_the_standard_reads_them() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    let default_nettype = fixture["default_nettype"].as_str().expect("the fixture names the default net type");
    let examples = fixture["examples"].as_array().expect("the fixture holds the examples");
    assert_eq!(examples.len(), 24, "mh_nonansi and mh0 to mh22");
    for profile in ["sv_2017", "sv_2023"] {
        for example in examples {
            let name = example["name"].as_str().expect("each example has a name");
            let text = example["text"].as_str().expect("each example has its text");
            let outcome = parse_grammar_profile_ast_dump_named("systemverilog", profile, text, &AstDumpOptions::default());
            if let Some(error) = example.get("error") {
                assert_ne!(outcome.status, ParseStatus::Success, "{profile} {name}: the standard says {error}, so it is refused");
                continue;
            }
            assert_eq!(outcome.status, ParseStatus::Success, "{profile} {name}: {:?}", outcome.diagnostic);
            let dump = outcome.ast_dump.expect("Success carries an AST dump");
            let node: Value = serde_json::from_str(&dump.dump_json).expect("dump_json is valid JSON");
            let non_ansi = example.get("style").and_then(Value::as_str) == Some("non_ansi");
            let derived = derive(&node["content"]["Json"], non_ansi, default_nettype);
            let standard: Vec<Port> = example["ports"]
                .as_array()
                .expect("each example lists its ports")
                .iter()
                .map(|port| Port {
                    port: port["port"].as_str().expect("a port has a name").into(),
                    direction: port["direction"].as_str().expect("a port has a direction").into(),
                    kind: optional(&port["kind"]),
                    net_type: optional(&port["net_type"]),
                    data_type: optional(&port["data_type"]),
                    unpacked: port["unpacked"].as_str().unwrap_or_default().into(),
                })
                .collect();
            assert_eq!(derived, standard, "{profile} {name}: the tree, read by the contract's rules, against 23.2.2.3");
        }
    }
}
