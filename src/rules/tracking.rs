//! ODOO018: `tracking=` on a field of a model that does not inherit
//! `mail.thread`. Silent without the dependencies of a module (see
//! `addons-path`) and for models with methods the index cannot know.

use crate::checker::{PythonContext, Reporter};
use crate::index::class_models;
use crate::odoo_version::OdooVersion;
use crate::rules::model_methods::closure_for;
use crate::rules::python::{classes, field_definitions};
use crate::rules::{Check, Rule};
use ruff_python_ast::Expr;
use ruff_text_size::Ranged;

pub const TRACKING_WITHOUT_MAIL_THREAD: Rule = Rule {
    code: "ODOO018",
    name: "tracking-without-mail-thread",
    summary: "A field sets `tracking` on a model that does not inherit `mail.thread`.",
    doc: r#"
## What it does

Reports `tracking=` on the fields of a model that does not inherit
`mail.thread`, as the modules the module's `depends` reach define it: none
of its classes or parents accepts the parameter (`_valid_field_parameter`).

## Why is this bad?

The field is not tracked, and Odoo logs a warning when it loads the model:
"Field ...: unknown parameter 'tracking'". CI that fails on warnings in the
log, as OCA's does, fails the module. Usually `mail.thread` is missing from
`_inherit`, or `mail` from `depends`.

## Configuration

Like [ODOO004](ODOO004.md), the check needs the code of the dependencies,
Odoo's included, in `addons-path`. An abstract model is not checked, nor a
model with methods odoo-lint cannot see (a Python mixin outside the addons,
a parent outside the closure).
"#,
    check: Check::Python(check_tracking),
    min_odoo: Some(OdooVersion::new(13, 0)),
    max_odoo: None,
};

fn check_tracking(ctx: &PythonContext, reporter: &mut Reporter) {
    let Some(module) = ctx.module else { return };
    let mut closure = None;
    for class in classes(ctx.parsed.suite()) {
        // Odoo's `mail` accepts `tracking` on any abstract model.
        if ctx
            .semantic
            .odoo_model_kind(class)
            .is_none_or(|(kind, _)| kind == "AbstractModel")
        {
            continue;
        }
        let tracked: Vec<(String, &Expr)> = field_definitions(class)
            .filter_map(|(assign, call)| {
                let value = &call
                    .arguments
                    .keywords
                    .iter()
                    .find(|k| k.arg.as_ref().is_some_and(|a| a.as_str() == "tracking"))?
                    .value;
                if matches!(value, Expr::NoneLiteral(_)) || matches!(value, Expr::BooleanLiteral(b) if !b.value) {
                    return None;
                }
                let field = assign.targets.first()?.as_name_expr()?.id.to_string();
                Some((field, value))
            })
            .collect();
        if tracked.is_empty() {
            continue;
        }
        let models = class_models(class);
        let Some(model) = models.first() else { continue };
        let closure = match &closure {
            Some(found) => found,
            None => match closure_for(module, ctx.settings) {
                Some(found) => closure.insert(found),
                None => return,
            },
        };
        // Every class and parent of the model must be known, else one
        // of them may accept the parameter.
        if !closure.defines(model) || closure.methods(model).is_none() {
            continue;
        }
        let accepts = closure
            .method_names(model)
            .get("_valid_field_parameter")
            .is_some_and(|origin| origin != "BaseModel");
        if accepts {
            continue;
        }
        for (field, value) in tracked {
            reporter.report(
                &TRACKING_WITHOUT_MAIL_THREAD,
                value.start(),
                format!("`tracking` of `{field}` has no effect: `{model}` does not inherit `mail.thread`"),
            );
        }
    }
}
