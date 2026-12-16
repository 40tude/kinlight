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
      else fail(new Error(data.error));
    };
    worker.postMessage({ wasm });
  });
}

const engine = loadEngine();
engine.catch(() => {}); // Reported when the person sends a form.

/** Sends a request to the engine. The form is disabled meanwhile, to send it only once. */
async function askEngine(form, operation, argument) {
  const controls = [...form.elements];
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

// A missing or empty block is a damaged vault, never an invitation to create one.
const VAULT_JSON = $("kinlight-vault")?.textContent ?? "";

/** Only the build writes null, in a page where no vault was created yet. */
const HAS_NO_VAULT = VAULT_JSON.trim() === "null";

/** Returns the current UTC time as a vault version, YYYYMMDD_HHMMSS. */
function newVersion() {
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
    const version = newVersion();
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
  $("vault-screen").hidden = true;
  $("vault-screen").replaceChildren();
  resetPassphrase("passphrase");
  setStatus("unlock-status", "");
  $("lock-screen").hidden = false;
  $("passphrase").focus();
}

async function unlock(event) {
  event.preventDefault();
  setStatus("unlock-status", text("unlock.wait"));
  const argument = { json: VAULT_JSON, passphrase: $("passphrase").value };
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
  showVault(view);
}

// ---------- vault screen ----------

/** Creates an element. Children are nodes or plain text, never HTML. */
function el(tag, properties, ...children) {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

function showVault(view) {
  const lock = el("button", { type: "button", className: "secondary" }, text("vault.lock"));
  lock.addEventListener("click", showLockScreen);
  const title = el("h1", { tabIndex: -1 }, text("vault.opened_as", { name: view.name }));
  const parts = [el("div", { className: "card top" }, title, lock)];
  if (view.damagedCount > 0) {
    const message = text("vault.damaged", { count: view.damagedCount });
    parts.push(el("p", { className: "card error", role: "alert" }, message));
  }
  if (view.fiches.length > 0) {
    parts.push(el("h2", {}, text("entry.list")), ...view.fiches.map(ficheCard));
  } else if (view.damagedCount === 0) {
    parts.push(el("p", { className: "card" }, view.isOwner ? text("vault.empty_owner") : text("vault.empty")));
  }
  parts.push(el("p", { className: "muted" }, versionText()));
  $("vault-screen").replaceChildren(...parts);
  $("vault-screen").hidden = false;
  title.focus();
}

function ficheCard(fiche) {
  const card = el("details", { className: "card" }, el("summary", {}, fiche.title));
  const add = (key, value, content) => {
    if (value.trim()) card.append(el("h3", {}, text(key)), content(value));
  };
  const plain = (value) => el("p", { className: "value" }, value);
  add("entry.url", fiche.url, plain);
  add("entry.login", fiche.login, plain);
  add("entry.password", fiche.password, passwordField);
  add("entry.procedure", fiche.procedure, stepList);
  add("entry.notes", fiche.notes, plain);
  return card;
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
    const { version } = JSON.parse(VAULT_JSON);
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
$("file-version").textContent = versionText();
if (HAS_NO_VAULT) showStep("name-step");
else showLockScreen();
