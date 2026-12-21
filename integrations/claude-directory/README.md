# odoo-lint skill for Claude

Teaches Claude to lint and fix Odoo addons with
[odoo-lint](https://github.com/GetFluvo/odoo-lint) (`odl`): pylint-odoo's
checks, OCA's manifest, XML and PO checks, translation files Odoo cannot load,
and upgrade checks for newer Odoo versions.

This is the directory edition: one skill that tells Claude when to run `odl`,
how to treat findings and fixes, and how Odoo loads translations. It runs
nothing by itself and sends no data anywhere; Claude runs `odl` in your
project when the skill applies.

## Requirements

`odl` must be installed and on the PATH; the
[odoo-lint documentation](https://odoo-lint.readthedocs.io) explains how. The
skill does not install it.

## Full plugin

The odoo-lint plugin in the project's own marketplace also has tools and a hook
that lints every addon file after Claude edits it; see the
[odoo-lint documentation](https://odoo-lint.readthedocs.io).

## Configuration

`odl` reads `[tool.odoo-lint]` from `pyproject.toml`, or `odoo-lint.toml`;
see [Configuration](https://odoo-lint.readthedocs.io/en/latest/configuration.html).

## License

MIT
