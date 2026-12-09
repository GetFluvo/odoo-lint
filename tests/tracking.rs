//! ODOO018: `tracking=` on a model that does not inherit `mail.thread`.

mod common;

use common::write;
use odoo_lint::linter::lint_paths;
use odoo_lint::settings::Settings;
use std::path::{Path, PathBuf};

fn module(root: &Path, name: &str, depends: &[&str], python: &str) {
    let depends: Vec<String> = depends.iter().map(|d| format!("'{d}'")).collect();
    write(
        root,
        &format!("{name}/__manifest__.py"),
        format!("{{'name': '{name}', 'depends': [{}]}}\n", depends.join(", ")),
    );
    write(root, &format!("{name}/__init__.py"), "from . import models\n");
    write(root, &format!("{name}/models.py"), python);
}

/// A miniature Odoo: `BaseModel`, `base` with partners, and `mail` with
/// `mail.thread` and its extension of `base`, which accepts `tracking`
/// on abstract models only.
fn odoo(root: &Path) -> PathBuf {
    write(
        root,
        "odoo/models.py",
        "class BaseModel:\n    def _valid_field_parameter(self, field, name):\n        return name == 'related_sudo'\n\n\nclass Model(BaseModel):\n    pass\n",
    );
    let addons = root.join("odoo/addons");
    module(
        &addons,
        "base",
        &[],
        "from odoo import fields, models\n\n\nclass Partner(models.Model):\n    _name = 'res.partner'\n\n    name = fields.Char()\n",
    );
    module(
        &addons,
        "mail",
        &["base"],
        "from odoo import models\n\n\nclass Base(models.AbstractModel):\n    _inherit = 'base'\n\n    def _valid_field_parameter(self, field, name):\n        return name == 'tracking' and self._abstract or super()._valid_field_parameter(field, name)\n\n\nclass Thread(models.AbstractModel):\n    _name = 'mail.thread'\n\n    def _valid_field_parameter(self, field, name):\n        return name == 'tracking' or super()._valid_field_parameter(field, name)\n\n\nclass Activity(models.AbstractModel):\n    _name = 'mail.activity.mixin'\n",
    );
    addons
}

const PYTHON: &str = r#"from odoo import fields, models


class Record(models.Model):
    _name = "acme.record"
    _description = "Record"

    partner_id = fields.Many2one("res.partner", tracking=True)
    name = fields.Char(tracking=10)
    note = fields.Char(tracking=False)


class Zone(models.Model):
    _name = "acme.zone"
    _inherit = ["mail.thread"]
    _description = "Zone"

    name = fields.Char(tracking=True)


class Activity(models.Model):
    _name = "acme.activity"
    _inherit = ["mail.activity.mixin"]
    _description = "Activity"

    name = fields.Char(tracking=True)


class Mixin(models.AbstractModel):
    _name = "acme.mixin"
    _description = "Mixin"

    name = fields.Char(tracking=True)


class Partner(models.Model):
    _inherit = "res.partner"

    ref = fields.Char(tracking=True)
"#;

fn messages(paths: &[PathBuf], addons_path: Vec<PathBuf>) -> Vec<(usize, String)> {
    let mut settings = Settings::default();
    settings.select = vec!["ODOO018".into()];
    settings.addons_path = addons_path;
    let mut found: Vec<(usize, String)> = lint_paths(paths, &settings)
        .into_iter()
        .map(|v| (v.line, format!("{} {}", v.code, v.message)))
        .collect();
    found.sort();
    found
}

#[test]
fn tracking_needs_mail_thread() {
    let dir = tempfile::tempdir().unwrap();
    let core = odoo(dir.path());
    let addons = dir.path().join("addons");
    module(&addons, "acme", &["mail"], PYTHON);
    let found = |line: usize, field: &str, model: &str| {
        (
            line,
            format!("ODOO018 `tracking` of `{field}` has no effect: `{model}` does not inherit `mail.thread`"),
        )
    };
    assert_eq!(
        messages(std::slice::from_ref(&addons), vec![core]),
        vec![
            found(8, "partner_id", "acme.record"),
            found(9, "name", "acme.record"),
            found(26, "name", "acme.activity"),
            found(39, "ref", "res.partner"),
        ]
    );
}

#[test]
fn mail_thread_from_another_module() {
    let dir = tempfile::tempdir().unwrap();
    let core = odoo(dir.path());
    let addons = dir.path().join("addons");
    module(
        &addons,
        "acme_thread",
        &["mail"],
        "from odoo import models\n\n\nclass Partner(models.Model):\n    _name = 'res.partner'\n    _inherit = ['res.partner', 'mail.thread']\n",
    );
    module(
        &addons,
        "acme_ref",
        &["acme_thread"],
        "from odoo import fields, models\n\n\nclass Partner(models.Model):\n    _inherit = 'res.partner'\n\n    ref = fields.Char(tracking=True)\n",
    );
    assert!(messages(&[addons.join("acme_ref")], vec![core]).is_empty());
}

#[test]
fn silent_without_dependencies() {
    let dir = tempfile::tempdir().unwrap();
    let addons = dir.path().join("addons");
    module(&addons, "acme", &["mail"], PYTHON);
    assert!(messages(std::slice::from_ref(&addons), vec![]).is_empty());
}
