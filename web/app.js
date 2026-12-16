// The page: shows the screens and asks the engine for everything that touches the vault.
// Every visible text comes from the strings file, through text() or a data-text attribute.
"use strict";

// Copy of the page as it was opened, to write the next file. Must stay the first statement: any
// change made to the page before this line would end up in every saved file.
const PRISTINE_PAGE = document.documentElement.cloneNode(true);

const $ = (id) => document.getElementById(id);

// ---------- texts ----------

const STRINGS = JSON.parse($("kinlight-strings").textContent);

/** Returns the text of a key, with its {placeholders} filled. */
function text(key, values = {}) {
  return STRINGS[key].replace(/\{(\w+)\}/g, (_, name) => values[name]);
}

for (const node of document.querySelectorAll("[data-text]")) node.textContent = text(node.dataset.text);

/** Text shown for each error code of the engine. Any other failure is unexpected. */
const UNLOCK_ERRORS = {
  wrong_passphrase: "unlock.wrong_passphrase",
  invalid_vault: "unlock.invalid_vault",
  unsupported_format: "unlock.unsupported_format",
};

// ---------- engine ----------

/** Starts the engine in a worker, or in the page when the browser refuses workers. */
async function loadEngine() {
  const code = $("kinlight-engine").textContent;
  const wasm = Uint8Array.from(atob($("kinlight-wasm").textContent), (c) => c.charCodeAt(0));
  try {
    return await startWorker(code, wasm);
  } catch {
    const script = document.createElement("script");
    script.textContent = code;
    document.head.append(script);
    const engine = startEngine(wasm);
    return async (operation, argument) => {
      // Lets the browser draw the waiting message before the page freezes.
      await new Promise((resolve) => setTimeout(resolve, 50));
      return engine[operation](argument);
    };
  }
}

function startWorker(code, wasm) {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
    const worker = new Worker(url);
    const pending = new Map();
    let lastId = 0;
    const call = (operation, argument) => new Promise((done, fail) => {
      pending.set(++lastId, { done, fail });
      worker.postMessage({ id: lastId, operation, argument });
    });
    worker.onerror = () => {
      reject(new Error("worker"));
      for (const { fail } of pending.values()) fail(new Error("worker"));
      pending.clear();
    };
    worker.onmessage = ({ data }) => {
      if (data.ready) return resolve(call);
      if (data.id === undefined) return reject(new Error(data.error));
      const { done, fail } = pending.get(data.id);
      pending.delete(data.id);
      if (data.error === undefined) done(data.result);
      else fail(Object.assign(new Error(data.error), { ficheIds: data.ficheIds }));
    };
    worker.postMessage({ wasm });
  });
}

const engine = loadEngine();
engine.catch(() => {}); // Reported when the person sends a form.

/** Sends a request to the engine. The controls of `area` are disabled meanwhile, to send it only once. */
async function askEngine(area, operation, argument) {
  const controls = [...area.querySelectorAll("button, input, textarea")];
  for (const control of controls) control.disabled = true;
  try {
    const call = await engine;
    return await call(operation, argument);
  } finally {
    for (const control of controls) control.disabled = false;
  }
}

// ---------- forms ----------

function setStatus(id, message, isError = false) {
  $(id).textContent = message;
  $(id).classList.toggle("error", isError);
  $(id).classList.toggle("muted", !isError);
}

/** Shows or hides what is typed in a passphrase field, which has a "show-" checkbox. */
function setPassphraseVisible(id, visible) {
  $(`show-${id}`).checked = visible;
  $(id).type = visible ? "text" : "password";
}

function resetPassphrase(id) {
  $(id).value = "";
  setPassphraseVisible(id, false);
}

// ---------- vault file ----------

/**
 * The encrypted vault that the lock screen opens: the one of this file, then the last one saved from
 * this page. Without this, "Save, Lock, Open" in the same page would show the old content, and the
 * next save would write it again as the newest file: the changes would be lost. A reloaded page
 * starts again from its own file, which never changes.
 */
// A missing or empty block is a damaged vault, never an invitation to create one.
let vaultJson = $("kinlight-vault")?.textContent ?? "";

