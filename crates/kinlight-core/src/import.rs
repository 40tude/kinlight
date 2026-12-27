// Rust guideline compliant 2026-11-30
//! Import of entries from a CSV file, exported by a password manager or home made.
//!
//! Three steps, so that nothing is added before the owner has seen it: [`CsvTable::parse`] reads
//! the file, [`OwnerVault::plan_import`] says what an import would do, [`OwnerVault::import`] does
//! it. The rules, with examples, are in `docs/archive/csv_import.md`.
//!
//! An import only adds: it never changes the content of an entry, never removes one and never
//! takes a visibility away.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug, Formatter};

use zeroize::Zeroizing;

use crate::error::{Kind, Result};
use crate::limits::{
    MAX_CSV_BYTES, MAX_ENTRIES, MAX_LOGIN_CHARS, MAX_NOTES_CHARS, MAX_PASSWORD_CHARS,
    MAX_PROCEDURE_CHARS, MAX_TITLE_CHARS, MAX_URL_CHARS,
};
use crate::{BeneficiaryId, Entry, EntryId, OwnerVault};

/// Separators that are recognised. The first one wins when the first line has none of them.
const SEPARATORS: [u8; 3] = *b",;\t";

/// Added after the file: it comes back alone, unless a quote is still open and swallows it.
const SENTINEL: &str = "\u{1}end";

/// The content of a CSV file, as lines of values.
///
/// Empty lines are not kept. `Debug` shows no content, and memory is wiped on drop.
pub struct CsvTable {
    rows: Zeroizing<Vec<Vec<String>>>,
    /// Line of the file where each row starts, counted from 1.
    lines: Vec<usize>,
}

impl CsvTable {
    /// Reads a CSV file in UTF-8, separated by commas, semicolons or tabs.
    ///
    /// The separator is the one found most often on the first line. Line breaks inside a value are
    /// written `\n`, as everywhere in a vault.
    ///
    /// # Errors
    ///
    /// Fails when the file is above [`MAX_CSV_BYTES`](crate::MAX_CSV_BYTES), is not UTF-8, is not
    /// text, holds a quote that is never closed, or has no line with a value.
    pub fn parse(file: &[u8]) -> Result<Self> {
        if file.len() > MAX_CSV_BYTES {
            return Err(Kind::CsvTooLarge.into());
        }
        let text = std::str::from_utf8(file).map_err(|_not_utf8| Kind::CsvNotUtf8)?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.contains(['\0', '\u{1}']) {
            return Err(Kind::CsvNotText.into());
        }
        let guarded = Zeroizing::new(format!("{text}\n{SENTINEL}"));
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(separator(text))
            .has_headers(false)
            .flexible(true)
            .from_reader(guarded.as_bytes());

        let mut table = Self {
            rows: Zeroizing::new(Vec::new()),
            lines: Vec::new(),
        };
        let mut counter = LineCounter::new(guarded.as_bytes());
        for record in reader.records() {
            let record = record.map_err(|_unreadable| Kind::CsvNotText)?;
            let start = record.position().map_or(0, csv::Position::byte);
            let line = counter.line_at(usize::try_from(start).unwrap_or(usize::MAX));
            table.lines.push(line);
            let row = record.iter().map(|value| value.replace("\r\n", "\n"));
            table.rows.push(row.collect());
        }

        let last = table.rows.pop();
        let last_line = table.lines.pop().unwrap_or(1);
        if last.is_none_or(|row| row.len() != 1 || row[0] != SENTINEL) {
            return Err(Kind::CsvUnclosedQuote(last_line).into());
        }
        table.drop_empty_rows();
        if table.rows.is_empty() {
            return Err(Kind::CsvNoLine.into());
        }
        Ok(table)
    }

    /// Returns the values of a line, the first one being 0. Empty lines are not counted.
    #[must_use]
    pub fn row(&self, index: usize) -> Option<&[String]> {
        self.rows.get(index).map(Vec::as_slice)
    }

    fn drop_empty_rows(&mut self) {
        let filled: Vec<bool> = self
            .rows
            .iter()
            .map(|row| row.iter().any(|value| !value.is_empty()))
            .collect();
        let mut keep = filled.iter();
        self.rows.retain(|_| keep.next() == Some(&true));
        let mut keep = filled.iter();
        self.lines.retain(|_| keep.next() == Some(&true));
    }
}

impl Debug for CsvTable {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("CsvTable")
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

/// Counts the lines of a file while moving forward in it.
struct LineCounter<'a> {
    text: &'a [u8],
    at: usize,
    line: usize,
}

impl<'a> LineCounter<'a> {
    fn new(text: &'a [u8]) -> Self {
        Self {
            text,
            at: 0,
            line: 1,
        }
    }

