//! Changes of Odoo 13.0: window actions lost `view_type`.

use super::data_elements;
use crate::checker::{PythonContext, Reporter};
use crate::fix::Fix;
use crate::odoo_version::OdooVersion;
use crate::rules::manifest::keys::remove_entry;
use crate::rules::xml::{at, child_field, delete_element, XmlContext, XmlReporter};
use crate::rules::{Check, Rule};
use crate::visit::{walk, Node};
use ruff_python_ast::Expr;
use ruff_text_size::Ranged;

const ODOO_13: Option<OdooVersion> = Some(OdooVersion::new(13, 0));

/// Keys that make a dict a window action rather than, say, a context.
const ACTION_KEYS: &[&str] = &["res_model", "res_id", "view_mode", "views", "view_id"];

pub const PYTHON_ACTION_VIEW_TYPE: Rule = Rule {
    code: "U1301",
    name: "upgrade-action-view-type",
    summary: "An action dict sets `view_type`, which actions lost in Odoo 13.0.",
    doc: r#"
## What it does

Reports the `view_type` key of the window actions Python code builds: a
dict, or `dict(...)`, with `"type": "ir.actions.act_window"` or another key
of an action (`res_model`, `res_id`, `view_mode`, `views`, `view_id`).

## Why is this bad?

Odoo 13.0 removed `view_type` from window actions; `view_mode` and `views`
say which views open. The key does nothing, and recent versions log a
warning each time the action runs: "Action ... contains custom properties
'view_type'".

## Fix safety

Safe: the key is removed, when it has its lines to itself.
"#,
    check: Check::Python(check_python_view_type),
    min_odoo: ODOO_13,
    max_odoo: None,
};

fn check_python_view_type(ctx: &PythonContext, reporter: &mut Reporter) {
    let report = |start: usize, end: usize, reporter: &mut Reporter| {
        reporter
            .report(
                &PYTHON_ACTION_VIEW_TYPE,
                ruff_text_size::TextSize::try_from(start).unwrap_or_default(),
                "`view_type` is not an action property since Odoo 13.0; `view_mode` and `views` choose the views",
            )
            .fix = remove_entry(ctx.source, start, end).map(|edit| Fix::safe("Remove `view_type`", vec![edit]));
    };
    let is_action = |key: &str, value: &Expr| {
        ACTION_KEYS.contains(&key)
            || (key == "type"
                && value
                    .as_string_literal_expr()
                    .is_some_and(|s| s.value.to_str() == "ir.actions.act_window"))
    };
    walk(ctx.parsed.suite(), |node, _| {
        let Node::Expr(expr) = node else { return };
        match expr {
            Expr::Dict(dict) => {
                let keyed = || {
                    dict.items.iter().filter_map(|item| {
                        let key = item.key.as_ref()?;
                        Some((key, key.as_string_literal_expr()?.value.to_str(), &item.value))
                    })
                };
                if !keyed().any(|(_, key, value)| is_action(key, value)) {
                    return;
                }
                for (key, _, value) in keyed().filter(|(_, key, _)| *key == "view_type") {
                    report(key.start().to_usize(), value.end().to_usize(), reporter);
                }
            }
            Expr::Call(call) if crate::semantic::func_name(&call.func) == "dict" => {
                let keywords = || {
                    call.arguments
                        .keywords
                        .iter()
                        .filter_map(|k| Some((k, k.arg.as_ref()?.as_str())))
                };
                if !keywords().any(|(k, key)| is_action(key, &k.value)) {
                    return;
                }
                for (keyword, _) in keywords().filter(|(_, key)| *key == "view_type") {
                    report(keyword.start().to_usize(), keyword.end().to_usize(), reporter);
                }
            }
            _ => {}
        }
    });
}

pub const XML_ACTION_VIEW_TYPE: Rule = Rule {
    code: "U1302",
    name: "upgrade-xml-action-view-type",
    summary: "A window action record sets `view_type`, a field Odoo 13.0 removed.",
    doc: r#"
## What it does

Reports `<field name="view_type">` in `ir.actions.act_window` records.

## Why is this bad?

Odoo 13.0 removed the field: the module fails to install with "Invalid
field 'view_type'". `view_mode` says which views open.

## Fix safety

Safe: the field is removed.
"#,
    check: Check::Xml(check_xml_view_type),
    min_odoo: ODOO_13,
    max_odoo: None,
};

fn check_xml_view_type(ctx: &XmlContext, reporter: &mut XmlReporter) {
    for file in ctx.files {
        for record in data_elements(file, &["record"]).filter(|r| r.attribute("model") == Some("ir.actions.act_window"))
        {
            if let Some(field) = child_field(record, "view_type") {
                reporter
                    .report(
                        &XML_ACTION_VIEW_TYPE,
                        file,
                        at(file, field),
                        "Window actions have no `view_type` since Odoo 13.0; remove it",
                    )
                    .fix = Some(Fix::safe("Remove `view_type`", vec![delete_element(file, field)]));
            }
        }
    }
}