/** Only the build writes null, in a page where no vault was created yet. */
const HAS_NO_VAULT = vaultJson.trim() === "null";

/** Returns the current UTC time, written as a vault version, YYYYMMDD_HHMMSS. */
function currentTime() {
  return new Date().toISOString().slice(0, 19).replace(/[-:]/g, "").replace("T", "_");
}

/**
 * Returns the name of a vault file, such as kinlight_vault_Pierre_DURAND_20261216_112543.html.
 * `owner` is the full name given by the engine. Git ignores kinlight_vault_*, to keep real vaults
 * out of the public repository: change both together.
 */
function vaultFileName(owner, version) {
  // Accents, spaces and signs do not survive every mail program, USB stick or operating system.
  const plain = owner.normalize("NFD").replace(/[\u0300-\u036f]/g, "").normalize("NFC");
  const safe = plain.replace(/[^\p{L}\p{M}\p{N}-]+/gu, "_");
  // File systems refuse names above 255 bytes, and a letter takes up to 4.
  const short = [...safe].slice(0, 50).join("").replace(/^_+|_+$/g, "");
  return ["kinlight_vault", short, version].filter(Boolean).join("_") + ".html";
}

/** Returns the file name of this page, or "" when the browser hides it, as some phones do. */
function pageFileName() {
  try {
    const name = decodeURIComponent(location.pathname).split("/").pop();
    return /\.html?$/i.test(name) ? name : "";
  } catch {
    return "";
  }
}

/** Builds the file of a vault: this page, with another vault inside. */
function vaultFile(json, owner, version) {
  const page = PRISTINE_PAGE.cloneNode(true);
  // The engine never writes "<" in this block, so it cannot close its element.
  page.querySelector("#kinlight-vault").textContent = `\n${json}\n`;
  return { name: vaultFileName(owner, version), html: `<!DOCTYPE html>\n${page.outerHTML}\n` };
}