    /// Returns the line of the first value at or after `byte`.
    fn line_at(&mut self, byte: usize) -> usize {
        let mut start = byte.min(self.text.len());
        // The reader gives the position before the line ends that it skips.
        while matches!(self.text.get(start), Some(b'\r' | b'\n')) {
            start += 1;
        }
        let passed = &self.text[self.at..start.max(self.at)];
        self.line += passed.iter().filter(|&&c| c == b'\n').count();
        self.at = start.max(self.at);
        self.line
    }
}

/// Returns the separator found most often on the first line, outside quotes.
fn separator(text: &str) -> u8 {
    let mut counts = [0_usize; SEPARATORS.len()];
    let mut quoted = false;
    for byte in text.trim_start_matches(['\r', '\n']).bytes() {
        match byte {
            b'"' => quoted = !quoted,
            b'\n' | b'\r' if !quoted => break,
            _ if !quoted => {
                if let Some(at) = SEPARATORS.iter().position(|&s| s == byte) {
                    counts[at] += 1;
                }
            }
            _ => {}
        }
    }
    let mut best = 0;
    for at in 1..SEPARATORS.len() {
        if counts[at] > counts[best] {
            best = at;
        }
    }
    SEPARATORS[best]
}

/// Which column of the file goes to which field. Columns are counted from 0.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Columns {
    /// The first line already holds an entry, instead of the names of the columns.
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
    /// Other columns to copy into the notes, as `name: value`.
    pub extra: Vec<usize>,
}

impl Columns {
    /// Guesses the fields from the names of the columns, ignoring case and spaces around them.
    ///
    /// The names are those of the exports of Chrome, Edge, Firefox and Bitwarden. A field whose
    /// column is not recognised stays `None`, for the owner to choose.
    #[must_use]
    pub fn guess(table: &CsvTable) -> Self {
        let names: Vec<String> = table
            .row(0)
            .unwrap_or_default()
            .iter()
            .map(|name| name.trim().to_lowercase())
            .collect();
        let find = |known: &[&str]| names.iter().position(|n| known.contains(&n.as_str()));
        Self {
            no_names_line: false,
            title: find(&["title", "name"]),
            url: find(&["url", "login_uri", "web address", "website"]),
            login: find(&["username", "login_username", "login", "user name"]),
            password: find(&["password", "login_password"]),
            notes: find(&["notes", "note"]),
            procedure: find(&["procedure"]),
            extra: Vec::new(),
        }
    }

    fn uses(&self, column: usize) -> bool {
        let fields = [
            self.title,
            self.url,
            self.login,
            self.password,
            self.notes,
            self.procedure,
        ];
        fields.contains(&Some(column)) || self.extra.contains(&column)
    }
}

/// A field of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Title.
    Title,
    /// Web address.
    Url,
    /// Login.
    Login,
    /// Password.
    Password,
    /// Procedure.
    Procedure,
    /// Notes.
    Notes,
}

/// Why a line of the file cannot be imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The line holds more values than the first line has columns.
    TooManyValues {
        /// Values of the line, without the empty ones at its end.
        values: usize,
        /// Columns of the first line.
        columns: usize,
    },
    /// A field is longer than its limit. A text is never cut.
    TooLong {
        /// The first field found above its limit.
        field: Field,
        /// Its length in characters.
        length: usize,
        /// The limit.
        max: usize,
    },
    /// Neither a title nor a web address.
    NoTitle,
}

/// A line that the import leaves out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftOut {
    /// Line of the file, counted from 1.
    pub line: usize,
    /// Why it cannot be imported.
    pub reason: Reason,
}

/// An entry that the import would add.
#[derive(Clone)]
pub struct NewEntry {
    entry: Entry,
    check: bool,
}

impl NewEntry {
    /// Returns the content of the entry.
    #[must_use]
    pub fn entry(&self) -> &Entry {
        &self.entry
    }

    /// Tells whether another entry has the same web address and login.
    ///
    /// The owner should look at both: it may be an old password next to a new one.
    #[must_use]
    pub fn has_twin(&self) -> bool {
        self.check
    }
}

impl Debug for NewEntry {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewEntry")
            .field("check", &self.check)
            .finish_non_exhaustive()
    }
}

/// What an import would do, for the preview. Nothing is changed yet.
pub struct ImportPlan {
    lines_read: usize,
    added: Vec<NewEntry>,
    already: usize,
    /// Entries of the vault that hold a line of the file.
    present: BTreeSet<EntryId>,
    left_out: Vec<LeftOut>,
    columns_left_out: Vec<usize>,
    free: usize,
}

impl ImportPlan {
    /// Returns how many lines with a value were read, the names of the columns aside.
    #[must_use]
    pub fn lines_read(&self) -> usize {
        self.lines_read
    }

