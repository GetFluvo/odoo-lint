<!-- Generated from the rule sources; run `UPDATE_DOCS=1 cargo test --test generated_docs` -->

# tracking-without-mail-thread (ODOO018)

A field sets `tracking` on a model that does not inherit `mail.thread`.

Applies to Odoo 13.0 and later.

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