function download({ name, html }) {
  const url = URL.createObjectURL(new Blob([html], { type: "text/html" }));
  const link = el("a", { href: url, download: name });
  document.body.append(link);
  link.click();
  link.remove();
  // The browser may still be reading the file just after the click.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

// ---------- create screen ----------

/** The passphrase drawn for the owner. Drawn once, forgotten when the vault is created. */
let drawnPassphrase = "";
let createdFile;

function showStep(id) {
  for (const step of ["name-step", "passphrase-step", "check-step", "done-step"]) $(step).hidden = step !== id;
  // Outside of its own step, the passphrase is not in the page.
  $("drawn-passphrase").textContent = id === "passphrase-step" ? drawnPassphrase : "";
  resetPassphrase("copy");
  setStatus("name-status", "");
  setStatus("check-status", "");
  $("create-screen").hidden = false;
  $(id).querySelector("h2, input").focus();
  window.scrollTo(0, 0);
}

const ownerName = () => ({ firstName: $("first-name").value.trim(), lastName: $("last-name").value.trim() });

async function submitName(event) {
  event.preventDefault();
  const { firstName, lastName } = ownerName();
  if (!firstName || !lastName) {
    setStatus("name-status", text("create.missing_name"), true);
    $(firstName ? "last-name" : "first-name").focus();
    return;
  }
  try {
    if (!drawnPassphrase) {
      setStatus("name-status", text("create.draw_wait"));
      drawnPassphrase = await askEngine($("name-step"), "drawPassphrase");
    }
  } catch {
    setStatus("name-status", text("create.unexpected"), true);
    return;
  }
  $("owner-name").textContent = text("create.owner", { name: `${firstName} ${lastName}` });
  showStep("passphrase-step");
}

async function submitCopy(event) {
  event.preventDefault();
  // As when opening a vault: only the case of A to Z is forgiven, never a space.
  const typed = $("copy").value.replace(/[a-z]/g, (letter) => letter.toUpperCase());
  if (typed !== drawnPassphrase) {
    setStatus("check-status", text("create.mismatch"), true);
    $("copy").select();
    return;
  }
  setStatus("check-status", text("create.wait"));
  try {
    const version = currentTime();
    const argument = { ...ownerName(), passphrase: typed, version };
    const { json, owner } = await askEngine($("check-step"), "createVault", argument);
    createdFile = vaultFile(json, owner, version);
  } catch {
    setStatus("check-status", text("create.unexpected"), true);
    return;
  }
  drawnPassphrase = "";
  const creator = pageFileName();
  $("file-name").textContent = createdFile.name;
  $("keep-file").textContent = text("create.done_keep", { vault: createdFile.name });
  $("delete-file").textContent = creator ? text("create.done_delete", { creator }) : text("create.done_delete_unnamed");
  showStep("done-step");
  download(createdFile);
}

// ---------- lock screen ----------

function showLockScreen() {
  for (const id of ["vault-screen", "entry-screen"]) $(id).hidden = true;
  $("vault-screen").replaceChildren();
  clearEntryForm();
  resetPassphrase("passphrase");
  $("file-version").textContent = versionText();
  setStatus("unlock-status", "");
  $("lock-screen").hidden = false;
  $("passphrase").focus();
}

async function unlock(event) {
  event.preventDefault();
  setStatus("unlock-status", text("unlock.wait"));
  const argument = { json: vaultJson, passphrase: $("passphrase").value };
  let view;
  try {
    view = await askEngine($("unlock-form"), "unlock", argument);
  } catch ({ message }) {
    const known = Object.hasOwn(UNLOCK_ERRORS, message);
    setStatus("unlock-status", text(known ? UNLOCK_ERRORS[message] : "unlock.unexpected"), true);
    $("passphrase").select();
    return;
  }
  $("passphrase").value = "";
  $("lock-screen").hidden = true;
  session = { view, changed: false, saveStatus: el("div", { className: "save-status", tabIndex: -1 }) };
  session.saveStatus.setAttribute("role", "status");
  showVault();
  $("vault-screen").querySelector("h1").focus();
}

/** Asks first when changes would be lost. */
function askToLock(button) {
  if (!hasUnsavedWork()) return lock();
  askBefore(button, {
    question: text("vault.lock_unsaved"), confirm: text("vault.lock_anyway"), keep: text("vault.keep_editing"), action: lock,
  });
}

async function lock() {
  session = undefined;
  showLockScreen();
  try {
    await (await engine)("lock");
  } catch {
    // The engine stopped: its memory is already gone.
  }
}

// ---------- vault screen ----------

/**
 * What is open: `view` as given by the engine, `changed` when the vault differs from the last file,
 * `saveStatus` the element that tells how the last save went. Undefined when the vault is locked.
 */
let session;

/** Creates an element. Children are nodes or plain text, never HTML. */
function el(tag, properties, ...children) {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

function button(label, onClick, className = "secondary") {
  const node = el("button", { type: "button", className }, label);
  node.addEventListener("click", () => onClick(node));
  return node;
}

/** Replaces a button by a question, in the page. The safe answer brings the button back. */
function askBefore(asked, { question, confirm, keep, action }) {
  const back = button(keep, () => {
    panel.replaceWith(asked);
    asked.focus();
  });
  const panel = el("div", { className: "question" },
    el("p", { className: "warning" }, question),
    el("div", { className: "actions" }, back, button(confirm, action, "danger")));
  panel.setAttribute("role", "group");
  asked.replaceWith(panel);
  back.focus();
}

/** Draws the opened vault again. Entries that were open stay open. */
function showVault() {
  const { view } = session;
  const open = new Set([...$("vault-screen").querySelectorAll("details[open]")].map((card) => card.dataset.id));
  const title = el("h1", { tabIndex: -1 }, text("vault.opened_as", { name: view.name }));
  const parts = [el("div", { className: "card top" }, title, button(text("vault.lock"), askToLock))];
  if (view.damagedCount > 0) parts.push(damagedCard(view));
  if (view.isOwner) parts.push(saveBar(), session.saveStatus);
  if (view.fiches.length > 0) parts.push(el("h2", {}, text("entry.list")));
  if (view.isOwner) parts.push(el("p", {}, button(text("entry.add"), () => editEntry())));
  if (view.fiches.length === 0 && view.damagedCount === 0) {
    parts.push(el("p", { className: "card" }, view.isOwner ? text("vault.empty_owner") : text("vault.empty")));
  }
  for (const fiche of view.fiches) {
    const card = ficheCard(fiche);
    card.open = open.has(fiche.id);
    parts.push(card);
  }
  parts.push(el("p", { id: "open-version", className: "muted" }, versionText()));
  $("vault-screen").replaceChildren(...parts);
  $("vault-screen").hidden = false;
}

const cardOf = (id) => [...$("vault-screen").querySelectorAll("details")].find((card) => card.dataset.id === id);

/** Opens the card of an entry and puts the focus on it. */
function showEntry(id) {
  const card = cardOf(id);
  card.open = true;
  card.querySelector("summary").focus();
  card.scrollIntoView({ block: "center" });
}

function damagedCard(view) {
  const card = el("div", { id: "damaged", className: "card", tabIndex: -1 },
    el("p", { className: "error" }, text("vault.damaged", { count: view.damagedCount })));
  if (!view.isOwner) {
    card.setAttribute("role", "alert");
    return card;
  }
  const accept = async () => {
    try {
      await askEngine($("vault-screen"), "acceptLoss");
    } catch {
      showSaveStatus(true, text("vault.unexpected"));
      return;
    }
    view.damagedCount = 0;
    const notice = el("p", { id: "loss-accepted", className: "card warning", tabIndex: -1 }, text("vault.loss_accepted"));
    card.replaceWith(notice);
    showSaveStatus(false);
    markChanged();
    notice.focus();
  };
  card.append(el("p", {}, text("vault.damaged_owner")), button(text("vault.accept_loss"), accept, "danger"));
  return card;
}

// ---------- save ----------

function saveBar() {
  const banner = el("p", { id: "unsaved", className: "warning", hidden: !session.changed }, text("vault.unsaved"));
  banner.setAttribute("role", "status");
  const bar = el("div", { id: "save-bar", className: "card top" }, banner, button(text("vault.save"), saveVault, ""));
  bar.classList.toggle("sticky", session.changed);
  return bar;
}

/** Tells that the vault differs, or not, from the last file. */
function markChanged(changed = true) {
  // "Use this file from now on" is no longer true once something changed again.
  if (changed && !session.changed && !session.saveStatus.classList.contains("error")) showSaveStatus(false);
  session.changed = changed;
  // The save bar is not there while the form of an entry is open.
  if ($("save-bar")) {
    $("unsaved").hidden = !changed;
    $("save-bar").classList.toggle("sticky", changed);
  }
}

/** Tells how a save went, in paragraphs or other nodes. Without any, the message disappears. */
function showSaveStatus(isError, ...parts) {
  const { saveStatus } = session;
  saveStatus.className = parts.length ? "card save-status" : "save-status";
  saveStatus.classList.toggle("error", isError);
  saveStatus.replaceChildren(...parts.map((part) => (part instanceof Node ? part : el("p", {}, part))));
  if (!parts.length) return;
  saveStatus.focus();
  saveStatus.scrollIntoView({ block: "center" });
}

/** Writes the opened vault in a new file. The vault stays open. */
async function saveVault() {
  let saved;
  try {
    saved = await askEngine($("vault-screen"), "save", currentTime());
  } catch (error) {
    showRefusal(error);
    return;
  }
  const file = vaultFile(saved.json, saved.owner, saved.version);
  vaultJson = saved.json;
  $("open-version").textContent = versionText();
  $("loss-accepted")?.remove(); // It spoke about this save.
  markChanged(false);
  const opened = pageFileName();
  const parts = [
    text("vault.saved"),
    el("p", { className: "value secret" }, file.name),
    opened ? text("vault.saved_replaces", { opened }) : text("vault.saved_replaces_unnamed"),
  ];
  if (saved.clockBehind) parts.push(el("p", { className: "warning" }, text("vault.clock_behind")));
  showSaveStatus(false, ...parts);
  download(file);
}

/** Explains why the engine refused to save, and what to do. */
function showRefusal({ message, ficheIds }) {
  if (message === "damaged_fiches") {
    showSaveStatus(true, text("vault.save_damaged"));
    $("damaged").scrollIntoView({ block: "center" });
  } else if (message === "orphan_fiches") {
    const titles = session.view.fiches.filter(({ id }) => ficheIds.includes(id)).map(({ title }) => el("li", {}, title));
    for (const id of ficheIds) cardOf(id).open = true;
    showSaveStatus(true, text("vault.save_orphans"), el("ul", {}, ...titles), text("vault.save_orphans_fix"));
  } else {
    showSaveStatus(true, text("vault.unexpected"));
  }
}

function hasUnsavedWork() {
  return Boolean(session) && (session.changed || entryFormChanged());
}

// ---------- entries ----------

function ficheCard(fiche) {
  const card = el("details", { className: "card" }, el("summary", {}, fiche.title));
  card.dataset.id = fiche.id;
  const add = (key, value, content) => {
    if (value.trim()) card.append(el("h3", {}, text(key)), content(value));
  };
  const plain = (value) => el("p", { className: "value" }, value);
  add("entry.url", fiche.url, plain);
  add("entry.login", fiche.login, plain);
  add("entry.password", fiche.password, passwordField);
  add("entry.procedure", fiche.procedure, stepList);
  add("entry.notes", fiche.notes, plain);
  if (!session.view.isOwner) return card;

  card.append(...visibleTo(fiche.visibleTo, (person, box) => changeVisibility(fiche, person, box)));
  const remove = button(text("entry.delete"), (asked) => askBefore(asked, {
    question: text("entry.delete_question", { title: fiche.title }),
    confirm: text("entry.delete"), keep: text("entry.keep"), action: () => deleteEntry(fiche),
  }));
  card.append(el("div", { className: "actions" }, button(text("entry.edit"), () => editEntry(fiche)), remove));
  return card;
}

/** Returns one checkbox per beneficiary, or nothing when the vault has none. */
function visibleTo(ids, onChange = () => {}) {
  const { beneficiaries } = session.view;
  if (beneficiaries.length === 0) return [];
  const boxes = beneficiaries.map((person) => {
    const box = el("input", { type: "checkbox", value: person.id, checked: ids.includes(person.id) });
    box.addEventListener("change", () => onChange(person.id, box));
    return el("label", { className: "check" }, box, " ", el("span", {}, person.name));
  });
  return [el("fieldset", {}, el("legend", {}, text("entry.visible_to")), ...boxes)];
}

async function changeVisibility(fiche, beneficiary, box) {
  const visible = box.checked;
  markChanged();
  try {
    // Nothing is disabled here, to keep the focus on the box. The engine answers in order, so a
    // save asked just after includes this change.
    await (await engine)("setVisible", { fiche: fiche.id, beneficiary, visible });
    fiche.visibleTo = fiche.visibleTo.filter((id) => id !== beneficiary).concat(visible ? beneficiary : []);
  } catch {
    box.checked = !visible;
    if (session) showSaveStatus(true, text("vault.unexpected"));
  }
}

async function deleteEntry({ id }) {
  try {
    session.view = await askEngine($("vault-screen"), "removeFiche", id);
  } catch {
    showSaveStatus(true, text("vault.unexpected"));
    return;
  }
  markChanged();
  showVault();
  $("vault-screen").querySelector("h1").focus();
}

// ---------- entry form ----------

const ENTRY_FIELDS = ["title", "url", "login", "password", "procedure", "notes"];

/** Identifier of the entry in the form, undefined for a new one. */
let editedId;
/** Content of the form when it was opened, to know whether something was typed. */
let untouchedForm;

function readEntryForm() {
  const content = Object.fromEntries(ENTRY_FIELDS.map((field) => [field, $(`entry-${field}`).value]));
  const boxes = [...$("entry-visible").querySelectorAll("input:checked")];
  return { content, visibleTo: boxes.map((box) => box.value) };
}

const entryFormChanged = () => !$("entry-screen").hidden && JSON.stringify(readEntryForm()) !== untouchedForm;

/** Leaves no decrypted content in the hidden form. */
function clearEntryForm() {
  editedId = undefined;
  untouchedForm = undefined;
  for (const field of ENTRY_FIELDS) $(`entry-${field}`).value = "";
  $("entry-visible").replaceChildren();
  $("entry-top").replaceChildren();
  setStatus("entry-status", "");
}

/** Shows the form of an entry, or an empty form. The vault screen is hidden, with its Save button. */
function editEntry(fiche) {
  clearEntryForm();
  editedId = fiche?.id;
  for (const field of ENTRY_FIELDS) $(`entry-${field}`).value = fiche?.[field] ?? "";
  $("entry-visible").replaceChildren(...visibleTo(fiche?.visibleTo ?? []));
  const title = el("h1", { tabIndex: -1 }, fiche ? text("entry.edit_title") : text("entry.add_title"));
  $("entry-top").replaceChildren(title, button(text("vault.lock"), askToLock));
  $("entry-apply").textContent = fiche ? text("entry.apply") : text("entry.add_this");
  untouchedForm = JSON.stringify(readEntryForm());
  $("vault-screen").hidden = true;
  $("entry-screen").hidden = false;
  window.scrollTo(0, 0);
  if (fiche) title.focus();
  else $("entry-title").focus();
}

/** Goes back to the vault, on the entry that was edited when there is one. */
function closeEntryForm(id = editedId) {
  $("entry-screen").hidden = true;
  clearEntryForm();
  showVault();
  if (id) showEntry(id);
  else $("vault-screen").querySelector("h1").focus();
}

async function submitEntry(event) {
  event.preventDefault();
  if (!entryFormChanged() && editedId) return closeEntryForm();
  let result;
  try {
    result = await askEngine($("entry-screen"), "putFiche", { id: editedId, ...readEntryForm() });
  } catch ({ message }) {
    const untitled = message === "missing_title";
    setStatus("entry-status", untitled ? text("entry.missing_title") : text("vault.unexpected"), true);
    if (untitled) $("entry-title").focus();
    return;
  }
  session.view = result.view;
  markChanged();
  closeEntryForm(result.id);
}

function passwordField(password) {
  const MASK = "•".repeat(8); // Always the same length, to say nothing about the password.
  const value = el("span", { className: "value secret" }, MASK);
  const button = el("button", { type: "button", className: "secondary" }, text("entry.show_password"));
  let shown = false;
  button.addEventListener("click", () => {
    shown = !shown;
    value.textContent = shown ? password : MASK;
    button.textContent = shown ? text("entry.hide_password") : text("entry.show_password");
  });
  return el("div", { className: "password" }, value, button);
}

function stepList(procedure) {
  const steps = procedure.split("\n").filter((step) => step.trim());
  return el("ol", {}, ...steps.map((step) => el("li", {}, step)));
}

/** The version is readable without a passphrase. A damaged vault may have none. */
function versionText() {
  try {
    const { version } = JSON.parse(vaultJson);
    return /^\d{8}_\d{6}$/.test(version) ? text("vault.version", { version }) : "";
  } catch {
    return "";
  }
}

// ---------- start ----------

for (const id of ["passphrase", "copy"]) {
  $(`show-${id}`).addEventListener("change", (event) => setPassphraseVisible(id, event.target.checked));
}
$("name-step").addEventListener("submit", submitName);
$("change-name").addEventListener("click", () => showStep("name-step"));
$("written").addEventListener("click", () => showStep("check-step"));
$("show-again").addEventListener("click", () => showStep("passphrase-step"));
$("check-step").addEventListener("submit", submitCopy);
$("save-again").addEventListener("click", () => download(createdFile));
$("unlock-form").addEventListener("submit", unlock);
$("entry-form").addEventListener("submit", submitEntry);
$("entry-cancel").addEventListener("click", () => closeEntryForm());
// The browser shows its own message before it closes or reloads the page.
window.addEventListener("beforeunload", (event) => {
  if (hasUnsavedWork()) event.preventDefault();
});
if (HAS_NO_VAULT) showStep("name-step");
else showLockScreen();
