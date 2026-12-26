// Rust guideline compliant 2026-11-30
//! Import of a CSV file, on its way to and from the page. The rules live in `kinlight-core`.

use kinlight_core::{Field, Reason};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::{Entry, Error, OwnerVault};

/// The content of a CSV file. `Debug` shows no content.
#[wasm_bindgen]
#[derive(Debug)]
pub struct CsvTable(kinlight_core::CsvTable);

#[wasm_bindgen]
impl CsvTable {
    /// Reads a CSV file.
    ///
    /// # Errors
    ///
    /// Fails with `csv_too_large`, `csv_not_utf8`, `csv_not_text`, `csv_unclosed_quote` (the error
    /// then has a `line` property) or `csv_no_line`.
    #[wasm_bindgen(constructor)]
    pub fn new(file: &[u8]) -> Result<CsvTable, Error> {
        Ok(Self(kinlight_core::CsvTable::parse(file)?))
    }

    /// Returns the values of a line, the first one being 0, or nothing after the last one.
    #[must_use]
    pub fn row(&self, index: usize) -> Option<Vec<String>> {
        self.0.row(index).map(<[String]>::to_vec)
    }

    /// Guesses which column goes to which field, from the names of the first line.
    #[must_use]
    pub fn guess(&self) -> Columns {
        let found = kinlight_core::Columns::guess(&self.0);
        Columns {
            no_names_line: found.no_names_line,
            title: found.title,
            url: found.url,
            login: found.login,
            password: found.password,
            notes: found.notes,
            procedure: found.procedure,
            extra: found.extra,
        }
    }
}

/// Which column of the file goes to which field. Columns are counted from 0.
#[wasm_bindgen]
#[derive(Debug, Clone, Default)]
pub struct Columns {
    /// The first line already holds an entry, instead of the names of the columns.
    #[wasm_bindgen(js_name = noNamesLine)]
    pub no_names_line: bool,
    /// Column of the title.
    pub title: Option<usize>,
    /// Column of the web address.
    pub url: Option<usize>,
    /// Column of the login.
    pub login: Option<usize>,
    /// Column of the password.
    pub password: Option<usize>,
    /// Column of the notes.
    pub notes: Option<usize>,
    /// Column of the procedure.
    pub procedure: Option<usize>,
    extra: Vec<usize>,
}

#[wasm_bindgen]
impl Columns {
    /// Creates a choice where no field has a column.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the other columns to copy into the notes.
    #[wasm_bindgen(js_name = setExtra)]
    pub fn set_extra(&mut self, columns: Vec<usize>) {
        self.extra = columns;
    }

    fn to_core(&self) -> kinlight_core::Columns {
        kinlight_core::Columns {
            no_names_line: self.no_names_line,
            title: self.title,
            url: self.url,
            login: self.login,
            password: self.password,
            notes: self.notes,
            procedure: self.procedure,
            extra: self.extra.clone(),
        }
    }
}

/// An entry that the import would add.
#[wasm_bindgen]
#[derive(Debug)]
pub struct NewEntry {
    entry: kinlight_core::Entry,
    /// Another entry has the same web address and login.
    #[wasm_bindgen(js_name = hasTwin, readonly)]
    pub has_twin: bool,
}

#[wasm_bindgen]
impl NewEntry {
    /// Returns a copy of the content. It has no identifier yet.
    #[must_use]
    pub fn entry(&self) -> Entry {
        Entry::unsaved(self.entry.clone())
    }
}

/// A line that the import leaves out. `reason` is a code, the numbers depend on it.
#[wasm_bindgen]
#[derive(Debug, Default)]
pub struct LeftOut {
    /// Line of the file, counted from 1.
    #[wasm_bindgen(readonly)]
    pub line: usize,
    reason: &'static str,
    field: &'static str,
    /// Length of the text, or number of values of the line.
    #[wasm_bindgen(readonly)]
    pub found: usize,
    /// Limit of the text, or number of columns.
    #[wasm_bindgen(readonly)]
    pub max: usize,
}

#[wasm_bindgen]
impl LeftOut {
    /// Returns `too_many_values`, `too_long` or `no_title`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn reason(&self) -> String {
        self.reason.to_owned()
    }

    /// Returns the name of the field that is too long, as in `Entry`, or an empty text.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn field(&self) -> String {
        self.field.to_owned()
    }
}

impl From<kinlight_core::LeftOut> for LeftOut {
    fn from(left: kinlight_core::LeftOut) -> Self {
        let mut shown = Self {
            line: left.line,
            ..Self::default()
        };
        match left.reason {
            Reason::TooManyValues { values, columns } => {
                (shown.reason, shown.found, shown.max) = ("too_many_values", values, columns);
            }
            Reason::TooLong { field, length, max } => {
                (shown.reason, shown.found, shown.max) = ("too_long", length, max);
                shown.field = match field {
                    Field::Title => "title",
                    Field::Url => "url",
                    Field::Login => "login",
                    Field::Password => "password",
                    Field::Procedure => "procedure",
                    Field::Notes => "notes",
                };
            }
            Reason::NoTitle => shown.reason = "no_title",
        }
        shown
    }
}

/// What an import would do, for the preview. Nothing is changed yet.
#[wasm_bindgen]
#[derive(Debug)]
pub struct ImportPlan(kinlight_core::ImportPlan);

#[wasm_bindgen]
impl ImportPlan {
    /// Returns how many lines with a value were read, the names of the columns aside.
    #[wasm_bindgen(getter, js_name = linesRead)]
    #[must_use]
    pub fn lines_read(&self) -> usize {
        self.0.lines_read()
    }

    /// Returns how many lines bring nothing new.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn already(&self) -> usize {
        self.0.already()
    }

    /// Returns how many entries the vault can still take.
    #[wasm_bindgen(getter, js_name = freePlaces)]
    #[must_use]
    pub fn free_places(&self) -> usize {
        self.0.free()
    }

    /// Returns the entries that would be added, in the order of the file.
    #[must_use]
    pub fn added(&self) -> Vec<NewEntry> {
        let added = self.0.added().iter();
        added
            .map(|new| NewEntry {
                entry: new.entry().clone(),
                has_twin: new.has_twin(),
            })
            .collect()
    }

    /// Returns the lines that cannot be imported.
    #[wasm_bindgen(js_name = leftOut)]
    #[must_use]
    pub fn left_out(&self) -> Vec<LeftOut> {
        let left = self.0.left_out().iter();
        left.map(|&left| left.into()).collect()
    }

    /// Returns the columns of the file that go nowhere.
    #[wasm_bindgen(js_name = columnsLeftOut)]
    #[must_use]
    pub fn columns_left_out(&self) -> Vec<usize> {
        self.0.columns_left_out().to_vec()
    }
}

#[wasm_bindgen]
impl OwnerVault {
    /// Says what an import would do, without changing anything.
    #[wasm_bindgen(js_name = planImport)]
    #[must_use]
    pub fn plan_import(&self, table: &CsvTable, columns: &Columns) -> ImportPlan {
        ImportPlan(self.0.plan_import(&table.0, &columns.to_core()))
    }

    /// Adds the entries of `plan`, which is used up, and lets the `visible_to` see the whole file.
    ///
    /// # Errors
    ///
    /// Fails with `too_many_entries` or `not_found`. Nothing is changed then.
    pub fn import(&mut self, plan: ImportPlan, visible_to: Vec<String>) -> Result<(), Error> {
        let people = visible_to
            .iter()
            .map(|id| id.parse())
            .collect::<kinlight_core::Result<Vec<_>>>()?;
        Ok(self.0.import(plan.0, &people)?)
    }
}