    /// Returns the entries that would be added, in the order of the file.
    #[must_use]
    pub fn added(&self) -> &[NewEntry] {
        &self.added
    }

    /// Returns how many lines bring nothing: an entry, or an earlier line, holds all of it.
    #[must_use]
    pub fn already(&self) -> usize {
        self.already
    }

    /// Returns the lines that cannot be imported.
    #[must_use]
    pub fn left_out(&self) -> &[LeftOut] {
        &self.left_out
    }

    /// Returns the columns of the file that go nowhere.
    #[must_use]
    pub fn columns_left_out(&self) -> &[usize] {
        &self.columns_left_out
    }

    /// Returns how many entries the vault can still take.
    #[must_use]
    pub fn free(&self) -> usize {
        self.free
    }

    /// Tells whether the entries to add exceed the free places. Then nothing can be imported.
    #[must_use]
    pub fn is_over_limit(&self) -> bool {
        self.added.len() > self.free
    }
}

impl Debug for ImportPlan {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImportPlan")
            .field("lines_read", &self.lines_read)
            .field("added", &self.added.len())
            .field("already", &self.already)
            .field("left_out", &self.left_out.len())
            .finish_non_exhaustive()
    }
}

/// One line turned into an entry.
struct Line {
    entry: Entry,
    /// The title was made from the web address: it says nothing about what is already there.
    made_up_title: bool,
}

impl Line {
    /// Tells whether `entry` already holds everything this line brings, letter for letter.
    fn is_held_by(&self, entry: &Entry) -> bool {
        let brings = &self.entry;
        let held = |new: &str, old: &str| new.is_empty() || new == old;
        (self.made_up_title || held(&brings.title, &entry.title))
            && held(&brings.url, &entry.url)
            && held(&brings.login, &entry.login)
            && held(&brings.password, &entry.password)
            && held(&brings.procedure, &entry.procedure)
            && held(&brings.notes, &entry.notes)
    }
}

/// The entries of the vault and those already planned, found by web address or title.
#[derive(Default)]
struct Known<'a> {
    /// Without an identifier for an entry that is only planned.
    all: Vec<(Option<&'a EntryId>, Entry)>,
    by_url: BTreeMap<String, Vec<usize>>,
    by_title: BTreeMap<String, Vec<usize>>,
}

impl<'a> Known<'a> {
    fn add(&mut self, id: Option<&'a EntryId>, entry: &Entry) {
        let at = self.all.len();
        self.by_url.entry(entry.url.clone()).or_default().push(at);
        self.by_title
            .entry(entry.title.clone())
            .or_default()
            .push(at);
        self.all.push((id, entry.clone()));
    }

    /// Returns the entry that holds the line, the one that is exactly the same when there is one.
    fn holder(&self, line: &Line) -> Option<Option<&'a EntryId>> {
        // A line without an address always has a title of its own.
        let found = if line.entry.url.is_empty() {
            self.by_title.get(&line.entry.title)
        } else {
            self.by_url.get(&line.entry.url)
        }?;
        let candidates = || found.iter().map(|&at| &self.all[at]);
        let exact = candidates().find(|(_, entry)| *entry == line.entry);
        let held = || candidates().find(|(_, entry)| line.is_held_by(entry));
        exact.or_else(held).map(|(id, _)| *id)
    }

    /// Tells whether two entries or more have the web address and the login of `entry`.
    fn is_shared(&self, entry: &Entry) -> bool {
        let same_url = self
            .by_url
            .get(&entry.url)
            .filter(|_| !entry.url.is_empty());
        same_url.is_some_and(|found| {
            let mut same = found
                .iter()
                .filter(|&&at| self.all[at].1.login == entry.login);
            same.nth(1).is_some()
        })
    }
}

impl OwnerVault {
    /// Says what an import of `table` would do, without changing anything.
    ///
    /// A line is skipped only when everything it brings is already in an entry, or in an earlier
    /// line, letter for letter. Its empty values do not count, nor does a title made from the
    /// address.
    #[must_use]
    pub fn plan_import(&self, table: &CsvTable, columns: &Columns) -> ImportPlan {
        let first = usize::from(!columns.no_names_line);
        let names = table.row(0).unwrap_or_default();
        let width = names.len();
        let mut known = Known::default();
        for (id, entry) in self.entries() {
            known.add(Some(id), entry);
        }

        let mut plan = ImportPlan {
            lines_read: table.rows.len().saturating_sub(first),
            added: Vec::new(),
            already: 0,
            present: BTreeSet::new(),
            left_out: Vec::new(),
            columns_left_out: (0..width).filter(|&c| !columns.uses(c)).collect(),
            free: MAX_ENTRIES.saturating_sub(self.entries().len()),
        };
        for (row, &number) in table.rows.iter().zip(&table.lines).skip(first) {
            let line = match read_line(row, names, columns) {
                Ok(line) => line,
                Err(reason) => {
                    let line = number;
                    plan.left_out.push(LeftOut { line, reason });
                    continue;
                }
            };
            if let Some(id) = known.holder(&line) {
                plan.already += 1;
                plan.present.extend(id.cloned());
                continue;
            }
            known.add(None, &line.entry);
            plan.added.push(NewEntry {
                entry: line.entry,
                check: false,
            });
        }

        // Once every line is known, so that both lines of a pair are named.
        for new in &mut plan.added {
            new.check = known.is_shared(&new.entry);
        }
        plan
    }

    /// Adds the entries of `plan`, and lets the people of `visible_to` see the whole file.
    ///
    /// They see the new entries and those that already held a line. Nobody loses anything.
    ///
    /// # Errors
    ///
    /// Fails, without changing anything, when the entries do not all fit in the vault, or a person
    /// or an entry of the plan does not exist.
    pub fn import(&mut self, plan: ImportPlan, visible_to: &[BeneficiaryId]) -> Result<()> {
        if plan.added.len() > MAX_ENTRIES.saturating_sub(self.entries().len()) {
            return Err(Kind::TooManyEntries.into());
        }
        let people = self.beneficiaries();
        if !visible_to
            .iter()
            .all(|id| people.iter().any(|p| p.id() == id))
        {
            return Err(Kind::UnknownBeneficiary.into());
        }
        let ids: BTreeSet<&EntryId> = self.entries().map(|(id, _)| id).collect();
        if !plan.present.iter().all(|id| ids.contains(id)) {
            return Err(Kind::UnknownEntry.into());
        }

        let mut given: Vec<EntryId> = plan.present.into_iter().collect();
        for new in plan.added {
            given.push(self.add_entry(new.entry)?);
        }
        for person in visible_to {
            for entry in &given {
                self.set_visible(entry, person, true)?;
            }
        }
        Ok(())
    }
}

/// Turns a line into an entry, or says why it cannot be one.
fn read_line(
    row: &[String],
    names: &[String],
    columns: &Columns,
) -> std::result::Result<Line, Reason> {
    let values = row.len() - row.iter().rev().take_while(|v| v.is_empty()).count();
    if values > names.len() {
        return Err(Reason::TooManyValues {
            values,
            columns: names.len(),
        });
    }
    let value = |column: Option<usize>| {
        let value = column.and_then(|c| row.get(c));
        value.cloned().unwrap_or_default()
    };
    let mut entry = Entry::new(value(columns.title));
    entry.url = value(columns.url);
    entry.login = value(columns.login);
    entry.password = value(columns.password);
    entry.procedure = value(columns.procedure);
    entry.notes = value(columns.notes);
    for &column in &columns.extra {
        let extra = Zeroizing::new(value(Some(column)));
        if extra.is_empty() {
            continue;
        }
        let name = if columns.no_names_line {
            format!("column {}", column + 1)
        } else {
            names.get(column).cloned().unwrap_or_default()
        };
        if !entry.notes.is_empty() {
            entry.notes.push('\n');
        }
        entry.notes.push_str(&format!("{name}: {}", extra.as_str()));
    }

    let made_up_title = entry.title.trim().is_empty();
    if made_up_title {
        if entry.url.trim().is_empty() {
            return Err(Reason::NoTitle);
        }
        entry.title = site_name(&entry.url).to_owned();
    }
    check_lengths(&entry)?;
    Ok(Line {
        entry,
        made_up_title,
    })
}

/// Returns the name of the site of a web address, or the whole address when it has none.
fn site_name(url: &str) -> &str {
    let after_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    // Android exports `android://<signature>@<application>/`.
    let host = authority.rsplit('@').next().unwrap_or_default().trim();
    if host.is_empty() { url.trim() } else { host }
}

fn check_lengths(entry: &Entry) -> std::result::Result<(), Reason> {
    let fields = [
        (Field::Title, &entry.title, MAX_TITLE_CHARS),
        (Field::Url, &entry.url, MAX_URL_CHARS),
        (Field::Login, &entry.login, MAX_LOGIN_CHARS),
        (Field::Password, &entry.password, MAX_PASSWORD_CHARS),
        (Field::Procedure, &entry.procedure, MAX_PROCEDURE_CHARS),
        (Field::Notes, &entry.notes, MAX_NOTES_CHARS),
    ];
    for (field, text, max) in fields {
        let length = text.chars().count();
        if length > max {
            return Err(Reason::TooLong { field, length, max });
        }
    }
    Ok(())
}
